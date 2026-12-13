use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};

const MINED_RULES: &str = include_str!("../../resources/rules/mined_rules.tsv");
const LEXICON_EXCEPTIONS: &str = include_str!("../../resources/rules/lexicon_exceptions.tsv");
const MARKS: &str = "ါာိီုူေဲံ့း်ျြွှ";
const VOWEL_FINAL_MARKS: &str = "ါာိီုူေဲံ့း်";

static ONSET: Lazy<HashMap<char, &'static str>> = Lazy::new(|| {
    HashMap::from([
        ('က', "k"),
        ('ခ', "kʰ"),
        ('ဂ', "g"),
        ('ဃ', "g"),
        ('င', "ŋ"),
        ('စ', "s"),
        ('ဆ', "sʰ"),
        ('ဇ', "z"),
        ('ဈ', "z"),
        ('ည', "ɲ"),
        ('ဉ', "ɲ"),
        ('ဋ', "t"),
        ('ဌ', "tʰ"),
        ('ဍ', "d"),
        ('ဎ', "d"),
        ('ဏ', "n"),
        ('တ', "t"),
        ('ထ', "tʰ"),
        ('ဒ', "d"),
        ('ဓ', "d"),
        ('န', "n"),
        ('ပ', "p"),
        ('ဖ', "pʰ"),
        ('ဗ', "b"),
        ('ဘ', "b"),
        ('မ', "m"),
        ('ယ', "j"),
        ('ရ', "j"),
        ('လ', "l"),
        ('ဝ', "w"),
        ('သ', "θ"),
        ('ဟ', "h"),
        ('ဠ', "l"),
        ('အ', "ʔ"),
    ])
});

