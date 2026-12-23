//! Mini Local AI for BanglaKey with Adaptive & Closed-Loop Self-Learning.
//!
//! Combines:
//! 1. Expanded Bengali frequency lexicon (~500+ words) with phonetic skeletons
//! 2. Context-aware Bigram & Trigram language models
//! 3. Adaptive Personal Vocabulary Discovery (learns new words & Roman mappings)
//! 4. Closed-Loop Self-Learning: reinforces accepted predictions, demotes
//!    overridden Top-1 predictions, and learns from backspace corrections.
//! Persisted 100% offline to `%LOCALAPPDATA%\BanglaKey\ai_memory.tsv`.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Normalize a Romanized Avro string into a phonetic skeleton so fuzzy
/// variants (e.g. `sh`/`s`, `bh`/`v`, `O`/`o`, `I`/`i`, `T`/`t`) match.
pub fn phonetic_skeleton(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let mut out = String::with_capacity(lower.len());
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() {
            match &bytes[i..i + 2] {
                b"bh" => {
                    out.push('v');
                    i += 2;
                    continue;
                }
                b"ph" => {
                    out.push('f');
                    i += 2;
                    continue;
                }
                b"sh" => {
                    out.push('s');
                    i += 2;
                    continue;
                }
                b"ee" => {
                    out.push('i');
                    i += 2;
                    continue;
                }
                b"oo" => {
                    out.push('u');
                    i += 2;
                    continue;
                }
                b"kh" | b"gh" | b"ch" | b"jh" | b"th" | b"dh" | b"ng" => {
                    out.push(bytes[i] as char);
                    out.push(bytes[i + 1] as char);
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }
        let ch = bytes[i] as char;
        match ch {
            'z' => out.push('j'),
            'q' => out.push('k'),
            'w' => out.push('b'),
            _ => out.push(ch),
        }
        i += 1;
    }
    out
}

static LEXICON_TSV: &str = include_str!("bengali_lexicon.tsv");

struct LexEntry {
    key: &'static str,
    skel: String,
    bn: &'static str,
    freq: i32,
}

/// Expanded Bengali context bigram transitions: `(prev_bn, next_bn, boost)`.
static BIGRAMS: &[(&str, &str, u32)] = &[
    ("আমি", "তোমাকে", 420),
    ("আমি", "ভালো", 400),
    ("আমি", "এখন", 370),
    ("আমি", "করছি", 340),
    ("আমি", "যাবো", 320),
    ("আমি", "জানি", 300),
    ("আমি", "বাংলা", 280),
    ("আমি", "আছি", 310),
    ("আমি", "বলছি", 290),
    ("আমার", "নাম", 430),
    ("আমার", "দেশ", 380),
    ("আমার", "মন", 360),
    ("আমার", "মনে", 350),
    ("আমার", "সাথে", 340),
    ("আমার", "কাছে", 320),
    ("আমার", "কথা", 310),
    ("আমার", "জন্য", 300),
    ("আমরা", "সবাই", 420),
    ("আমরা", "এখন", 320),
    ("আমাদের", "দেশ", 400),
    ("আমাদের", "জন্য", 340),
    ("তুমি", "কেমন", 480),
    ("তুমি", "কোথায়", 430),
    ("তুমি", "কি", 400),
    ("তুমি", "এখন", 350),
    ("তোমার", "নাম", 430),
    ("তোমার", "কথা", 380),
    ("তোমার", "সাথে", 350),
    ("তোমার", "জন্য", 340),
    ("তোমাকে", "অনেক", 380),
    ("তোমাকে", "ভালোবাসি", 440),
    ("আপনি", "কেমন", 490),
    ("আপনি", "কোথায়", 400),
    ("আপনার", "নাম", 430),
    ("আপনার", "সাথে", 360),
    ("আপনার", "জন্য", 340),
    ("কেমন", "আছো", 540),
    ("কেমন", "আছেন", 510),
    ("কেমন", "লাগছে", 360),
    ("ভালো", "আছি", 510),
    ("ভালো", "থেকো", 350),
    ("ভালো", "লাগছে", 340),
    ("ভালো", "হবে", 330),
    ("ভালো", "বাসি", 300),
    ("অনেক", "ধন্যবাদ", 490),
    ("অনেক", "সুন্দর", 430),
    ("অনেক", "ভালো", 420),
    ("অনেক", "কাজ", 320),
    ("অনেক", "সময়", 340),
    ("খুব", "ভালো", 480),
    ("খুব", "সুন্দর", 440),
    ("খুব", "দরকার", 360),
    ("খুব", "খুশি", 350),
    ("ঠিক", "আছে", 560),
    ("ঠিক", "হবে", 340),
    ("শুভ", "সকাল", 480),
    ("শুভ", "রাত্রি", 430),
    ("শুভ", "সন্ধ্যা", 380),
    ("শুভ", "জন্মদিন", 450),
    ("বাংলা", "দেশ", 440),
    ("বাংলা", "ভাষা", 420),
    ("বাংলা", "গান", 360),
    ("বাংলা", "কীবোর্ড", 350),
    ("কি", "করছো", 410),
    ("কি", "খবর", 400),
    ("কি", "হলো", 360),
    ("কি", "হয়েছে", 380),
    ("কি", "কথা", 320),
    ("ধন্যবাদ", "ভাই", 370),
    ("ধন্যবাদ", "আপনাকে", 360),
    ("ধন্যবাদ", "তোমাকে", 340),
    ("এখন", "আমি", 330),
    ("এখন", "কি", 320),
    ("এখন", "কোথায়", 350),
    ("এখন", "সময়", 300),
    ("সব", "কিছু", 420),
    ("সব", "সময়", 380),
    ("সব", "ঠিক", 360),
    ("সবাই", "কেমন", 360),
    ("সবাই", "ভালো", 380),
    ("আজ", "সকাল", 330),
    ("আজ", "রাত", 320),
    ("আজ", "অনেক", 300),
    ("কোনো", "সমস্যা", 430),
    ("কোনো", "কথা", 330),
    ("কোনো", "কাজ", 310),
    ("সমস্যা", "নেই", 490),
    ("সমস্যা", "নাই", 460),
    ("চিন্তা", "করো", 360),
    ("চিন্তা", "নাই", 350),
    ("একটু", "অপেক্ষা", 320),
    ("একটু", "পরে", 380),
    ("একটা", "কথা", 420),
    ("একটা", "কাজ", 360),
    ("কাজ", "করছি", 380),
    ("কাজ", "আছে", 360),
    ("বাড়ি", "যাচ্ছি", 380),
    ("বাড়ি", "যাবো", 360),
];

/// Built-in 2-word context trigram transitions: `(prev2_bn, prev1_bn, next_bn, boost)`.
static TRIGRAMS: &[(&str, &str, &str, i32)] = &[
    ("আমি", "তোমাকে", "ভালোবাসি", 650),
    ("আমি", "ভালো", "আছি", 620),
    ("আমি", "এখন", "বাড়ি", 420),
    ("আমি", "এখন", "কাজ", 420),
    ("তুমি", "কেমন", "আছো", 680),
    ("আপনি", "কেমন", "আছেন", 680),
    ("সব", "ঠিক", "আছে", 650),
    ("কোনো", "সমস্যা", "নেই", 650),
    ("কোনো", "সমস্যা", "নাই", 600),
    ("অনেক", "ভালো", "লাগছে", 560),
    ("খুব", "ভালো", "হয়েছে", 560),
    ("আমার", "মনে", "হয়", 620),
    ("একটা", "কথা", "ছিল", 540),
    ("একটা", "কথা", "বলি", 540),
    ("কি", "অবস্থা", "তোমার", 520),
    ("তুমি", "কোথায়", "আছো", 580),
    ("আপনি", "কোথায়", "আছেন", 580),
    ("আবার", "দেখা", "হবে", 600),
    ("ভালো", "থেকো", "সবাই", 460),
    ("অনেক", "অনেক", "ধন্যবাদ", 620),
];

/// Bounded Damerau-Levenshtein edit distance (stack-allocated, zero heap allocs).
fn damerau_bounded(a: &[u8], b: &[u8], max_dist: usize) -> Option<usize> {
    let n = a.len();
    let m = b.len();
    if n == 0 || m == 0 || n > 44 || m > 44 {
        return None;
    }
    if n.abs_diff(m) > max_dist {
        return None;
    }
    let mut prev2 = [0usize; 46];
    let mut prev = [0usize; 46];
    let mut curr = [0usize; 46];

    for j in 0..=m {
        prev[j] = j;
    }
    for i in 1..=n {
        curr[0] = i;
        let mut row_min = curr[0];
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(prev2[j - 2] + 1);
            }
            curr[j] = v;
            if v < row_min {
                row_min = v;
            }
        }
        if row_min > max_dist {
            return None;
        }
        prev2 = prev;
        prev = curr;
    }
    if prev[m] <= max_dist {
        Some(prev[m])
    } else {
        None
    }
}

