//! Heavy Local AI client via Ollama (`127.0.0.1:11434`) using pure `std::net::TcpStream`.
//!
//! Runs on a dedicated background worker thread with debouncing so keyboard
//! input remains sub-millisecond while a real GPU-accelerated LLM (e.g.
//! `qwen2.5:3b`, `qwen2.5:1.5b`, `gemma2:2b`) generates context-aware Bengali
//! word completions and next-word predictions.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone)]
pub struct LlmRequest {
    pub seq: u64,
    pub prev_context: String,
    pub roman_buf: String,
    pub primary_bn: String,
}

#[derive(Clone)]
pub struct LlmResult {
    pub seq: u64,
    #[allow(dead_code)]
    pub model: String,
    pub suggestions: Vec<String>,
}

pub struct OllamaClient {
    tx: Sender<LlmRequest>,
    pub latest: Arc<Mutex<Option<LlmResult>>>,
    pub active_model: Arc<Mutex<Option<String>>>,
}

impl OllamaClient {
    pub fn start(on_ready: impl Fn() + Send + 'static) -> Self {
        let (tx, rx): (Sender<LlmRequest>, Receiver<LlmRequest>) = mpsc::channel();
        let latest = Arc::new(Mutex::new(None));
        let active_model = Arc::new(Mutex::new(None));

        let latest_bg = Arc::clone(&latest);
        let model_bg = Arc::clone(&active_model);

        thread::spawn(move || {
            let mut cached_model = discover_model();
            if let Ok(mut g) = model_bg.lock() {
                *g = cached_model.clone();
            }
            if let Some(ref m) = cached_model {
                warmup_model(m);
            }

            while let Ok(mut req) = rx.recv() {
                // Debounce: drain any newer queued requests so we only infer on the latest keystroke
                thread::sleep(Duration::from_millis(90));
                while let Ok(newer) = rx.try_recv() {
                    req = newer;
                }

                if cached_model.is_none() {
                    cached_model = discover_model();
                    if let Ok(mut g) = model_bg.lock() {
                        *g = cached_model.clone();
                    }
                }

                let Some(ref model) = cached_model else {
                    continue;
                };

                if let Some(preds) = query_ollama(model, &req) {
                    if !preds.is_empty() {
                        if let Ok(mut g) = latest_bg.lock() {
                            *g = Some(LlmResult {
                                seq: req.seq,
                                model: model.clone(),
                                suggestions: preds,
                            });
                        }
                        on_ready();
                    }
                }
            }
        });

        Self {
            tx,
            latest,
            active_model,
        }
    }

    pub fn request(&self, req: LlmRequest) {
        let _ = self.tx.send(req);
    }

    pub fn take_if_seq(&self, seq: u64) -> Option<LlmResult> {
        if let Ok(g) = self.latest.lock() {
            if let Some(ref res) = *g {
                if res.seq == seq {
                    return Some(res.clone());
                }
            }
        }
        None
    }

    pub fn model_name(&self) -> Option<String> {
        self.active_model.lock().ok().and_then(|g| g.clone())
    }
}

fn http_request(method: &str, path: &str, body: Option<&str>, timeout_ms: u64) -> Option<String> {
    let addr: SocketAddr = "127.0.0.1:11434".parse().ok()?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(250)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(timeout_ms)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));

    let payload = body.unwrap_or("");
    let req = if body.is_some() {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:11434\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        )
    } else {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:11434\r\nConnection: close\r\n\r\n"
        )
    };

    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw).ok()?;
    raw.split_once("\r\n\r\n").map(|(_, b)| b.to_string())
}