static ASPIRATE: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    HashMap::from([
        ("m", "m̥"),
        ("n", "n̥"),
        ("ɲ", "ɲ̥"),
        ("ŋ", "ŋ̊"),
        ("l", "l̥"),
        ("j", "ʃ"),
        ("w", "w̥"),
    ])
});
static VELAR_PAL: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| HashMap::from([("k", "tɕ"), ("kʰ", "tɕʰ"), ("g", "dʑ")]));
static INDEPENDENT: Lazy<HashMap<char, (&'static str, &'static str, &'static str)>> =
    Lazy::new(|| {
        HashMap::from([
            ('ဣ', ("ʔ", "i", "ˀ")),
            ('ဤ', ("ʔ", "i", "˧")),
            ('ဥ', ("ʔ", "u", "ˀ")),
            ('ဦ', ("ʔ", "u", "˧")),
            ('ဧ', ("ʔ", "e", "˧")),
            ('ဩ', ("ʔ", "ɔ", "˥")),
            ('ဪ', ("ʔ", "ɔ", "˧")),
        ])
    });
static VOWELS: Lazy<HashMap<&'static str, (&'static str, &'static str)>> = Lazy::new(|| {
    HashMap::from([
        ("", ("a", "ˀ")),
        ("ာ", ("a", "˧")),
        ("ိ", ("i", "ˀ")),
        ("ီ", ("i", "˧")),
        ("ု", ("u", "ˀ")),
        ("ူ", ("u", "˧")),
        ("ေ", ("e", "˧")),
        ("ဲ", ("ɛ", "˥")),
        ("ော", ("ɔ", "˥")),
        ("ို", ("o", "˧")),
    ])
});
static CLOSED_RHYMES: Lazy<HashMap<(String, &'static str), &'static str>> = Lazy::new(|| {
    let rows = [
        ("", "F_K", "ɛʔ"),
        ("", "F_S", "ɪʔ"),
        ("", "F_T", "aʔ"),
        ("ိ", "F_T", "eɪʔ"),
        ("ု", "F_T", "oʊʔ"),
        ("ွ", "F_T", "ʊʔ"),
        ("ို", "F_K", "aɪʔ"),
        ("ော", "F_K", "aʊʔ"),
        ("ွ", "F_S", "ɪʔ"),
        ("ိ", "F_S", "ɪʔ"),
        ("ု", "F_S", "ʊʔ"),
        ("", "F_NG", "ɪɴ"),
        ("", "F_NY", "ɪɴ"),
        ("", "F_N", "aɴ"),
        ("ာ", "F_T", "aʔ"),
        ("ာ", "F_N", "aɴ"),
        ("ေ", "F_T", "ɪʔ"),
        ("ု", "F_K", "oʊʔ"),
        ("ာ", "F_NY", "ɪɴ"),
        ("ိ", "F_K", "eɪʔ"),
        ("ိ", "F_NG", "eɪɴ"),
        ("ို", "F_N", "aɪɴ"),
        ("ိ", "F_N", "eɪɴ"),
        ("ု", "F_N", "oʊɴ"),
        ("ွ", "F_N", "ʊɴ"),
        ("ို", "F_NG", "aɪɴ"),
        ("ော", "F_NG", "aʊɴ"),
    ];
    rows.into_iter()
        .map(|(vowel, class, rhyme)| ((vowel.to_owned(), class), rhyme))
        .collect()
});
static VOICE_MAP: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    HashMap::from([
        ("k", "g"),
        ("kʰ", "g"),
        ("s", "z"),
        ("sʰ", "z"),
        ("t", "d"),
        ("tʰ", "d"),
        ("p", "b"),
        ("pʰ", "b"),
        ("tɕ", "dʑ"),
        ("tɕʰ", "dʑ"),
        ("θ", "ð"),
    ])
});
static CLASSIFIERS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "ယောက်",
        "ခု",
        "ခါ",
        "နေ့",
        "ချက်",
        "ချောင်း",
        "လုံး",
        "ဖက်",
        "ကောင်",
        "ရက်",
        "မျိုး",
        "ပတ်",
        "ခေါက်",
        "စု",
        "ပါး",
        "စီး",
        "ဆူ",
        "ရွက်",
        "စောင်",
        "လက်",
        "ပင်",
        "အုပ်",
        "ထည်",
        "ခွန်း",
        "လှမ်း",
        "ဝိုင်း",
        "သျှူး",
        "ချောင်",
        "နာရီ",
        "မိနစ်",
        "လ",
        "နှစ်",
        "ကြိမ်",
        "ဦး",
        "ပုဒ်",
        "ခန်း",
        "တန်း",
    ]
    .into_iter()
    .collect()
});

#[derive(Default)]
struct Lexicon {
    entries: Vec<(Vec<char>, String)>,
}

#[derive(Default)]
struct MinedRules {
    voicing: HashSet<(String, String)>,
    schwa: HashSet<(String, String)>,
}

static LEXICON: Lazy<Lexicon> = Lazy::new(|| load_lexicon(LEXICON_EXCEPTIONS));
static MINED: Lazy<MinedRules> = Lazy::new(|| load_mined(MINED_RULES));

fn is_consonant(c: char) -> bool {
    ('\u{1000}'..='\u{1021}').contains(&c)
}

fn is_independent(c: char) -> bool {
    ('\u{1023}'..='\u{1027}').contains(&c) || matches!(c, '\u{1029}' | '\u{102a}')
}

fn is_burmese_start(c: char) -> bool {
    is_consonant(c) || is_independent(c)
}

fn chars_to_string(chars: &[char]) -> String {
    chars.iter().copied().collect()
}