fn ends_with_bn_vowel_or_kar(s: &str) -> bool {
    matches!(
        s.chars().last(),
        Some('া' | 'ি' | 'ী' | 'ু' | 'ূ' | 'ৃ' | 'ে' | 'ৈ' | 'ো' | 'ৌ' | 'য়' | 'অ' | 'আ' | 'ই' | 'ঈ' | 'উ' | 'ঊ' | 'এ' | 'ঐ' | 'ও' | 'ঔ')
    )
}

fn inflect_bn(stem: &str, suffix_roman: &str) -> Option<String> {
    match suffix_roman {
        "er" => {
            if ends_with_bn_vowel_or_kar(stem) {
                Some(format!("{}র", stem))
            } else {
                Some(format!("{}ের", stem))
            }
        }
        "r" => {
            if ends_with_bn_vowel_or_kar(stem) {
                Some(format!("{}র", stem))
            } else {
                None
            }
        }
        "ke" => Some(format!("{}কে", stem)),
        "te" => Some(format!("{}তে", stem)),
        "ta" => Some(format!("{}টা", stem)),
        "ti" => Some(format!("{}টি", stem)),
        "gulo" => Some(format!("{}গুলো", stem)),
        "guli" => Some(format!("{}গুলি", stem)),
        "der" => Some(format!("{}দের", stem)),
        "ra" => Some(format!("{}রা", stem)),
        "o" => Some(format!("{}ও", stem)),
        "i" => Some(format!("{}ই", stem)),
        _ => None,
    }
}

/// Curated semantic topic associations for 2-hop spreading activation.
static TOPIC_CLUSTERS: &[&[&str]] = &[
    &["বৃষ্টি", "মেঘ", "আকাশ", "ঠান্ডা", "চা", "খিচুড়ি", "ঝড়", "বাতাস"],
    &["অফিস", "কাজ", "মিটিং", "প্রজেক্ট", "সময়", "কম্পিউটার", "ব্যস্ত", "রিপোর্ট", "ইমেইল"],
    &["বাংলা", "বাংলাদেশ", "দেশ", "ভাষা", "গান", "কবিতা", "কীবোর্ড", "শহীদ", "স্বাধীন"],
    &["ভালোবাসা", "ভালোবাসি", "মন", "হৃদয়", "স্বপ্ন", "আশা", "প্রিয়", "মায়া", "সুখ"],
    &["খাবার", "ভাত", "মাছ", "মাংস", "চা", "পানি", "মিষ্টি", "খিদে", "রান্না", "বিরিয়ানি"],
    &["স্কুল", "কলেজ", "বিশ্ববিদ্যালয়", "পড়াশোনা", "পরীক্ষা", "বই", "খাতা", "কলম", "শিক্ষক", "ছাত্র"],
    &["ফোন", "মোবাইল", "ইন্টারনেট", "অ্যাপ", "মেসেজ", "ভিডিও", "ফটো", "চার্জার", "নেট"],
    &["পরিবার", "মা", "বাবা", "ভাই", "বোন", "বন্ধু", "বাড়ি", "বাসা", "ভালো"],
    &["সকাল", "দুপুর", "বিকেল", "সন্ধ্যা", "রাত", "আজ", "কাল", "ঘুম", "শরীর"],
];

