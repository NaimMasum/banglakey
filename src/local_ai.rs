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

pub struct LocalAi {
    lexicon: Vec<LexEntry>,
    user_unigrams: HashMap<String, i32>,
    user_bigrams: HashMap<(String, String), i32>,
    user_trigrams: HashMap<(String, String, String), i32>,
    /// Learned `(roman_key, bn_word) -> reinforcement_score`.
    user_roman_map: HashMap<(String, String), i32>,
    /// Discovered personal words `(roman_key -> bn_word)` for prefix matching.
    user_vocab: HashMap<String, String>,
    prev2_word: String,
    prev_word: String,
    last_committed_roman: String,
    last_committed_bn: String,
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
        let mut ai = Self {
            lexicon,
            user_unigrams: HashMap::new(),
            user_bigrams: HashMap::new(),
            user_trigrams: HashMap::new(),
            user_roman_map: HashMap::new(),
            user_vocab: HashMap::new(),
            prev2_word: String::new(),
            prev_word: String::new(),
            last_committed_roman: String::new(),
            last_committed_bn: String::new(),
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
        self.last_committed_bn.clear();
        self.last_committed_roman.clear();
    }

    fn score_context_and_personal(&self, lower: &str, bn: &str) -> i32 {
        let mut bonus = 0i32;

        // Trigram context boost (strongest)
        if !self.prev2_word.is_empty() && !self.prev_word.is_empty() {
            if let Some(&cnt) = self.user_trigrams.get(&(
                self.prev2_word.clone(),
                self.prev_word.clone(),
                bn.to_string(),
            )) {
                bonus += cnt.clamp(-5, 25) * 140;
            }
        }

        // Bigram context boost (built-in + learned)
        if !self.prev_word.is_empty() {
            for &(p, n, boost) in BIGRAMS {
                if p == self.prev_word && n == bn {
                    bonus += boost as i32;
                }
            }
            if let Some(&cnt) = self
                .user_bigrams
                .get(&(self.prev_word.clone(), bn.to_string()))
            {
                bonus += cnt.clamp(-6, 25) * 95;
            }
        }

        // Roman -> Bengali closed-loop reinforcement
        if let Some(&cnt) = self
            .user_roman_map
            .get(&(lower.to_string(), bn.to_string()))
        {
            bonus += cnt.clamp(-10, 40) * 160;
        }

        // Personal unigram frequency boost
        if let Some(&cnt) = self.user_unigrams.get(bn) {
            bonus += cnt.clamp(0, 60) * 30;
        }

        bonus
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

        // 1. Score built-in expanded lexicon (precomputed skeletons -> zero per-entry alloc)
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
            }

            if score == 0 {
                continue;
            }

            score += self.score_context_and_personal(&lower, entry.bn);
            scored.push((entry.bn.to_string(), score));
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
}
