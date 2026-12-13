use once_cell::sync::Lazy;
use std::collections::HashMap;

static CHAR: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    HashMap::from([
        ("k", "k"),
        ("g", "ɡ"),
        ("ŋ", "ŋ"),
        ("s", "s"),
        ("z", "z"),
        ("ɲ", "ɲ"),
        ("t", "t"),
        ("d", "d"),
        ("n", "n"),
        ("p", "p"),
        ("b", "b"),
        ("m", "m"),
        ("j", "j"),
        ("r", "r"),
        ("l", "l"),
        ("w", "w"),
        ("θ", "θ"),
        ("ð", "ð"),
        ("h", "h"),
        ("ʔ", "ʔ"),
        ("ʃ", "ʃ"),
        ("f", "f"),
        ("kʰ", "kʰ"),
        ("sʰ", "sʰ"),
        ("tʰ", "tʰ"),
        ("pʰ", "pʰ"),
        ("tɕ", "ʧ"),
        ("tɕʰ", "ʧʰ"),
        ("dʑ", "ʤ"),
        ("m̥", "ʰm"),
        ("n̥", "ʰn"),
        ("ɲ̥", "ʰɲ"),
        ("ŋ̊", "ʰŋ"),
        ("l̥", "ʰl"),
        ("w̥", "w"),
        ("a", "a"),
        ("i", "i"),
        ("u", "u"),
        ("e", "e"),
        ("ɛ", "ɛ"),
        ("ɔ", "ɔ"),
        ("o", "o"),
        ("ə", "ə"),
        ("ɴ", "ɴ"),
        ("ʔfin", "ʔ"),
        ("eɪ", "A"),
        ("oʊ", "O"),
        ("aɪ", "I"),
        ("aʊ", "W"),
        ("˧", "→"),
        ("˥", "↗"),
        ("ˀ", "↓"),
    ])
});

static RHYME_SPLIT: Lazy<HashMap<&'static str, &'static [&'static str]>> = Lazy::new(|| {
    HashMap::from([
        ("ɪɴ", &["i", "ɴ"][..]),
        ("aɴ", &["a", "ɴ"][..]),
        ("eɪɴ", &["A", "ɴ"][..]),
        ("oʊɴ", &["O", "ɴ"][..]),
        ("ʊɴ", &["u", "ɴ"][..]),
        ("aɪɴ", &["I", "ɴ"][..]),
        ("aʊɴ", &["W", "ɴ"][..]),
        ("ɪʔ", &["i", "ʔ"][..]),
        ("ʊʔ", &["u", "ʔ"][..]),
        ("aʔ", &["a", "ʔ"][..]),
        ("ɛʔ", &["ɛ", "ʔ"][..]),
        ("eɪʔ", &["A", "ʔ"][..]),
        ("oʊʔ", &["O", "ʔ"][..]),
        ("aɪʔ", &["I", "ʔ"][..]),
        ("aʊʔ", &["W", "ʔ"][..]),
        ("a", &["a"][..]),
        ("i", &["i"][..]),
        ("u", &["u"][..]),
        ("e", &["e"][..]),
        ("ɛ", &["ɛ"][..]),
        ("ɔ", &["ɔ"][..]),
        ("o", &["o"][..]),
        ("ə", &["ə"][..]),
    ])
});

static NAME_MAP: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    HashMap::from([
        ("ma", "ma→"),
        ("daw", "dɔ→"),
        ("ko", "ko→"),
        ("u", "ʔu↗"),
        ("tin", "tiɴ→"),
        ("shwe", "ʃwe→"),
        ("aung", "ʔaʊɴ→"),
        ("kyaw", "ʧɔ→"),
        ("zaw", "zɔ→"),
        ("hla", "ʰla→"),
        ("htet", "tʰɛʔ"),
        ("naing", "naɪɴ→"),
        ("thu", "θu→"),
        ("moe", "mo↗"),
        ("myat", "mjaʔ"),
        ("min", "miɴ→"),
        ("nyunt", "ɲʊɴ↓"),
        ("khin", "kʰiɴ→"),
        ("mya", "mja↗"),
        ("hnin", "ʰniɴ→"),
        ("su", "su→"),
        ("phyo", "pʰjo↗"),
        ("htun", "tʰʊɴ→"),
        ("tun", "tʊɴ→"),
        ("oo", "ʔu↗"),
        ("zin", "ziɴ→"),
        ("thet", "θɛʔ"),
        ("nay", "ne→"),
        ("lin", "liɴ→"),
        ("kaung", "kaʊɴ→"),
        ("shein", "ʃeɪɴ→"),
        ("hein", "heɪɴ→"),
        ("myo", "mjo↗"),
        ("thant", "θaɴ↓"),
        ("san", "saɴ↗"),
        ("win", "wɪɴ→"),
        ("may", "me→"),
        ("soe", "so↗"),
        ("ye", "jɛ↗"),
        ("wai", "we→"),
        ("thida", "θi→ də ɡa→"),
    ])
});