/// Character-level Bengali trigram language model trained on the embedded corpus.
struct CharLm {
    trigrams: HashMap<(char, char, char), u32>,
    bigrams: HashMap<(char, char), u32>,
    total: u32,
}

impl CharLm {
    fn train(lexicon: &[LexEntry]) -> Self {
        let mut trigrams = HashMap::with_capacity(4096);
        let mut bigrams = HashMap::with_capacity(1024);
        let mut total = 0u32;

        for entry in lexicon {
            let weight = (entry.freq.max(100) / 100) as u32;
            let mut prev2 = '^';
            let mut prev1 = '^';
            for ch in entry.bn.chars() {
                *bigrams.entry((prev1, ch)).or_insert(0) += weight;
                *trigrams.entry((prev2, prev1, ch)).or_insert(0) += weight;
                total += weight;
                prev2 = prev1;
                prev1 = ch;
            }
            *bigrams.entry((prev1, '$')).or_insert(0) += weight;
            *trigrams.entry((prev2, prev1, '$')).or_insert(0) += weight;
        }

        Self {
            trigrams,
            bigrams,
            total: total.max(1),
        }
    }

    /// Score a Bengali word's naturalness using interpolated char trigram + bigram log-likelihood.
    fn score_word(&self, bn: &str) -> i32 {
        let mut sum_log = 0.0f32;
        let mut count = 0usize;
        let mut prev2 = '^';
        let mut prev1 = '^';
        let tot_f = self.total as f32;

        for ch in bn.chars().chain(std::iter::once('$')) {
            let tri = self.trigrams.get(&(prev2, prev1, ch)).copied().unwrap_or(0) as f32;
            let bi = self.bigrams.get(&(prev1, ch)).copied().unwrap_or(0) as f32;
            let p = (0.75 * (tri / (bi + 1.0)) + 0.25 * (bi / tot_f)).max(1e-6);
            sum_log += p.ln();
            count += 1;
            prev2 = prev1;
            prev1 = ch;
        }
        if count == 0 {
            return 0;
        }
        // Map average log-prob (~ -8.0 .. -1.0) into [0 .. 320]
        let avg = sum_log / count as f32;
        ((avg + 9.0) * 40.0).clamp(0.0, 320.0) as i32
    }
}

/// Generate up to 6 plausible Avro phonetic variants for OOV Roman strings
/// (e.g., `o`↔`O`, `t`↔`T`, `d`↔`D`, `n`↔`N`, `s`↔`sh`) for CharLM ranking.
fn generate_phonetic_variants(roman: &str) -> Vec<String> {
    let mut variants = Vec::with_capacity(6);
    if roman.len() < 2 || roman.len() > 24 || !roman.is_ascii() {
        return variants;
    }
    let bytes = roman.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        let alt = match b {
            b'o' if idx > 0 => Some('O'),
            b'i' if idx > 0 => Some('I'),
            b'u' if idx > 0 => Some('U'),
            b't' => Some('T'),
            b'd' => Some('D'),
            b'n' => Some('N'),
            b's' => Some('S'),
            _ => None,
        };
        if let Some(rep) = alt {
            let mut v = roman.to_string();
            v.replace_range(idx..idx + 1, &rep.to_string());
            if !variants.contains(&v) {
                variants.push(v);
                if variants.len() >= 6 {
                    break;
                }
            }
        }
    }
    variants
}

/// Extract consonant-only skeleton for SMS/chat Banglish matching (e.g. `kmn` -> `kmn`, `kemon` -> `kmn`).
fn consonant_skeleton(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, b) in s.as_bytes().iter().enumerate() {
        let ch = (*b as char).to_ascii_lowercase();
        let mapped = match ch {
            'v' => 'b',
            'z' => 'j',
            'q' => 'k',
            'w' => 'b',
            _ => ch,
        };
        if i == 0 || !matches!(mapped, 'a' | 'e' | 'i' | 'o' | 'u') {
            out.push(mapped);
        }
    }
    out
}

/// 2-Layer Neural MLP Ranker (6 -> 12 -> 1 with tanh) + 16-dim Word Embeddings + Online SGD.
struct NeuralRanker {
    w1: [[f32; 6]; 12],
    b1: [f32; 12],
    w2: [f32; 12],
    b2: f32,
    embeddings: HashMap<String, [f32; 16]>,
}

impl NeuralRanker {
    fn new(lexicon: &[LexEntry]) -> Self {
        // Deterministic pseudo-random Xavier-like initialization
        let mut w1 = [[0.0f32; 6]; 12];
        let mut w2 = [0.0f32; 12];
        for i in 0..12 {
            for j in 0..6 {
                let seed = ((i * 7 + j * 13 + 3) % 19) as f32 - 9.0;
                w1[i][j] = seed * 0.04;
            }
            // Bias first hidden units toward positive feature sum
            w1[i][0] += 0.35;
            w1[i][1] += 0.28;
            w1[i][2] += 0.22;
            w2[i] = 0.25 + ((i % 5) as f32) * 0.03;
        }
        let mut ranker = Self {
            w1,
            b1: [0.0; 12],
            w2,
            b2: 0.0,
            embeddings: HashMap::with_capacity(512),
        };
        // Seed 16-dim embeddings from TOPIC_CLUSTERS
        for (cid, cluster) in TOPIC_CLUSTERS.iter().enumerate() {
            for &word in *cluster {
                let emb = ranker.get_or_init_emb(word);
                emb[cid % 16] += 0.85;
                emb[(cid + 5) % 16] += 0.45;
            }
        }
        // Pre-seed top 200 frequent words
        for entry in lexicon.iter().take(200) {
            ranker.get_or_init_emb(entry.bn);
        }
        ranker
    }

    fn get_or_init_emb(&mut self, word: &str) -> &mut [f32; 16] {
        self.embeddings.entry(word.to_string()).or_insert_with(|| {
            let mut v = [0.0f32; 16];
            let mut h: u64 = 14695981039346656037;
            for b in word.as_bytes() {
                h ^= *b as u64;
                h = h.wrapping_mul(1099511628211);
            }
            for i in 0..16 {
                let bits = ((h >> ((i * 4) % 56)) & 0xFF) as f32;
                v[i] = (bits / 255.0 - 0.5) * 0.25;
            }
            v
        })
    }

