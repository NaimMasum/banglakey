//! Avro Phonetic engine for BanglaKey.
//!
//! Converts Romanized ASCII input into Unicode Bengali using standard
//! Avro Phonetic rules with context-sensitive vowel/kar selection and
//! automatic conjunct (hasanta) formation.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TokenKind {
    None,
    Vowel,
    Consonant,
    Other,
}

/// Convert a Romanized ASCII buffer into Unicode Bengali, optionally applying
/// the built-in Avro autocorrect dictionary for common phonetic spellings.
pub fn convert_with_autocorrect(input: &str, autocorrect: bool) -> String {
    if autocorrect {
        if let Ok(idx) = AUTOCORRECT_DICT.binary_search_by_key(&input, |&(k, _)| k) {
            return AUTOCORRECT_DICT[idx].1.to_string();
        }
    }
    convert(input)
}

/// Convert a Romanized ASCII buffer into Unicode Bengali.
pub fn convert(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len * 3);
    let mut i = 0;
    let mut prev = TokenKind::None;

    while i < len {
        // 1. Try longest-match phonetic rules
        if let Some((consumed, text, kind)) = match_token(&input[i..], prev) {
            if kind == TokenKind::Consonant && prev == TokenKind::Consonant {
                out.push('\u{09CD}'); // Hasanta (্)
            }
            out.push_str(text);
            prev = kind;
            i += consumed;
            continue;
        }

        // 2. Fallback: copy single UTF-8 char as-is
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        prev = TokenKind::None;
        i += ch.len_utf8();
    }

    out
}