/// Query `GET /api/tags` to pick the best installed Ollama model.
fn discover_model() -> Option<String> {
    let body = http_request("GET", "/api/tags", None, 800)?;
    let mut names = Vec::new();
    let mut rest = body.as_str();
    while let Some(idx) = rest.find("\"name\":\"") {
        let after = &rest[idx + 8..];
        if let Some(end) = after.find('"') {
            names.push(after[..end].to_string());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    if names.is_empty() {
        return None;
    }
    // Prefer fast multilingual models first
    for pref in ["qwen2.5:3b", "qwen2.5:1.5b", "qwen2.5", "gemma2:2b", "llama3.2:3b", "llama3.2:1b"] {
        if let Some(found) = names.iter().find(|n| n.starts_with(pref)) {
            return Some(found.clone());
        }
    }
    names.into_iter().next()
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn extract_json_string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = json.find(&needle)? + needle.len();
    let bytes = json[start..].as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' if i + 5 < bytes.len() => {
                    if let Ok(hex) = std::str::from_utf8(&bytes[i + 2..i + 6]) {
                        if let Ok(code) = u16::from_str_radix(hex, 16) {
                            if let Some(c) = char::from_u32(code as u32) {
                                out.push(c);
                            }
                        }
                    }
                    i += 6;
                    continue;
                }
                other => out.push(other as char),
            }
            i += 2;
        } else if bytes[i] == b'"' {
            break;
        } else {
            let s = &json[start + i..];
            if let Some(ch) = s.chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        }
    }
    Some(out)
}

fn warmup_model(model: &str) {
    let body = format!(
        "{{\"model\":\"{}\",\"prompt\":\"hi\",\"stream\":false,\"keep_alive\":\"15m\",\"options\":{{\"num_predict\":1}}}}",
        json_escape(model)
    );
    let _ = http_request("POST", "/api/generate", Some(&body), 30000);
}

fn query_ollama(model: &str, req: &LlmRequest) -> Option<Vec<String>> {
    let prompt = if req.roman_buf.is_empty() {
        format!(
            "Predict 4 likely Bengali next words (comma-separated, no explanation).\nContext: \"আমি\" -> তোমাকে, ভালো, এখন, যাচ্ছি\nContext: \"কেমন\" -> আছো, আছেন, লাগছে, আছিস\nContext: \"{}\" ->",
            req.prev_context
        )
    } else {
        format!(
            "Convert Banglish prefix to 4 Bengali words (comma-separated, no explanation).\nContext: \"আমি\" | Banglish: \"val\" -> ভালো, ভালোবাসি, ভালোবাসা, ভালোভাবে\nContext: \"কেমন\" | Banglish: \"a\" -> আছো, আছেন, আছি, আজ\nContext: \"{}\" | Banglish: \"{}\" (Avro: \"{}\") ->",
            req.prev_context, req.roman_buf, req.primary_bn
        )
    };

    let body = format!(
        "{{\"model\":\"{}\",\"prompt\":\"{}\",\"stream\":false,\"keep_alive\":\"15m\",\"options\":{{\"temperature\":0.2,\"num_predict\":24,\"stop\":[\"\\n\"]}}}}",
        json_escape(model),
        json_escape(&prompt)
    );

    let resp = http_request("POST", "/api/generate", Some(&body), 4000)?;
    let text = extract_json_string_field(&resp, "response")?;
    let mut out = Vec::new();
    for part in text.split(|c| c == ',' || c == '\n' || c == '।') {
        let w = part
            .trim()
            .trim_matches(|c: char| c.is_ascii_punctuation() || c.is_ascii_digit());
        // Keep only valid Bengali script words
        if !w.is_empty()
            && w.chars().any(|c| ('\u{0980}'..='\u{09FF}').contains(&c))
            && !w.contains(' ')
            && !out.iter().any(|x| x == w)
        {
            out.push(w.to_string());
            if out.len() >= 4 {
                break;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ollama_json_response() {
        let sample = r#"{"model":"qwen2.5:3b","response":"আমি, তোমাকে, ভালোবাসি, এখন","done":true}"#;
        let text = extract_json_string_field(sample, "response").unwrap();
        assert_eq!(text, "আমি, তোমাকে, ভালোবাসি, এখন");
    }
}