const AMBIGUOUS_NAMES: &[&str] = &["win", "may", "san", "u", "so", "soe", "ye", "tin", "ma"];

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Replace recognized capitalized romanized Burmese names, preserving all other text.
pub fn replace_names(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut words: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_uppercase()
            && chars.get(i + 1).is_some_and(|c| c.is_ascii_lowercase())
            && (i == 0 || !is_name_char(chars[i - 1]));
        let standalone_u = chars[i] == 'U'
            && (i == 0 || !is_name_char(chars[i - 1]))
            && chars.get(i + 1).is_none_or(|c| !is_name_char(*c));
        if starts {
            let start = i;
            i += 2;
            while i < chars.len() && chars[i].is_ascii_lowercase() {
                i += 1;
            }
            if i == chars.len() || !is_name_char(chars[i]) {
                let word: String = chars[start..i].iter().copied().collect();
                words.push((start, i, word));
            }
        } else if standalone_u {
            words.push((i, i + 1, "U".to_owned()));
            i += 1;
        } else {
            i += 1;
        }
    }

    let mut replace = vec![false; words.len()];
    for (index, (_, _, word)) in words.iter().enumerate() {
        let lower = word.to_ascii_lowercase();
        if !NAME_MAP.contains_key(lower.as_str()) {
            continue;
        }
        if AMBIGUOUS_NAMES.contains(&lower.as_str()) {
            let adjacent = |left_end: usize, right_start: usize| {
                chars[left_end..right_start]
                    .iter()
                    .all(|c| c.is_whitespace())
            };
            let prev_ok = index > 0
                && NAME_MAP.contains_key(words[index - 1].2.to_ascii_lowercase().as_str())
                && adjacent(words[index - 1].1, words[index].0);
            let next_ok = index + 1 < words.len()
                && NAME_MAP.contains_key(words[index + 1].2.to_ascii_lowercase().as_str())
                && adjacent(words[index].1, words[index + 1].0);
            if !prev_ok && !next_ok {
                continue;
            }
        }
        replace[index] = true;
    }

    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (index, (start, end, word)) in words.iter().enumerate() {
        if replace[index] {
            out.extend(chars[last..*start].iter().copied());
            let key = word.to_ascii_lowercase();
            out.push_str(NAME_MAP[key.as_str()]);
            last = *end;
        }
    }
    out.extend(chars[last..].iter().copied());
    out
}

/// Convert one parsed G2P syllable into the model's phonetic character sequence.
pub fn syl_to_chars(syllable: &str) -> Result<String, String> {
    let parts: Vec<&str> = syllable.split('-').collect();
    if parts.is_empty() {
        return Err("empty syllable".to_owned());
    }
    let tone = parts
        .last()
        .copied()
        .filter(|p| matches!(*p, "˧" | "˥" | "ˀ"));
    let core = if tone.is_some() {
        &parts[..parts.len() - 1]
    } else {
        &parts[..]
    };
    if core.len() < 2 {
        return Err(format!("invalid syllable {syllable:?}"));
    }
    let onset = core[0];
    let rhyme = core[core.len() - 1];
    let mut out = String::new();
    out.push_str(
        CHAR.get(onset)
            .ok_or_else(|| format!("unknown onset {onset:?}"))?,
    );
    for medial in &core[1..core.len() - 1] {
        out.push_str(
            CHAR.get(medial)
                .ok_or_else(|| format!("unknown medial {medial:?}"))?,
        );
    }
    let rhyme_parts = RHYME_SPLIT
        .get(rhyme)
        .ok_or_else(|| format!("unknown rhyme {rhyme:?}"))?;
    for part in *rhyme_parts {
        if let Some(mapped) = CHAR.get(part) {
            out.push_str(mapped);
        } else {
            out.push_str(part);
        }
    }
    if let Some(tone) = tone {
        out.push_str(
            CHAR.get(tone)
                .ok_or_else(|| format!("unknown tone {tone:?}"))?,
        );
    }
    Ok(out)
}

pub fn is_rhyme(token: &str) -> bool {
    RHYME_SPLIT.contains_key(token)
}
