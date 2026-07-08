//! Deterministic, offline transliteration of non-Latin scripts into
//! texting-style Roman Latin — an opt-in post-ASR transform (`romanize_output`).
//!
//! Two engines share one dispatcher ([`romanize`]):
//!
//! * **Devanagari → Roman** — Hindi / Marathi / Nepali, and Urdu spoken through
//!   the Whisper `hi` lane (Devanagari writes short vowels, so it romanizes
//!   losslessly; Perso-Arabic does not). Ported 1:1 from the shipped
//!   `transliteration.ts` — same schwa deletion, positional long vowels, labial
//!   anusvara, and nukta (z/f/q) handling.
//! * **Cyrillic → Latin** — a practical, diacritic-free scheme tuned for Russian
//!   ("Привет" → "Privet"), case-preserving.
//!
//! Every function is pure, stateless, idempotent, and a **no-op on text with no
//! supported script**, so English — and code-switched English — passes through
//! byte-identical. That is what makes the feature safe to run on every
//! dictation once the toggle is on.

// ---------------------------------------------------------------------------
// Devanagari → Roman  (ported from suprkernel/app/src/services/transliteration.ts)
// ---------------------------------------------------------------------------

const VIRAMA: char = '\u{094D}';
const NUKTA: char = '\u{093C}';

fn is_zero_width(c: char) -> bool {
    c == '\u{200C}' || c == '\u{200D}'
}

/// Anusvara / chandrabindu — nasal signs.
fn is_nasal_sign(c: char) -> bool {
    c == '\u{0902}' || c == '\u{0901}'
}

/// Labials — anusvara assimilates to 'm' before these ("कंपनी" = kampani).
fn is_labial(c: char) -> bool {
    matches!(c, 'प' | 'फ' | 'ब' | 'भ' | 'म' | '\u{095E}')
}

fn consonant(c: char) -> Option<&'static str> {
    Some(match c {
        'क' => "k",
        'ख' => "kh",
        'ग' => "g",
        'घ' => "gh",
        'ङ' => "n",
        'च' => "ch",
        'छ' => "chh",
        'ज' => "j",
        'झ' => "jh",
        'ञ' => "n",
        'ट' => "t",
        'ठ' => "th",
        'ड' => "d",
        'ढ' => "dh",
        'ण' => "n",
        'त' => "t",
        'थ' => "th",
        'द' => "d",
        'ध' => "dh",
        'न' => "n",
        'प' => "p",
        'फ' => "ph",
        'ब' => "b",
        'भ' => "bh",
        'म' => "m",
        'य' => "y",
        'र' => "r",
        'ल' => "l",
        'ळ' => "l",
        'व' => "v",
        'श' => "sh",
        'ष' => "sh",
        'स' => "s",
        'ह' => "h",
        // Precomposed nukta consonants (Urdu-borrowed sounds), U+0958..U+095F.
        '\u{0958}' => "q",
        '\u{0959}' => "kh",
        '\u{095A}' => "gh",
        '\u{095B}' => "z",
        '\u{095C}' => "r",
        '\u{095D}' => "rh",
        '\u{095E}' => "f",
        '\u{095F}' => "y",
        _ => return None,
    })
}

/// Nukta applied as a combining mark to a base consonant.
fn nukta_variant(c: char) -> Option<&'static str> {
    Some(match c {
        'क' => "q",
        'ख' => "kh",
        'ग' => "gh",
        'ज' => "z",
        'ड' => "r",
        'ढ' => "rh",
        'फ' => "f",
        'य' => "y",
        _ => return None,
    })
}

/// Long-vowel markers ("A"/"I"/"U") are resolved by position; everything else
/// is emitted verbatim.
fn independent_vowel(c: char) -> Option<&'static str> {
    Some(match c {
        'अ' => "a",
        'आ' => "A",
        'इ' => "i",
        'ई' => "I",
        'उ' => "u",
        'ऊ' => "U",
        'ऋ' => "ri",
        'ए' => "e",
        'ऐ' => "ai",
        'ओ' => "o",
        'औ' => "au",
        'ऑ' => "o",
        'ऍ' => "e",
        _ => return None,
    })
}