/// Perform the exact Burmese orthographic normalization used by the Python G2P.
pub fn normalize(text: &str) -> String {
    let mut out = text.replace('\u{200b}', "").replace('\u{feff}', "");
    out = out.replace("့်", "့်");
    out = out.replace("သြော်", "ဪ").replace("သြ", "ဩ");
    for (from, to) in [
        ("ဣ", "အိ"),
        ("ဤ", "အီ"),
        ("ဥ", "အု"),
        ("ဦ", "အူ"),
        ("ဧ", "အေ"),
        ("ဩ", "အော"),
        ("ဪ", "အော်"),
    ] {
        out = out.replace(from, to);
    }
    out = out.replace("င်္", "င်");
    let input: Vec<char> = out.chars().collect();
    let mut stacked = String::with_capacity(out.len());
    let mut index = 0;
    while index < input.len() {
        if is_consonant(input[index]) && input.get(index + 1) == Some(&'္') {
            stacked.push(input[index]);
            stacked.push('်');
            index += 2;
        } else {
            stacked.push(input[index]);
            index += 1;
        }
    }
    stacked
        .replace("ဿ", "သ်သ")
        .replace("၎င်း", "လည်းကောင်း")
        .replace("၌", "နှိုက်")
        .replace("၍", "ရွေ့")
        .replace("၏", "အိ")
}

fn markerize(text: &str) -> String {
    text.replace("ော်", "\u{e001}").replace("ေါ်", "\u{e001}")
}

fn load_lexicon(contents: &str) -> Lexicon {
    let mut entries = Vec::new();
    for line in contents.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let (Some(key), Some(value)) = (cols.next(), cols.next()) else {
            continue;
        };
        let key = markerize(&normalize(key));
        entries.push((key.chars().collect::<Vec<char>>(), value.to_owned()));
    }
    entries.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    Lexicon { entries }
}

fn load_mined(contents: &str) -> MinedRules {
    let mut rules = MinedRules::default();
    for line in contents.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let (Some(kind), Some(context), Some(syllable)) = (cols.next(), cols.next(), cols.next())
        else {
            continue;
        };
        let pair = (context.to_owned(), syllable.to_owned());
        if kind == "voicing" {
            rules.voicing.insert(pair);
        } else {
            rules.schwa.insert(pair);
        }
    }
    rules
}