/// Match the longest Avro phonetic token at the start of `s`.
/// Returns `(bytes_consumed, replacement_str, token_kind)`.
fn match_token(s: &str, prev: TokenKind) -> Option<(usize, &'static str, TokenKind)> {
    let after_consonant = prev == TokenKind::Consonant;

    // --- 4-char patterns ---
    if s.starts_with("rrhi") {
        // Rare variant
        return Some((4, if after_consonant { "\u{09C3}" } else { "ঋ" }, TokenKind::Vowel));
    }

    // --- 3-char patterns ---
    if s.starts_with("rri") {
        return Some((3, if after_consonant { "\u{09C3}" } else { "ঋ" }, TokenKind::Vowel));
    }
    if s.starts_with("kSh") || s.starts_with("kkh") {
        return Some((3, "ক্ষ", TokenKind::Consonant));
    }
    if s.starts_with("jNG") {
        return Some((3, "জ্ঞ", TokenKind::Consonant));
    }
    if s.starts_with("...") {
        return Some((3, "...", TokenKind::Other));
    }

    // --- 2-char patterns ---
    // Vowels
    if s.starts_with("ee") {
        return Some((2, if after_consonant { "ী" } else { "ঈ" }, TokenKind::Vowel));
    }
    if s.starts_with("oo") {
        return Some((2, if after_consonant { "ূ" } else { "ঊ" }, TokenKind::Vowel));
    }
    if s.starts_with("OI") {
        return Some((2, if after_consonant { "ৈ" } else { "ঐ" }, TokenKind::Vowel));
    }
    if s.starts_with("OU") {
        return Some((2, if after_consonant { "ৌ" } else { "ঔ" }, TokenKind::Vowel));
    }

    // Consonants & special 2-char
    if s.starts_with("kh") {
        return Some((2, "খ", TokenKind::Consonant));
    }
    if s.starts_with("gh") {
        return Some((2, "ঘ", TokenKind::Consonant));
    }
    if s.starts_with("Ng") {
        return Some((2, "ঙ", TokenKind::Consonant));
    }
    if s.starts_with("ng") {
        return Some((2, "ং", TokenKind::Other));
    }
    if s.starts_with("ch") {
        return Some((2, "ছ", TokenKind::Consonant));
    }
    if s.starts_with("jh") {
        return Some((2, "ঝ", TokenKind::Consonant));
    }
    if s.starts_with("NG") {
        return Some((2, "ঞ", TokenKind::Consonant));
    }
    if s.starts_with("Th") {
        return Some((2, "ঠ", TokenKind::Consonant));
    }
    if s.starts_with("Dh") {
        return Some((2, "ঢ", TokenKind::Consonant));
    }
    if s.starts_with("th") {
        return Some((2, "থ", TokenKind::Consonant));
    }
    if s.starts_with("dh") {
        return Some((2, "ধ", TokenKind::Consonant));
    }
    if s.starts_with("ph") {
        return Some((2, "ফ", TokenKind::Consonant));
    }
    if s.starts_with("bh") {
        return Some((2, "ভ", TokenKind::Consonant));
    }
    if s.starts_with("sh") {
        return Some((2, "শ", TokenKind::Consonant));
    }
    if s.starts_with("Sh") {
        return Some((2, "ষ", TokenKind::Consonant));
    }
    if s.starts_with("Rh") {
        return Some((2, "ঢ়", TokenKind::Consonant));
    }
    if s.starts_with("t`") {
        return Some((2, "ৎ", TokenKind::Other));
    }
    if s.starts_with(",,") {
        return Some((2, "\u{09CD}", TokenKind::Other));
    }
    if s.starts_with("..") {
        return Some((2, ".", TokenKind::Other));
    }
    if s.starts_with("::") {
        return Some((2, ":", TokenKind::Other));
    }

    // --- 1-char patterns ---
    let b = s.as_bytes()[0];
    match b {
        // Vowels
        b'o' => Some((1, if after_consonant { "" } else { "অ" }, TokenKind::Vowel)),
        b'a' => Some((1, if after_consonant { "া" } else { "আ" }, TokenKind::Vowel)),
        b'i' => Some((1, if after_consonant { "ি" } else { "ই" }, TokenKind::Vowel)),
        b'I' => Some((1, if after_consonant { "ী" } else { "ঈ" }, TokenKind::Vowel)),
        b'u' => Some((1, if after_consonant { "ু" } else { "উ" }, TokenKind::Vowel)),
        b'U' => Some((1, if after_consonant { "ূ" } else { "ঊ" }, TokenKind::Vowel)),
        b'e' => Some((1, if after_consonant { "ে" } else { "এ" }, TokenKind::Vowel)),
        b'O' => Some((1, if after_consonant { "ো" } else { "ও" }, TokenKind::Vowel)),

        // Consonants
        b'k' => Some((1, "ক", TokenKind::Consonant)),
        b'g' => Some((1, "গ", TokenKind::Consonant)),
        b'c' => Some((1, "চ", TokenKind::Consonant)),
        b'j' => Some((1, "জ", TokenKind::Consonant)),
        b'T' => Some((1, "ট", TokenKind::Consonant)),
        b'D' => Some((1, "ড", TokenKind::Consonant)),
        b'N' => Some((1, "ণ", TokenKind::Consonant)),
        b't' => Some((1, "ত", TokenKind::Consonant)),
        b'd' => Some((1, "দ", TokenKind::Consonant)),
        b'n' => Some((1, "ন", TokenKind::Consonant)),
        b'p' => Some((1, "প", TokenKind::Consonant)),
        b'f' => Some((1, "ফ", TokenKind::Consonant)),
        b'b' => Some((1, "ব", TokenKind::Consonant)),
        b'v' => Some((1, "ভ", TokenKind::Consonant)),
        b'm' => Some((1, "ম", TokenKind::Consonant)),
        b'z' => Some((1, "য", TokenKind::Consonant)),
        b'r' => Some((1, "র", TokenKind::Consonant)),
        b'l' => Some((1, "ল", TokenKind::Consonant)),
        b'S' => Some((1, "শ", TokenKind::Consonant)),
        b's' => Some((1, "স", TokenKind::Consonant)),
        b'h' => Some((1, "হ", TokenKind::Consonant)),
        b'R' => Some((1, "ড়", TokenKind::Consonant)),
        b'y' => {
            if after_consonant {
                Some((1, "য", TokenKind::Consonant)) // becomes ্য via auto-hasanta
            } else {
                Some((1, "য়", TokenKind::Consonant))
            }
        }
        b'Y' => Some((1, "য়", TokenKind::Consonant)),
        b'Z' => Some((1, "য", TokenKind::Consonant)),
        b'w' => {
            if after_consonant {
                Some((1, "ব", TokenKind::Consonant)) // becomes ্ব via auto-hasanta
            } else {
                Some((1, "ও", TokenKind::Vowel))
            }
        }
        b'q' => Some((1, "ক", TokenKind::Consonant)),
        b'x' => {
            if prev == TokenKind::None {
                Some((1, "এক্স", TokenKind::Consonant))
            } else {
                Some((1, "ক্স", TokenKind::Consonant))
            }
        }

        // Case-insensitive fallbacks for uppercase letters without distinct uppercase rules
        b'A' => Some((1, if after_consonant { "া" } else { "আ" }, TokenKind::Vowel)),
        b'E' => Some((1, if after_consonant { "ে" } else { "এ" }, TokenKind::Vowel)),
        b'B' => Some((1, "ব", TokenKind::Consonant)),
        b'C' => Some((1, "চ", TokenKind::Consonant)),
        b'F' => Some((1, "ফ", TokenKind::Consonant)),
        b'G' => Some((1, "গ", TokenKind::Consonant)),
        b'H' => Some((1, "হ", TokenKind::Consonant)),
        b'J' => Some((1, "জ", TokenKind::Consonant)),
        b'K' => Some((1, "ক", TokenKind::Consonant)),
        b'L' => Some((1, "ল", TokenKind::Consonant)),
        b'M' => Some((1, "ম", TokenKind::Consonant)),
        b'P' => Some((1, "প", TokenKind::Consonant)),
        b'Q' => Some((1, "ক", TokenKind::Consonant)),
        b'V' => Some((1, "ভ", TokenKind::Consonant)),
        b'W' => Some((1, if after_consonant { "ব" } else { "ও" }, if after_consonant { TokenKind::Consonant } else { TokenKind::Vowel })),
        b'X' => Some((1, if prev == TokenKind::None { "এক্স" } else { "ক্স" }, TokenKind::Consonant)),

        // Symbols & punctuation
        b'.' => Some((1, "।", TokenKind::Other)),
        b':' => Some((1, "ঃ", TokenKind::Other)),
        b'^' => Some((1, "ঁ", TokenKind::Other)),
        b'$' => Some((1, "৳", TokenKind::Other)),
        b'`' => Some((1, "", TokenKind::None)), // silent separator to break conjuncts / force standalone vowel

        // Bengali numerals
        b'0' => Some((1, "০", TokenKind::Other)),
        b'1' => Some((1, "১", TokenKind::Other)),
        b'2' => Some((1, "২", TokenKind::Other)),
        b'3' => Some((1, "৩", TokenKind::Other)),
        b'4' => Some((1, "৪", TokenKind::Other)),
        b'5' => Some((1, "৫", TokenKind::Other)),
        b'6' => Some((1, "৬", TokenKind::Other)),
        b'7' => Some((1, "৭", TokenKind::Other)),
        b'8' => Some((1, "৮", TokenKind::Other)),
        b'9' => Some((1, "৯", TokenKind::Other)),

        _ => None,
    }
}