fn matra(c: char) -> Option<&'static str> {
    Some(match c {
        'ा' => "A",
        'ि' => "i",
        'ी' => "I",
        'ु' => "u",
        'ू' => "U",
        'ृ' => "ri",
        'े' => "e",
        'ै' => "ai",
        'ो' => "o",
        'ौ' => "au",
        'ॉ' => "o",
        'ॅ' => "e",
        _ => return None,
    })
}

fn sign(c: char) -> Option<&'static str> {
    Some(match c {
        '\u{0902}' => "n",
        '\u{0901}' => "n",
        '\u{0903}' => "h",
        '\u{093D}' => "",
        '\u{0964}' => ".",
        '\u{0965}' => ".",
        _ => return None,
    })
}

fn digit(c: char) -> Option<&'static str> {
    Some(match c {
        '०' => "0",
        '१' => "1",
        '२' => "2",
        '३' => "3",
        '४' => "4",
        '५' => "5",
        '६' => "6",
        '७' => "7",
        '८' => "8",
        '९' => "9",
        _ => return None,
    })
}

fn is_consonant(c: Option<char>) -> bool {
    c.is_some_and(|c| consonant(c).is_some())
}

/// A "word letter" — a consonant, vowel, matra, or a nasal sign. Nasal signs
/// continue the word so a bare consonant + anusvara keeps its inherent vowel
/// ("बंद" = band, not "bnd").
fn is_word_letter(c: Option<char>) -> bool {
    c.is_some_and(|c| {
        consonant(c).is_some()
            || independent_vowel(c).is_some()
            || matra(c).is_some()
            || is_nasal_sign(c)
    })
}

/// Resolve a long-vowel marker by what follows it: doubled before a consonant
/// in the same word, short otherwise (word end, nasal-then-end, or another
/// vowel — "jaega", "nahin", "kya").
fn resolve_vowel(mark: &'static str, chars: &[char], next_index: usize) -> &'static str {
    // Only A/I/U are positional long vowels; any other marker is its own output.
    if mark != "A" && mark != "I" && mark != "U" {
        return mark;
    }
    let mut j = next_index;
    while j < chars.len() && (is_nasal_sign(chars[j]) || is_zero_width(chars[j])) {
        j += 1;
    }
    let long = is_consonant(chars.get(j).copied());
    match mark {
        "A" => {
            if long {
                "aa"
            } else {
                "a"
            }
        }
        "I" => {
            if long {
                "ee"
            } else {
                "i"
            }
        }
        _ => {
            if long {
                "oo"
            } else {
                "u"
            }
        }
    }
}

/// True if `text` contains any Devanagari (Unicode block U+0900..U+097F).
pub fn has_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
}