pub fn split_syllables(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_burmese_start(c) {
            let is_final = chars.get(i + 1) == Some(&'်');
            if !current.is_empty() && !is_final {
                out.push(std::mem::take(&mut current));
                current.push(c);
            } else {
                current.push(c);
            }
            i += 1;
        } else if MARKS.contains(c) || c == '\u{e001}' {
            current.push(c);
            i += 1;
        } else {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            if c.is_ascii_alphabetic() {
                let start = i;
                i += 1;
                while i < chars.len() && (chars[i].is_ascii_alphabetic() || chars[i] == '\'') {
                    i += 1;
                }
                out.push(chars_to_string(&chars[start..i]));
            } else {
                out.push(c.to_string());
                i += 1;
            }
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn final_class(c: char) -> Option<&'static str> {
    if "ကဂ".contains(c) {
        Some("F_K")
    } else if "စဇ".contains(c) {
        Some("F_S")
    } else if "တဒပဗဋဍသ".contains(c) {
        Some("F_T")
    } else if "နမဏ".contains(c) {
        Some("F_N")
    } else if c == 'င' {
        Some("F_NG")
    } else if c == 'ဉ' {
        Some("F_NY")
    } else {
        None
    }
}

fn parse_syllable(syllable: &str) -> Option<String> {
    let chars: Vec<char> = syllable.chars().collect();
    if chars.len() == 1 {
        if let Some((onset, rhyme, tone)) = INDEPENDENT.get(&chars[0]) {
            return Some(format!("{onset}-{rhyme}-{tone}"));
        }
    }
    if chars.is_empty() || !is_consonant(chars[0]) {
        return None;
    }
    let mut i = 1;
    let medials_start = i;
    while i < chars.len() && "ျြွှ".contains(chars[i]) {
        i += 1;
    }
    let medials = &chars[medials_start..i];
    let vowels_start = i;
    while i < chars.len() && "ါာိီုူေဲ".contains(chars[i]) {
        i += 1;
    }
    let vowels = &chars[vowels_start..i];

    let mut final_c = None;
    if i + 1 < chars.len() && is_consonant(chars[i]) && chars[i + 1] == '်' {
        final_c = Some(chars[i]);
        i += 2;
    }
    let anusvara = chars.get(i) == Some(&'ံ');
    if anusvara {
        i += 1;
    }
    let dot1 = chars.get(i) == Some(&'့');
    if dot1 {
        i += 1;
    }
    let visarga = chars.get(i) == Some(&'း');
    if visarga {
        i += 1;
    }
    let dot2 = chars.get(i) == Some(&'့');
    if dot2 {
        i += 1;
    }
    if i != chars.len() {
        return None;
    }

    let mut onset = ONSET.get(&chars[0])?.to_string();
    let mut medial = String::new();
    if medials.contains(&'ှ') {
        if let Some(changed) = ASPIRATE.get(onset.as_str()) {
            onset = (*changed).to_owned();
        }
    }
    if medials.contains(&'ျ') || medials.contains(&'ြ') {
        if let Some(changed) = VELAR_PAL.get(onset.as_str()) {
            onset = (*changed).to_owned();
        } else if onset == "ŋ" {
            onset = "ɲ".to_owned();
        } else if onset != "ʃ" && onset != "j" {
            medial.push('j');
        }
    }
    let mut has_w = medials.contains(&'ွ');
    let vowel_chars: Vec<char> = vowels
        .iter()
        .map(|c| if *c == 'ါ' { 'ာ' } else { *c })
        .collect();
    let order = ['ေ', 'ိ', 'ီ', 'ု', 'ူ', 'ာ', 'ဲ'];
    let mut sorted_vowels = vowel_chars.clone();
    sorted_vowels.sort_by_key(|c| order.iter().position(|v| v == c).unwrap_or(usize::MAX));
    let vkey = chars_to_string(&sorted_vowels);

    let (mut rhyme, mut tone): (String, Option<String>);
    if final_c.is_some() || anusvara {
        let fc = if anusvara {
            Some("F_N")
        } else {
            final_c.and_then(final_class)
        };
        let fin = final_c;
        if fin == Some('ယ') {
            (rhyme, tone) = if vkey == "ို" {
                ("o".to_owned(), Some("˧".to_owned()))
            } else {
                ("ɛ".to_owned(), Some("˧".to_owned()))
            };
        } else if matches!(fin, Some('လ' | 'ဟ')) {
            let (r, t) = VOWELS.get(vkey.as_str())?;
            rhyme = (*r).to_owned();
            tone = Some("˧".to_owned());
            let _ = t;
        } else if fin == Some('ည') {
            (rhyme, tone) = if vkey == "ေ" {
                ("ɛ".to_owned(), Some("˧".to_owned()))
            } else {
                ("e".to_owned(), Some("˧".to_owned()))
            };
        } else {
            let fc = fc?;
            let wkey =
                if has_w && CLOSED_RHYMES.contains_key(&("ွ".to_owned(), fc)) && vkey.is_empty() {
                    has_w = false;
                    "ွ"
                } else {
                    vkey.as_str()
                };
            rhyme = CLOSED_RHYMES.get(&(wkey.to_owned(), fc))?.to_string();
            if chars[0] == 'ဝ' && vkey.is_empty() {
                if rhyme == "aʔ" {
                    rhyme = "ʊʔ".to_owned();
                } else if rhyme == "aɴ" {
                    rhyme = "ʊɴ".to_owned();
                }
            }
            tone = if rhyme.ends_with('ʔ') {
                None
            } else {
                Some("˧".to_owned())
            };
        }
    } else {
        let (r, t) = VOWELS.get(vkey.as_str())?;
        (rhyme, tone) = ((*r).to_owned(), Some((*t).to_owned()));
    }
    if tone.is_some() {
        if visarga {
            tone = Some("˥".to_owned());
        } else if dot1 || dot2 {
            tone = Some("ˀ".to_owned());
        }
    }
    if has_w {
        medial.push('w');
    }
    let mut parts = vec![onset];
    if !medial.is_empty() {
        parts.push(medial);
    }
    parts.push(rhyme);
    if let Some(tone) = tone {
        parts.push(tone);
    }
    Some(parts.join("-"))
}

fn tit_reduces(chunk: &[String], i: usize) -> bool {
    let next = &chunk[i + 1];
    if CLASSIFIERS.contains(next.as_str()) {
        return true;
    }
    if i > 0 {
        let big = (&chunk[i - 1], &chunk[i]);
        if chunk
            .get(i + 1)
            .zip(chunk.get(i + 2))
            .is_some_and(|(a, b)| (a, b) == big)
        {
            return false;
        }
        if i >= 3
            && chunk
                .get(i - 3)
                .zip(chunk.get(i - 2))
                .is_some_and(|(a, b)| (a, b) == big)
        {
            return false;
        }
        if chunk[i - 1] == *next {
            return false;
        }
    }
    true
}

fn apply_mined(chunk: &[String], parses: &[Option<String>]) -> Vec<Option<String>> {
    let mut out = parses.to_vec();
    for i in 0..chunk.len().min(out.len()) {
        let Some(parsed) = out[i].clone() else {
            continue;
        };
        let mut parts: Vec<String> = parsed.split('-').map(str::to_owned).collect();
        if chunk[i] == "တစ်" && i + 1 < chunk.len() && tit_reduces(chunk, i) {
            out[i] = Some("t-ə".to_owned());
            continue;
        }
        if i > 0
            && MINED
                .voicing
                .contains(&(chunk[i - 1].clone(), chunk[i].clone()))
        {
            if let Some(voiced) = VOICE_MAP.get(parts[0].as_str()) {
                parts[0] = (*voiced).to_owned();
                out[i] = Some(parts.join("-"));
            }
        }
        if i + 1 < chunk.len()
            && MINED
                .schwa
                .contains(&(chunk[i + 1].clone(), chunk[i].clone()))
        {
            out[i] = Some(format!("{}-ə", parts[0]));
        }
    }
    out
}

#[derive(Clone)]
enum InputChunk {
    Raw(char),
    Phon(String),
}

fn phonemize_burmese_buffer(text: &str, out: &mut Vec<String>, errors: &mut Vec<String>) {
    let syllables = split_syllables(text);
    let mut run = Vec::<String>::new();
    let close_run = |run: &mut Vec<String>, out: &mut Vec<String>, errors: &mut Vec<String>| {
        if run.is_empty() {
            return;
        }
        let parses: Vec<Option<String>> = run
            .iter()
            .map(|syllable| {
                if syllable == "\u{e001}" {
                    return Some("ʔ-ɔ-˧".to_owned());
                }
                let parsed = if syllable.contains('\u{e001}') {
                    parse_syllable(&syllable.replace('\u{e001}', "ော")).map(|parsed| {
                        parsed
                            .strip_suffix("ɔ-˥")
                            .map(|prefix| format!("{prefix}ɔ-˧"))
                            .unwrap_or(parsed)
                    })
                } else {
                    parse_syllable(syllable)
                };
                if parsed.is_none() {
                    errors.push(syllable.clone());
                }
                parsed
            })
            .collect();
        for parsed in apply_mined(run, &parses).into_iter().flatten() {
            out.push(parsed);
        }
        run.clear();
    };
    for syllable in syllables {
        let mut chars = syllable.chars();
        let begins_phoneme =
            chars.next().is_some_and(|c| is_burmese_start(c)) || syllable.contains('\u{e001}');
        if begins_phoneme {
            run.push(syllable);
        } else {
            close_run(&mut run, out, errors);
            if matches!(syllable.as_str(), "၊" | "။" | "," | "." | "?" | "!" | " ") {
                out.push(match syllable.as_str() {
                    "၊" | "," => ",".to_owned(),
                    "။" | "." => ".".to_owned(),
                    other => other.to_owned(),
                });
            } else if !syllable.trim().is_empty() {
                out.push(syllable);
            } else {
                out.push(" ".to_owned());
            }
        }
    }
    close_run(&mut run, out, errors);
}

fn is_english_token(token: &str) -> bool {
    token.chars().any(|c| {
        c.is_ascii_alphabetic()
            || ('\u{0250}'..='\u{02af}').contains(&c)
            || matches!(c, 'ᵻ' | 'ˈ' | 'ˌ' | 'ː')
    })
}

/// Return IPA-like G2P tokens and the source syllables that could not be parsed.
pub fn g2p(text: &str) -> (String, Vec<String>) {
    let normalized = markerize(&normalize(text));
    let chars: Vec<char> = normalized.chars().collect();
    let mut chunks = Vec::<InputChunk>::new();
    let mut i = 0;
    while i < chars.len() {
        let mut hit: Option<(usize, &String)> = None;
        for (key, value) in &LEXICON.entries {
            if key.is_empty() || i + key.len() > chars.len() || chars[i..i + key.len()] != key[..] {
                continue;
            }
            let end = i + key.len();
            if chars.get(end).is_some_and(|c| MARKS.contains(*c)) {
                continue;
            }
            hit = Some((end, value));
            break;
        }
        if let Some((end, value)) = hit {
            chunks.push(InputChunk::Phon(value.clone()));
            i = end;
        } else {
            chunks.push(InputChunk::Raw(chars[i]));
            i += 1;
        }
    }

    let mut out = Vec::new();
    let mut errors = Vec::new();
    let mut buffer = String::new();
    for chunk in chunks {
        match chunk {
            InputChunk::Raw(c) => buffer.push(c),
            InputChunk::Phon(value) => {
                if !buffer.is_empty() {
                    phonemize_burmese_buffer(&buffer, &mut out, &mut errors);
                    buffer.clear();
                }
                out.extend(value.split_whitespace().map(str::to_owned));
            }
        }
    }
    if !buffer.is_empty() {
        phonemize_burmese_buffer(&buffer, &mut out, &mut errors);
    }

    let mut merged = Vec::new();
    for i in 0..out.len() {
        let token = &out[i];
        if token == " " {
            let next = out[i + 1..].iter().find(|item| item.as_str() != " ");
            let prev_punct = merged
                .last()
                .is_some_and(|p: &String| matches!(p.as_str(), "," | "." | "?" | "!"));
            let prev_english = merged.last().is_some_and(|p: &String| is_english_token(p));
            let next_english = next.is_some_and(|n| is_english_token(n));
            if !merged.is_empty()
                && !prev_punct
                && !prev_english
                && (next.is_none() || !next_english)
            {
                merged.push(",".to_owned());
            }
        } else if matches!(token.as_str(), "." | "?" | "!" | ",") {
            if merged.last().is_some_and(|p| p.as_str() == ",") {
                *merged.last_mut().unwrap() = token.clone();
            } else if merged
                .last()
                .is_some_and(|p| matches!(p.as_str(), "." | "?" | "!"))
            {
                if merged.last().is_none_or(|p| p != token) {
                    merged.push(token.clone());
                }
            } else {
                merged.push(token.clone());
            }
        } else {
            merged.push(token.clone());
        }
    }
    while merged.last().is_some_and(|p| p.as_str() == ",") {
        merged.pop();
    }
    while merged
        .first()
        .is_some_and(|p| matches!(p.as_str(), "," | "." | "?" | "!"))
    {
        merged.remove(0);
    }
    let phon = merged.join(" ");
    (phon, errors)
}

pub fn is_word_token(token: &str) -> bool {
    token
        .chars()
        .next()
        .is_some_and(|c| c == '_' || (c.is_alphanumeric() && !c.is_numeric()))
}

pub fn vowel_final_mark(c: char) -> bool {
    VOWEL_FINAL_MARKS.contains(c)
}