    fn emb_similarity(&self, a: &str, b: &str) -> f32 {
        let (Some(ea), Some(eb)) = (self.embeddings.get(a), self.embeddings.get(b)) else {
            return 0.0;
        };
        let (mut dot, mut na, mut nb) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..16 {
            dot += ea[i] * eb[i];
            na += ea[i] * ea[i];
            nb += eb[i] * eb[i];
        }
        if na < 1e-6 || nb < 1e-6 {
            0.0
        } else {
            (dot / (na.sqrt() * nb.sqrt())).clamp(-1.0, 1.0)
        }
    }

    fn forward(&self, x: &[f32; 6]) -> (f32, [f32; 12]) {
        let mut h = [0.0f32; 12];
        let mut out = self.b2;
        for i in 0..12 {
            let mut sum = self.b1[i];
            for j in 0..6 {
                sum += self.w1[i][j] * x[j];
            }
            let act = sum.tanh();
            h[i] = act;
            out += self.w2[i] * act;
        }
        (out, h)
    }

    /// Online SGD update: nudges MLP weights toward `x_pos` over `x_neg` and
    /// pulls embeddings of `(prev_word, pos_word)` closer together.
    fn train_pair(&mut self, x_pos: &[f32; 6], x_neg: &[f32; 6], prev_word: &str, pos_word: &str) {
        let (s_pos, h_pos) = self.forward(x_pos);
        let (s_neg, h_neg) = self.forward(x_neg);
        let margin = 1.0 - (s_pos - s_neg);
        if margin > 0.0 {
            let lr = 0.03f32;
            for i in 0..12 {
                let d_w2 = h_pos[i] - h_neg[i];
                let dt_pos = 1.0 - h_pos[i] * h_pos[i];
                let dt_neg = 1.0 - h_neg[i] * h_neg[i];
                let g_h = self.w2[i];
                self.w2[i] = (self.w2[i] + lr * d_w2).clamp(-2.0, 2.0);
                for j in 0..6 {
                    let grad = g_h * (dt_pos * x_pos[j] - dt_neg * x_neg[j]);
                    self.w1[i][j] = (self.w1[i][j] + lr * grad).clamp(-2.0, 2.0);
                }
                self.b1[i] = (self.b1[i] + lr * g_h * (dt_pos - dt_neg)).clamp(-1.0, 1.0);
            }
        }
        if !prev_word.is_empty() && !pos_word.is_empty() {
            let prev_emb = *self.get_or_init_emb(prev_word);
            let pos_emb = self.get_or_init_emb(pos_word);
            for i in 0..16 {
                pos_emb[i] = (pos_emb[i] + 0.08 * prev_emb[i]).clamp(-2.0, 2.0);
            }
        }
    }
}

/// Multi-path syllable-level Phonetic Beam Decoder (width 8) scored by CharLM.
fn beam_decode(roman: &str, char_lm: &CharLm, max_out: usize) -> Vec<String> {
    if roman.len() < 2 || roman.len() > 24 || !roman.is_ascii() {
        return Vec::new();
    }
    let mut beam: Vec<String> = vec![String::new()];
    let bytes = roman.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let rem = &roman[i..];
        let (step, opts): (usize, &[&str]) = if rem.starts_with("sh") || rem.starts_with("Sh") {
            (2, &["sh", "Sh"])
        } else if rem.starts_with("oo") {
            (2, &["u", "U", "O"])
        } else if rem.starts_with("ee") {
            (2, &["i", "I"])
        } else if rem.starts_with("bh") {
            (2, &["bh"])
        } else if rem.starts_with("ph") {
            (2, &["ph"])
        } else {
            let ch = bytes[i] as char;
            let choices: &[&str] = match ch {
                'o' => &["o", "O"],
                'i' => &["i", "I"],
                'u' => &["u", "U"],
                't' => &["t", "T"],
                'd' => &["d", "D"],
                'n' => &["n", "N"],
                's' => &["s", "sh", "Sh"],
                'r' => &["r", "R"],
                'v' => &["bh"],
                _ => &[],
            };
            (1, choices)
        };

        let mut next_beam: Vec<(String, i32)> = Vec::new();
        if opts.is_empty() {
            let slice = &roman[i..i + step];
            for b in &beam {
                let mut cand = b.clone();
                cand.push_str(slice);
                let bn = crate::avro::convert(&cand);
                let sc = char_lm.score_word(&bn);
                next_beam.push((cand, sc));
            }
        } else {
            for b in &beam {
                for &opt in opts {
                    let mut cand = b.clone();
                    cand.push_str(opt);
                    let bn = crate::avro::convert(&cand);
                    let sc = char_lm.score_word(&bn);
                    next_beam.push((cand, sc));
                }
            }
        }

        next_beam.sort_by(|a, b| b.1.cmp(&a.1));
        next_beam.truncate(8);
        beam = next_beam.into_iter().map(|(s, _)| s).collect();
        i += step;
    }

    let mut out = Vec::with_capacity(max_out);
    for rom in beam {
        let bn = crate::avro::convert(&rom);
        if !bn.is_empty() && !out.contains(&bn) {
            out.push(bn);
            if out.len() >= max_out {
                break;
            }
        }
    }
    out
}

pub struct LocalAi {
    lexicon: Vec<LexEntry>,
    char_lm: CharLm,
    neural: NeuralRanker,
    user_unigrams: HashMap<String, i32>,
    user_bigrams: HashMap<(String, String), i32>,
    user_trigrams: HashMap<(String, String, String), i32>,
    /// Learned `(roman_key, bn_word) -> reinforcement_score`.
    user_roman_map: HashMap<(String, String), i32>,
    /// Discovered personal words `(roman_key -> bn_word)` for prefix matching.
    user_vocab: HashMap<String, String>,
    prev2_word: String,
    prev_word: String,
    recent_window: Vec<String>,
    last_committed_roman: String,
    last_committed_bn: String,
    /// Online adaptive feature weights: `[context, topic, char_lm, personal]`.
    weights: [f32; 4],
    dirty_writes: u32,
    pub total_commits: u32,
    pub top1_hits: u32,
    pub self_corrections: u32,
}