/// Convert Devanagari to lowercase, diacritic-free Roman "texting style".
/// Latin text, digits, and punctuation pass through untouched.
pub fn devanagari_to_roman(text: &str) -> String {
    if text.is_empty() || !has_devanagari(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_zero_width(c) {
            i += 1;
            continue;
        }

        if let Some(mut cons) = consonant(c) {
            // Decomposed nukta rides as a combining mark on the base consonant.
            if chars.get(i + 1) == Some(&NUKTA) {
                if let Some(nv) = nukta_variant(c) {
                    cons = nv;
                }
                i += 1;
            }
            let next = chars.get(i + 1).copied();
            if next == Some(VIRAMA) {
                out.push_str(cons); // cluster — no inherent vowel
                i += 1;
            } else if let Some(m) = next.and_then(matra) {
                out.push_str(cons);
                out.push_str(resolve_vowel(m, &chars, i + 2));
                i += 1;
            } else if is_word_letter(next) {
                out.push_str(cons);
                out.push('a');
            } else {
                out.push_str(cons); // final schwa deletion
            }
            i += 1;
            continue;
        }

        if let Some(v) = independent_vowel(c) {
            out.push_str(resolve_vowel(v, &chars, i + 1));
            i += 1;
            continue;
        }

        if let Some(s) = sign(c) {
            if is_nasal_sign(c) && chars.get(i + 1).copied().is_some_and(is_labial) {
                out.push('m');
            } else {
                out.push_str(s);
            }
            i += 1;
            continue;
        }

        if let Some(d) = digit(c) {
            out.push_str(d);
            i += 1;
            continue;
        }

        out.push(c); // Latin / punctuation / anything else passes through
        i += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// Cyrillic → Latin  (practical, diacritic-free, tuned for Russian)
// ---------------------------------------------------------------------------

/// True if `text` contains any Cyrillic (Unicode block U+0400..U+04FF).
pub fn has_cyrillic(text: &str) -> bool {
    text.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}

fn cyrillic_lower(c: char) -> Option<&'static str> {
    Some(match c {
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "g",
        'д' => "d",
        'е' => "e",
        'ё' => "yo",
        'ж' => "zh",
        'з' => "z",
        'и' => "i",
        'й' => "y",
        'к' => "k",
        'л' => "l",
        'м' => "m",
        'н' => "n",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'у' => "u",
        'ф' => "f",
        'х' => "kh",
        'ц' => "ts",
        'ч' => "ch",
        'ш' => "sh",
        'щ' => "shch",
        'ъ' => "",
        'ы' => "y",
        'ь' => "",
        'э' => "e",
        'ю' => "yu",
        'я' => "ya",
        // Common non-Russian Cyrillic letters (Ukrainian etc.).
        'і' => "i",
        'ї' => "yi",
        'є' => "ye",
        'ґ' => "g",
        _ => return None,
    })
}

/// Convert Cyrillic to Latin, preserving case ("Москва" → "Moskva"). Non-Cyrillic
/// characters pass through untouched.
pub fn cyrillic_to_roman(text: &str) -> String {
    if !has_cyrillic(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        if let Some(r) = cyrillic_lower(c) {
            out.push_str(r);
        } else if c.is_uppercase() {
            match c.to_lowercase().next().and_then(cyrillic_lower) {
                Some(r) => {
                    // A capital in an all-caps run (a neighbor is also uppercase)
                    // uppercases its whole mapping ("ЖКХ" → "ZHKKH"); a capital
                    // starting a normal word only title-cases it ("Ж" → "Zh",
                    // "Москва" → "Moskva").
                    let prev_upper = i > 0 && chars[i - 1].is_uppercase();
                    let next_upper = chars.get(i + 1).is_some_and(|n| n.is_uppercase());
                    if prev_upper || next_upper {
                        out.extend(r.chars().flat_map(char::to_uppercase));
                    } else {
                        let mut it = r.chars();
                        if let Some(f) = it.next() {
                            out.extend(f.to_uppercase());
                            out.push_str(it.as_str());
                        }
                    }
                }
                None => out.push(c),
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Dispatcher
// ---------------------------------------------------------------------------

/// Romanize any supported non-Latin script into texting-style Roman Latin.
/// A no-op on text that has no supported script, so English passes through
/// byte-identical. Idempotent — the output is Latin, so a second pass is inert.
pub fn romanize(text: &str) -> String {
    let mut out = text.to_string();
    if has_devanagari(&out) {
        out = devanagari_to_roman(&out);
    }
    if has_cyrillic(&out) {
        out = cyrillic_to_roman(&out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Devanagari (ported verbatim from transliteration.test.ts) ---

    #[test]
    fn romanizes_the_canonical_greeting() {
        assert_eq!(devanagari_to_roman("क्या हाल है"), "kya haal hai");
    }

    #[test]
    fn final_schwa_deletion() {
        assert_eq!(devanagari_to_roman("काम"), "kaam");
        assert_eq!(devanagari_to_roman("सब"), "sab");
        assert_eq!(devanagari_to_roman("ठीक"), "theek");
    }

    #[test]
    fn long_vowels_doubled_midword_single_at_end() {
        assert_eq!(devanagari_to_roman("ज़रूरी"), "zaroori");
        assert_eq!(devanagari_to_roman("नहीं"), "nahin");
        assert_eq!(devanagari_to_roman("भी"), "bhi");
    }

    #[test]
    fn consonant_clusters_via_virama() {
        assert_eq!(devanagari_to_roman("नमस्ते"), "namaste");
        assert_eq!(devanagari_to_roman("मुझे"), "mujhe");
    }

    #[test]
    fn independent_vowels_and_nasalization() {
        assert_eq!(devanagari_to_roman("आप कैसे हैं"), "aap kaise hain");
        assert_eq!(devanagari_to_roman("मैं ठीक हूं"), "main theek hun");
    }

    #[test]
    fn bare_consonant_anusvara_keeps_vowel() {
        // Review-confirmed defect class: consonant + anusvara with NO matra
        // ("band", "rang", "pasand") must not trigger mid-word schwa deletion.
        assert_eq!(devanagari_to_roman("बंद"), "band");
        assert_eq!(devanagari_to_roman("रंग"), "rang");
        assert_eq!(devanagari_to_roman("पसंद"), "pasand");
        // Anusvara assimilates to 'm' before a labial consonant.
        assert_eq!(devanagari_to_roman("कंपनी"), "kampani");
    }

    #[test]
    fn common_meeting_words() {
        assert_eq!(devanagari_to_roman("मीटिंग"), "meeting");
        assert_eq!(devanagari_to_roman("कल तक हो जाएगा"), "kal tak ho jaega");
    }

    #[test]
    fn latin_digits_and_punctuation_pass_through() {
        assert_eq!(
            devanagari_to_roman("Project Alpha ठीक है, right?"),
            "Project Alpha theek hai, right?"
        );
        assert_eq!(
            devanagari_to_roman("क्या 5 बजे ठीक है?"),
            "kya 5 baje theek hai?"
        );
    }

    #[test]
    fn danda_to_period_and_devanagari_digits() {
        assert_eq!(devanagari_to_roman("ठीक है।"), "theek hai.");
        assert_eq!(devanagari_to_roman("२०२६"), "2026");
    }

    #[test]
    fn nukta_consonants_z_f_q() {
        assert_eq!(devanagari_to_roman("ज़रा"), "zara");
        assert_eq!(devanagari_to_roman("फ़ोन"), "fon");
    }

    #[test]
    fn pure_latin_and_empty_pass_through() {
        let s = "What's the rollback plan for Friday?";
        assert_eq!(devanagari_to_roman(s), s);
        assert_eq!(devanagari_to_roman(""), "");
    }

    #[test]
    fn has_devanagari_detects_content() {
        assert!(has_devanagari("क्या हाल है"));
        assert!(has_devanagari("mixed ठीक text"));
        assert!(!has_devanagari("kya haal hai"));
        assert!(!has_devanagari(""));
    }

    // --- Cyrillic ---

    #[test]
    fn cyrillic_basic_words() {
        assert_eq!(cyrillic_to_roman("привет"), "privet");
        assert_eq!(cyrillic_to_roman("спасибо"), "spasibo");
        assert_eq!(cyrillic_to_roman("хорошо"), "khorosho");
        assert_eq!(cyrillic_to_roman("да"), "da");
    }

    #[test]
    fn cyrillic_preserves_case() {
        assert_eq!(cyrillic_to_roman("Москва"), "Moskva");
        assert_eq!(cyrillic_to_roman("Россия"), "Rossiya");
        assert_eq!(cyrillic_to_roman("Привет, мир"), "Privet, mir");
    }

    #[test]
    fn cyrillic_all_caps_uppercases_whole_mapping() {
        // Multi-char letters (ж→zh, х→kh) in an all-caps run must upper-case the
        // whole expansion, not just the first letter.
        assert_eq!(cyrillic_to_roman("ЖКХ"), "ZHKKH");
        assert_eq!(cyrillic_to_roman("ХОРОШО"), "KHOROSHO");
        // A lone capital still title-cases.
        assert_eq!(cyrillic_to_roman("Ж"), "Zh");
    }

    #[test]
    fn cyrillic_passthrough_and_detection() {
        assert_eq!(cyrillic_to_roman("OK привет 5!"), "OK privet 5!");
        assert_eq!(cyrillic_to_roman("plain latin"), "plain latin");
        assert!(has_cyrillic("привет"));
        assert!(!has_cyrillic("privet"));
    }

    // --- Dispatcher ---

    #[test]
    fn romanize_dispatches_by_script_and_is_noop_on_latin() {
        assert_eq!(romanize("क्या हाल है"), "kya haal hai");
        assert_eq!(romanize("Москва"), "Moskva");
        let english = "Ship the release on Friday.";
        assert_eq!(romanize(english), english);
    }

    #[test]
    fn romanize_is_idempotent() {
        let once = romanize("क्या हाल है");
        assert_eq!(romanize(&once), once);
        let once_cyr = romanize("Привет");
        assert_eq!(romanize(&once_cyr), once_cyr);
    }
}