/// Compute the minimal UTF-16 edit `(backspaces_needed, utf16_units_to_type)`
/// to transform `prev_bn` into `next_bn`.
pub fn minimal_utf16_diff(prev_bn: &str, next_bn: &str) -> (usize, Vec<u16>) {
    let prev_u16: Vec<u16> = prev_bn.encode_utf16().collect();
    let next_u16: Vec<u16> = next_bn.encode_utf16().collect();

    let mut common = 0;
    let max_common = prev_u16.len().min(next_u16.len());
    while common < max_common && prev_u16[common] == next_u16[common] {
        common += 1;
    }

    let backspaces = prev_u16.len() - common;
    let to_type = next_u16[common..].to_vec();
    (backspaces, to_type)
}

/// Sorted `(roman_phonetic, bengali_word)` autocorrect dictionary.
/// Must remain strictly sorted in ascending ASCII order by key for binary search.
static AUTOCORRECT_DICT: &[(&str, &str)] = &[
    ("accha", "আচ্ছা"),
    ("agoon", "আগুন"),
    ("agun", "আগুন"),
    ("amader", "আমাদের"),
    ("apnar", "আপনার"),
    ("apni", "আপনি"),
    ("ashbo", "আসবো"),
    ("ashole", "আসলে"),
    ("asole", "আসলে"),
    ("baire", "বাইরে"),
    ("bakko", "বাক্য"),
    ("bari", "বাড়ি"),
    ("batash", "বাতাস"),
    ("bhabchi", "ভাবছি"),
    ("bhalo", "ভালো"),
    ("bhalobasha", "ভালোবাসা"),
    ("bhalobashi", "ভালোবাসি"),
    ("bharosa", "ভরসা"),
    ("bhasha", "ভাষা"),
    ("biggan", "বিজ্ঞান"),
    ("bikal", "বিকাল"),
    ("bikel", "বিকেল"),
    ("bishoy", "বিষয়"),
    ("bissas", "বিশ্বাস"),
    ("biswas", "বিশ্বাস"),
    ("bolo", "বলো"),
    ("bondhu", "বন্ধু"),
    ("boro", "বড়"),
    ("bristi", "বৃষ্টি"),
    ("bujhlam", "বুঝলাম"),
    ("bujhte", "বুঝতে"),
    ("chithi", "চিঠি"),
    ("chokh", "চোখ"),
    ("cholo", "চলো"),
    ("choto", "ছোট"),
    ("dekho", "দেখো"),
    ("dhonnobad", "ধন্যবাদ"),
    ("drishti", "দৃষ্টি"),
    ("dukho", "দুঃখ"),
    ("dukkho", "দুঃখ"),
    ("ekdom", "একদম"),
    ("ekhon", "এখন"),
    ("gari", "গাড়ি"),
    ("ghonta", "ঘণ্টা"),
    ("ghumo", "ঘুমো"),
    ("gyan", "জ্ঞান"),
    ("hashi", "হাসি"),
    ("holo", "হলো"),
    ("hothat", "হঠাৎ"),
    ("hoyeche", "হয়েছে"),
    ("hridoy", "হৃদয়"),
    ("jibon", "জীবন"),
    ("kagoj", "কাগজ"),
    ("kalo", "কালো"),
    ("karon", "কারণ"),
    ("khabo", "খাবো"),
    ("khola", "খোলা"),
    ("kichu", "কিছু"),
    ("kichui", "কিছুই"),
    ("kono", "কোনো"),
    ("korbo", "করবো"),
    ("korchi", "করছি"),
    ("kosto", "কষ্ট"),
    ("kothao", "কোথাও"),
    ("kothay", "কোথায়"),
    ("kothin", "কঠিন"),
    ("manush", "মানুষ"),
    ("mishti", "মিষ্টি"),
    ("mittha", "মিথ্যা"),
    ("neel", "নীল"),
    ("nil", "নীল"),
    ("nodi", "নদী"),
    ("oboshoy", "অবশ্যই"),
    ("obosshoi", "অবশ্যই"),
    ("okhane", "ওখানে"),
    ("onurodh", "অনুরোধ"),
    ("oshombhob", "অসম্ভব"),
    ("osombhob", "অসম্ভব"),
    ("pahar", "পাহাড়"),
    ("parbo", "পারবো"),
    ("parchi", "পারছি"),
    ("porikkha", "পরীক্ষা"),
    ("prithibi", "পৃথিবী"),
    ("proshno", "প্রশ্ন"),
    ("prothome", "প্রথমে"),
    ("proyojon", "প্রয়োজন"),
    ("purono", "পুরনো"),
    ("purush", "পুরুষ"),
    ("raat", "রাত"),
    ("sadhin", "স্বাধীন"),
    ("sagor", "সাগর"),
    ("shesh", "শেষ"),
    ("shikkha", "শিক্ষা"),
    ("shishsho", "শিষ্য"),
    ("shobdo", "শব্দ"),
    ("shobuj", "সবুজ"),
    ("shokal", "সকাল"),
    ("shombhob", "সম্ভব"),
    ("shomossha", "সমস্যা"),
    ("shomoy", "সময়"),
    ("shondha", "সন্ধ্যা"),
    ("shorir", "শরীর"),
    ("shorkar", "সরকার"),
    ("shuno", "শোনো"),
    ("shuvo", "শুভ"),
    ("sokal", "সকাল"),
    ("sombhob", "সম্ভব"),
    ("somossa", "সমস্যা"),
    ("somoy", "সময়"),
    ("sondha", "সন্ধ্যা"),
    ("sorkar", "সরকার"),
    ("sotti", "সত্যি"),
    ("sristi", "সৃষ্টি"),
    ("sundor", "সুন্দর"),
    ("swadhin", "স্বাধীন"),
    ("thako", "থাকো"),
    ("thanda", "ঠান্ডা"),
    ("thik", "ঠিক"),
    ("thikana", "ঠিকানা"),
    ("toke", "তোকে"),
    ("tomake", "তোমাকে"),
    ("tomar", "তোমার"),
    ("tomra", "তোমরা"),
    ("tor", "তোর"),
    ("uttar", "উত্তর"),
    ("uttor", "উত্তর"),
    ("valo", "ভালো"),
    ("valobasha", "ভালোবাসা"),
    ("valobashi", "ভালোবাসি"),
    ("vorosha", "ভরসা"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_words() {
        assert_eq!(convert("ami"), "আমি");
        assert_eq!(convert("bangla"), "বাংলা");
        assert_eq!(convert("bangladesh"), "বাংলাদেশ");
        assert_eq!(convert("kotha"), "কথা");
        assert_eq!(convert("desh"), "দেশ");
        assert_eq!(convert("protidin"), "প্রতিদিন");
        assert_eq!(convert("tumi"), "তুমি");
        assert_eq!(convert("kemon"), "কেমন");
        assert_eq!(convert("valO"), "ভালো");
        assert_eq!(convert("sOnar"), "সোনার");
        assert_eq!(convert("shOnar"), "শোনার");
    }

    #[test]
    fn conjuncts_and_kars() {
        assert_eq!(convert("prothom"), "প্রথম");
        assert_eq!(convert("swadhIn"), "স্বাধীন");
        assert_eq!(convert("swadheen"), "স্বাধীন");
        assert_eq!(convert("sotyo"), "সত্য");
        assert_eq!(convert("bidya"), "বিদ্যা");
        assert_eq!(convert("rriShi"), "ঋষি");
        assert_eq!(convert("krriShi"), "কৃষি");
        assert_eq!(convert("kShoma"), "ক্ষমা");
        assert_eq!(convert("jNGan"), "জ্ঞান");
        assert_eq!(convert("t`"), "ৎ");
        assert_eq!(convert("hoThat`"), "হঠাৎ");
    }

    #[test]
    fn numbers_and_punctuation() {
        assert_eq!(convert("2026."), "২০২৬।");
        assert_eq!(convert(".."), ".");
        assert_eq!(convert("100$"), "১০০৳");
        assert_eq!(convert("ca^d"), "চাঁদ");
    }

    #[test]
    fn minimal_diff_works() {
        // "আ" -> "আম" -> "আমি"
        let (bs, add) = minimal_utf16_diff("আ", "আম");
        assert_eq!(bs, 0);
        assert_eq!(String::from_utf16(&add).unwrap(), "ম");

        let (bs, add) = minimal_utf16_diff("অ", "আ");
        assert_eq!(bs, 1);
        assert_eq!(String::from_utf16(&add).unwrap(), "আ");
    }

    #[test]
    fn autocorrect_dict_is_sorted_and_works() {
        for win in AUTOCORRECT_DICT.windows(2) {
            assert!(
                win[0].0 < win[1].0,
                "AUTOCORRECT_DICT not strictly sorted: {:?} >= {:?}",
                win[0].0,
                win[1].0
            );
        }

        assert_eq!(convert_with_autocorrect("dhonnobad", true), "ধন্যবাদ");
        assert_eq!(convert_with_autocorrect("valobasha", true), "ভালোবাসা");
        assert_eq!(convert_with_autocorrect("thik", true), "ঠিক");
        assert_eq!(convert_with_autocorrect("sundor", true), "সুন্দর");
        assert_eq!(convert_with_autocorrect("hothat", true), "হঠাৎ");
        assert_eq!(convert_with_autocorrect("thik", false), "থিক");
        assert_eq!(convert_with_autocorrect("ami", true), "আমি");
    }
}