impl LocalAi {
    pub fn new() -> Self {
        let mut lexicon = Vec::with_capacity(3400);
        for line in LEXICON_TSV.lines() {
            let mut parts = line.split('\t');
            if let (Some(key), Some(bn), Some(freq_s)) = (parts.next(), parts.next(), parts.next()) {
                if let Ok(freq) = freq_s.parse::<i32>() {
                    lexicon.push(LexEntry {
                        key,
                        skel: phonetic_skeleton(key),
                        bn,
                        freq,
                    });
                }
            }
        }
        let char_lm = CharLm::train(&lexicon);
        let neural = NeuralRanker::new(&lexicon);
        let mut ai = Self {
            lexicon,
            char_lm,
            neural,
            user_unigrams: HashMap::new(),
            user_bigrams: HashMap::new(),
            user_trigrams: HashMap::new(),
            user_roman_map: HashMap::new(),
            user_vocab: HashMap::new(),
            prev2_word: String::new(),
            prev_word: String::new(),
            recent_window: Vec::with_capacity(8),
            last_committed_roman: String::new(),
            last_committed_bn: String::new(),
            weights: [1.0, 1.0, 1.0, 1.0],
            dirty_writes: 0,
            total_commits: 0,
            top1_hits: 0,
            self_corrections: 0,
        };
        ai.load();
        ai
    }

    pub fn learned_word_count(&self) -> usize {
        self.user_unigrams.len()
    }

    pub fn prev_context_str(&self) -> String {
        let start = self.recent_window.len().saturating_sub(4);
        self.recent_window[start..].join(" ")
    }

    #[cfg(test)]
    pub fn lexicon_size(&self) -> usize {
        self.lexicon.len()
    }

    fn memory_path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|dir| PathBuf::from(dir).join("BanglaKey").join("ai_memory.tsv"))
    }

    fn load(&mut self) {
        let Some(path) = Self::memory_path() else {
            return;
        };
        let Ok(content) = fs::read_to_string(path) else {
            return;
        };
        for line in content.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            match parts.as_slice() {
                ["U", w, cnt] => {
                    if let Ok(c) = cnt.parse::<i32>() {
                        self.user_unigrams.insert((*w).to_string(), c);
                    }
                }
                ["B", p, n, cnt] => {
                    if let Ok(c) = cnt.parse::<i32>() {
                        self.user_bigrams
                            .insert(((*p).to_string(), (*n).to_string()), c);
                    }
                }
                ["T", p2, p1, n, cnt] => {
                    if let Ok(c) = cnt.parse::<i32>() {
                        self.user_trigrams
                            .insert(((*p2).to_string(), (*p1).to_string(), (*n).to_string()), c);
                    }
                }
                ["R", rom, bn, cnt] => {
                    if let Ok(c) = cnt.parse::<i32>() {
                        self.user_roman_map
                            .insert(((*rom).to_string(), (*bn).to_string()), c);
                    }
                }
                ["V", rom, bn] => {
                    self.user_vocab
                        .insert((*rom).to_string(), (*bn).to_string());
                }
                ["M", total, hits, corr] => {
                    self.total_commits = total.parse().unwrap_or(0);
                    self.top1_hits = hits.parse().unwrap_or(0);
                    self.self_corrections = corr.parse().unwrap_or(0);
                }
                ["W", w0, w1, w2, w3] => {
                    if let (Ok(a), Ok(b), Ok(c), Ok(d)) = (
                        w0.parse::<f32>(),
                        w1.parse::<f32>(),
                        w2.parse::<f32>(),
                        w3.parse::<f32>(),
                    ) {
                        self.weights = [
                            a.clamp(0.4, 2.5),
                            b.clamp(0.4, 2.5),
                            c.clamp(0.4, 2.5),
                            d.clamp(0.4, 2.5),
                        ];
                    }
                }
                _ => {}
            }
        }
    }

    pub fn save(&mut self) {
        self.consolidate_memory();
        let Some(path) = Self::memory_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut out = String::new();
        out.push_str(&format!(
            "M\t{}\t{}\t{}\n",
            self.total_commits, self.top1_hits, self.self_corrections
        ));
        out.push_str(&format!(
            "W\t{:.3}\t{:.3}\t{:.3}\t{:.3}\n",
            self.weights[0], self.weights[1], self.weights[2], self.weights[3]
        ));
        for (w, c) in &self.user_unigrams {
            out.push_str(&format!("U\t{}\t{}\n", w, c));
        }
        for ((p, n), c) in &self.user_bigrams {
            out.push_str(&format!("B\t{}\t{}\t{}\n", p, n, c));
        }
        for ((p2, p1, n), c) in &self.user_trigrams {
            out.push_str(&format!("T\t{}\t{}\t{}\t{}\n", p2, p1, n, c));
        }
        for ((r, b), c) in &self.user_roman_map {
            out.push_str(&format!("R\t{}\t{}\t{}\n", r, b, c));
        }
        for (r, b) in &self.user_vocab {
            out.push_str(&format!("V\t{}\t{}\n", r, b));
        }
        let _ = fs::write(path, out);
        self.dirty_writes = 0;
    }

    /// Prune stale/negative noise if personal memory grows large.
    fn consolidate_memory(&mut self) {
        if self.user_unigrams.len() > 2000 {
            self.user_unigrams.retain(|_, &mut v| v > 0);
        }
        if self.user_bigrams.len() > 4000 {
            self.user_bigrams.retain(|_, &mut v| v > 0);
        }
        if self.user_trigrams.len() > 4000 {
            self.user_trigrams.retain(|_, &mut v| v > 1);
        }
    }

    /// Closed-loop commit:
    /// - Reinforces the chosen word in unigram, bigram, trigram, and Roman->Bengali maps
    /// - Discovers new personal vocabulary (`roman_buf -> chosen_bn`)
    /// - If user picked an alternative (`chosen_idx > 0`), demotes the rejected Top-1
    ///   candidate (`rejected_top0`) so the AI adapts its ranking next time.
    pub fn commit_with_feedback(
        &mut self,
        roman_buf: &str,
        chosen_bn: &str,
        chosen_idx: usize,
        rejected_top0: Option<&str>,
    ) {
        let trimmed = chosen_bn.trim();
        if trimmed.is_empty() {
            return;
        }

        let rom_lower = roman_buf.trim().to_ascii_lowercase();
        let reward: i32 = if chosen_idx > 0 { 3 } else { 1 };

        self.total_commits += 1;
        if chosen_idx == 0 {
            self.top1_hits += 1;
        } else {
            self.self_corrections += 1;
        }

        // Positive reinforcement
        *self.user_unigrams.entry(trimmed.to_string()).or_insert(0) += reward;

        if !rom_lower.is_empty() {
            *self
                .user_roman_map
                .entry((rom_lower.clone(), trimmed.to_string()))
                .or_insert(0) += reward;
            self.user_vocab
                .entry(rom_lower.clone())
                .or_insert_with(|| trimmed.to_string());
        }

        if !self.prev_word.is_empty() {
            *self
                .user_bigrams
                .entry((self.prev_word.clone(), trimmed.to_string()))
                .or_insert(0) += reward;

            if !self.prev2_word.is_empty() {
                *self
                    .user_trigrams
                    .entry((
                        self.prev2_word.clone(),
                        self.prev_word.clone(),
                        trimmed.to_string(),
                    ))
                    .or_insert(0) += reward;
            }
        }

        // Negative reinforcement on rejected Top-1 candidate when user overrode it
        if chosen_idx > 0 {
            if let Some(rej) = rejected_top0 {
                let rej_t = rej.trim();
                if !rej_t.is_empty() && rej_t != trimmed {
                    // Online perceptron-style feature weight tuning
                    let c_ctx = self.raw_context_score(trimmed);
                    let r_ctx = self.raw_context_score(rej_t);
                    if c_ctx > r_ctx {
                        self.weights[0] = (self.weights[0] + 0.05).min(2.5);
                    } else if r_ctx > c_ctx {
                        self.weights[0] = (self.weights[0] - 0.03).max(0.4);
                    }
                    let c_top = self.topic_activation(trimmed);
                    let r_top = self.topic_activation(rej_t);
                    if c_top > r_top {
                        self.weights[1] = (self.weights[1] + 0.05).min(2.5);
                    }
                    let c_lm = self.char_lm.score_word(trimmed);
                    let r_lm = self.char_lm.score_word(rej_t);
                    if c_lm > r_lm {
                        self.weights[2] = (self.weights[2] + 0.04).min(2.5);
                    }

                    // Train NeuralRanker (2-layer MLP + 16-dim embeddings) via online SGD
                    let x_pos = self.feature_vec(&rom_lower, trimmed, 1.0);
                    let x_neg = self.feature_vec(&rom_lower, rej_t, 1.0);
                    self.neural.train_pair(&x_pos, &x_neg, &self.prev_word, trimmed);

                    if !rom_lower.is_empty() {
                        let e = self
                            .user_roman_map
                            .entry((rom_lower, rej_t.to_string()))
                            .or_insert(0);
                        *e = (*e - 2).max(-10);
                    }
                    if !self.prev_word.is_empty() {
                        let e = self
                            .user_bigrams
                            .entry((self.prev_word.clone(), rej_t.to_string()))
                            .or_insert(0);
                        *e = (*e - 1).max(-6);
                    }
                }
            }
        }

        self.last_committed_roman = roman_buf.to_ascii_lowercase();
        self.last_committed_bn = trimmed.to_string();
        self.prev2_word = std::mem::take(&mut self.prev_word);
        self.prev_word = trimmed.to_string();
        if self.recent_window.len() >= 8 {
            self.recent_window.remove(0);
        }
        self.recent_window.push(trimmed.to_string());

        self.dirty_writes += 1;
        if self.dirty_writes >= 8 {
            self.save();
        }
    }

    /// Backwards-compatible helper for tests.
    #[cfg(test)]
    pub fn commit_word(&mut self, bn_word: &str) {
        self.commit_with_feedback("", bn_word, 0, None);
    }

    /// Closed-loop negative feedback when the user presses Backspace into a
    /// previously committed word or cancels with Esc.
    pub fn record_self_correction(&mut self) {
        if self.last_committed_bn.is_empty() {
            return;
        }
        self.self_corrections += 1;
        if !self.last_committed_roman.is_empty() {
            let e = self
                .user_roman_map
                .entry((
                    self.last_committed_roman.clone(),
                    self.last_committed_bn.clone(),
                ))
                .or_insert(0);
            *e = (*e - 2).max(-10);
        }
        if !self.prev2_word.is_empty() {
            let e = self
                .user_bigrams
                .entry((self.prev2_word.clone(), self.last_committed_bn.clone()))
                .or_insert(0);
            *e = (*e - 1).max(-6);
        }
        self.last_committed_bn.clear();
        self.last_committed_roman.clear();
    }

    pub fn reset_context(&mut self) {
        self.prev2_word.clear();
        self.prev_word.clear();
        self.recent_window.clear();
        self.last_committed_bn.clear();
        self.last_committed_roman.clear();
    }

    fn topic_activation(&self, bn: &str) -> i32 {
        if self.recent_window.is_empty() {
            return 0;
        }
        let mut act = 0i32;
        for cluster in TOPIC_CLUSTERS {
            if cluster.contains(&bn) {
                for recent in &self.recent_window {
                    if recent != bn && cluster.contains(&recent.as_str()) {
                        act += 110;
                    }
                }
            }
        }
        act.min(350)
    }

    fn raw_context_score(&self, bn: &str) -> i32 {
        let mut ctx = 0i32;
        if !self.prev2_word.is_empty() && !self.prev_word.is_empty() {
            for &(p2, p1, n, boost) in TRIGRAMS {
                if p2 == self.prev2_word && p1 == self.prev_word && n == bn {
                    ctx += boost;
                }
            }
            if let Some(&cnt) = self.user_trigrams.get(&(
                self.prev2_word.clone(),
                self.prev_word.clone(),
                bn.to_string(),
            )) {
                ctx += cnt.clamp(-5, 25) * 140;
            }
        }
        if !self.prev_word.is_empty() {
            for &(p, n, boost) in BIGRAMS {
                if p == self.prev_word && n == bn {
                    ctx += boost as i32;
                }
            }
            if let Some(&cnt) = self
                .user_bigrams
                .get(&(self.prev_word.clone(), bn.to_string()))
            {
                ctx += cnt.clamp(-6, 25) * 95;
            }
        }
        ctx
    }

    fn feature_vec(&self, lower: &str, bn: &str, match_norm: f32) -> [f32; 6] {
        let ctx = (self.raw_context_score(bn) as f32 / 800.0).clamp(0.0, 1.5);
        let emb = if !self.prev_word.is_empty() {
            self.neural.emb_similarity(&self.prev_word, bn)
        } else {
            0.0
        };
        let topic = (self.topic_activation(bn) as f32 / 350.0).clamp(0.0, 1.0);
        let lm = (self.char_lm.score_word(bn) as f32 / 320.0).clamp(0.0, 1.0);
        let pers = self
            .user_unigrams
            .get(bn)
            .copied()
            .unwrap_or(0)
            .clamp(0, 60) as f32
            / 60.0;
        let _ = lower;
        [match_norm, ctx, emb, topic, lm, pers]
    }

    fn score_context_and_personal(&self, lower: &str, bn: &str) -> i32 {
        let ctx = self.raw_context_score(bn);
        let topic = self.topic_activation(bn);
        let lm = self.char_lm.score_word(bn);
        let x = self.feature_vec(lower, bn, 0.8);
        let (mlp_out, _) = self.neural.forward(&x);

        let mut personal = 0i32;
        if self.recent_window.iter().any(|w| w == bn) {
            personal += 55;
        }
        if let Some(&cnt) = self
            .user_roman_map
            .get(&(lower.to_string(), bn.to_string()))
        {
            personal += cnt.clamp(-10, 40) * 160;
        }
        if let Some(&cnt) = self.user_unigrams.get(bn) {
            personal += cnt.clamp(0, 60) * 30;
        }

        (ctx as f32 * self.weights[0]
            + topic as f32 * self.weights[1]
            + lm as f32 * 0.45 * self.weights[2]
            + personal as f32 * self.weights[3]
            + mlp_out * 220.0) as i32
    }

    /// Zero-Char Next-Word Prediction right after pressing Space (`roman_buf` is empty).
    pub fn predict_next_words(&self, max_results: usize) -> Vec<String> {
        if self.prev_word.is_empty() {
            return Vec::new();
        }
        let mut scored: Vec<(String, i32)> = Vec::new();

        if !self.prev2_word.is_empty() {
            for &(p2, p1, n, boost) in TRIGRAMS {
                if p2 == self.prev2_word && p1 == self.prev_word {
                    scored.push((n.to_string(), boost + 500));
                }
            }
            for ((p2, p1, n), &cnt) in &self.user_trigrams {
                if p2 == &self.prev2_word && p1 == &self.prev_word && cnt > 0 {
                    scored.push((n.clone(), 450 + cnt.min(20) * 150));
                }
            }
        }

        for &(p, n, boost) in BIGRAMS {
            if p == self.prev_word {
                scored.push((n.to_string(), boost as i32 + 200));
            }
        }
        for ((p, n), &cnt) in &self.user_bigrams {
            if p == &self.prev_word && cnt > 0 {
                scored.push((n.clone(), 250 + cnt.min(25) * 110));
            }
        }

        // Add topic-cluster neighbors if few bigrams matched
        if scored.len() < max_results {
            for cluster in TOPIC_CLUSTERS {
                if cluster.contains(&self.prev_word.as_str()) {
                    for &w in *cluster {
                        if w != self.prev_word {
                            scored.push((w.to_string(), 180));
                        }
                    }
                }
            }
        }

        scored.sort_by(|a, b| b.1.cmp(&a.1));
        let mut out = Vec::with_capacity(max_results);
        for (w, _) in scored {
            if out.len() >= max_results {
                break;
            }
            if !out.contains(&w) {
                out.push(w);
            }
        }
        out
    }

    /// Suggest up to `max_results` Bengali candidates for the current Roman buffer,
    /// always keeping `primary_bn` as candidate #1.
    pub fn suggest(&self, roman_buf: &str, primary_bn: &str, max_results: usize) -> Vec<String> {
        let mut results = Vec::with_capacity(max_results);
        if !primary_bn.is_empty() {
            results.push(primary_bn.to_string());
        }

        if roman_buf.is_empty() {
            return results;
        }

        let lower = roman_buf.to_ascii_lowercase();
        let skel = phonetic_skeleton(roman_buf);

        let mut scored: Vec<(String, i32)> = Vec::new();

        // 1. Score built-in expanded lexicon (exact, prefix, skeleton, SMS consonant skeleton, + bounded Damerau-Levenshtein)
        let allow_fuzzy = lower.len() >= 4;
        let max_ed = if lower.len() >= 6 { 2 } else { 1 };
        let skel_bytes = skel.as_bytes();
        let cons_skel = consonant_skeleton(&lower);

        for entry in &self.lexicon {
            if entry.bn == primary_bn {
                continue;
            }
            let mut score = 0i32;

            if entry.key == lower {
                score = entry.freq + 2200;
            } else if entry.key.starts_with(&lower) {
                score = entry.freq + 950;
            } else if entry.skel == skel {
                score = entry.freq + 1500;
            } else if entry.skel.starts_with(&skel) {
                score = entry.freq + 700;
            } else if cons_skel.len() >= 3 && consonant_skeleton(entry.key) == cons_skel {
                score = entry.freq + 1150;
            } else if allow_fuzzy
                && entry.skel.as_bytes().first() == skel_bytes.first()
            {
                if let Some(dist) = damerau_bounded(skel_bytes, entry.skel.as_bytes(), max_ed) {
                    score = entry.freq + (620 - (dist as i32) * 220);
                }
            }

            if score == 0 {
                continue;
            }

            score += self.score_context_and_personal(&lower, entry.bn);
            scored.push((entry.bn.to_string(), score));
        }

        // 1b. Morphological suffix inflection generator (e.g. desher, barite, manushta)
        if lower.len() >= 4 {
            for sfx in ["gulo", "guli", "der", "er", "ke", "te", "ta", "ti", "ra", "r", "o", "i"] {
                if let Some(stem_rom) = lower.strip_suffix(sfx) {
                    if stem_rom.len() >= 2 {
                        for entry in &self.lexicon {
                            if entry.key == stem_rom {
                                if let Some(inflected) = inflect_bn(entry.bn, sfx) {
                                    if inflected != primary_bn {
                                        let s = entry.freq + 1250 + self.score_context_and_personal(&lower, &inflected);
                                        scored.push((inflected, s));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // 2. Score discovered personal vocabulary
        for (key, bn) in &self.user_vocab {
            if bn == primary_bn {
                continue;
            }
            let key_skel = phonetic_skeleton(key);
            let mut score = 0i32;
            if key == &lower {
                score = 3200;
            } else if key.starts_with(&lower) {
                score = 2400;
            } else if key_skel == skel {
                score = 2200;
            } else if key_skel.starts_with(&skel) {
                score = 1900;
            }
            if score > 0 {
                score += self.score_context_and_personal(&lower, bn);
                scored.push((bn.clone(), score));
            }
        }

        // 3. Syllable-level Phonetic Beam Decoder + CharLM scoring for OOV / novel words
        if roman_buf.len() >= 3 {
            for bn in beam_decode(roman_buf, &self.char_lm, 4) {
                if bn != primary_bn && !bn.is_empty() {
                    let lm_score = 520
                        + self.char_lm.score_word(&bn) * 2
                        + self.score_context_and_personal(&lower, &bn);
                    scored.push((bn, lm_score));
                }
            }
            for var in generate_phonetic_variants(roman_buf) {
                let bn = crate::avro::convert(&var);
                if bn != primary_bn && !bn.is_empty() {
                    let lm_score = 450
                        + self.char_lm.score_word(&bn) * 2
                        + self.score_context_and_personal(&lower, &bn);
                    scored.push((bn, lm_score));
                }
            }
        }

        scored.sort_by(|a, b| b.1.cmp(&a.1));

        for (bn, _) in scored {
            if results.len() >= max_results {
                break;
            }
            if !results.iter().any(|r| r == &bn) {
                results.push(bn);
            }
        }

        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_prefix_and_fuzzy_matches() {
        let ai = LocalAi::new();
        assert!(ai.lexicon_size() >= 3000);
        let sugg = ai.suggest("bhal", "ভাল", 6);
        assert_eq!(sugg[0], "ভাল");
        assert!(sugg.iter().any(|s| s == "ভালো"));
        assert!(sugg.iter().any(|s| s == "ভালোবাসা"));
    }

    #[test]
    fn bigram_context_boosts_next_word() {
        let mut ai = LocalAi::new();
        ai.commit_word("কেমন");
        let sugg = ai.suggest("a", "আ", 6);
        assert!(sugg.iter().any(|s| s == "আছো"));
    }

    #[test]
    fn adaptive_and_closed_loop_self_learning() {
        let mut ai = LocalAi::new();
        ai.reset_context();

        // Discover a brand-new personal word "স্বপ্নীল" via Roman "shopnil"
        ai.commit_with_feedback("shopnil", "স্বপ্নীল", 1, Some("শপ্নিল"));
        let sugg = ai.suggest("shop", "শপ", 6);
        assert!(sugg.iter().any(|s| s == "স্বপ্নীল"));

        // Closed-loop: overriding "শপ্নিল" with "স্বপ্নীল" repeatedly demotes "শপ্নিল"
        // and boosts "স্বপ্নীল" for "shopnil"
        ai.commit_with_feedback("shopnil", "স্বপ্নীল", 1, Some("শপ্নিল"));
        let sugg2 = ai.suggest("shopnil", "শপ্নিল", 6);
        assert_eq!(sugg2[1], "স্বপ্নীল");
        assert!(ai.self_corrections >= 2);
    }

    #[test]
    fn fuzzy_typo_and_morphology_work() {
        let ai = LocalAi::new();
        // Typo recovery via Damerau-Levenshtein on phonetic skeleton
        let typo = ai.suggest("dhonnbad", "ধন্ন্বাদ", 6);
        assert!(typo.iter().any(|s| s == "ধন্যবাদ"));

        // Morphological inflection generator
        let morph = ai.suggest("boigulo", "বইগুল", 6);
        assert!(morph.iter().any(|s| s == "বইগুলো"));

        let morph2 = ai.suggest("manushta", "মানুশ্তা", 6);
        assert!(morph2.iter().any(|s| s == "মানুষটা"));
    }

    #[test]
    fn char_lm_and_topic_spreading_activation_work() {
        let mut ai = LocalAi::new();
        ai.reset_context();

        // CharLM should prefer natural Bengali spelling over unnatural consonant clusters
        let natural = ai.char_lm.score_word("বাংলাদেশ");
        let unnatural = ai.char_lm.score_word("ক্ষ্ণ্প্ল");
        assert!(natural > unnatural);

        // 2-hop Topic Activation: committing "বৃষ্টি" activates "মেঘ" / "আকাশ"
        ai.commit_word("বৃষ্টি");
        assert!(ai.topic_activation("মেঘ") > 0);
        assert_eq!(ai.topic_activation("কম্পিউটার"), 0);
    }

    #[test]
    fn neural_ranker_beam_and_zero_char_next_word() {
        let mut ai = LocalAi::new();
        ai.reset_context();

        // SMS Banglish consonant skeleton
        let sms = ai.suggest("kmn", "ক্ম্ন", 6);
        assert!(sms.iter().any(|s| s == "কেমন"));

        // Zero-char next-word prediction after "কেমন"
        ai.commit_word("কেমন");
        let next = ai.predict_next_words(6);
        assert!(next.iter().any(|s| s == "আছো"));

        // Phonetic Beam Decoder generates multiple valid candidates
        let beamed = beam_decode("kotha", &ai.char_lm, 4);
        assert!(!beamed.is_empty());
    }
}
