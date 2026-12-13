use crate::tts::{char_map, english, g2p_my, numbers};
use std::collections::HashMap;
use std::fmt;
use std::path::Path;

/// Python reference rejects pieces with more than 508 phoneme IDs.
pub const MAX_PHONEME_TOKENS: usize = 508;
const PYTHON_PIECE_CHARS: usize = 200;

#[derive(Debug)]
pub enum PipelineError {
    EmptyText,
    NoPhonemes(String),
    TooManyTokens { actual: usize, limit: usize },
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyText => write!(f, "text must contain speech"),
            Self::NoPhonemes(piece) => write!(f, "passage produced no phonemes: {piece}"),
            Self::TooManyTokens { actual, limit } => {
                write!(
                    f,
                    "text piece produced {actual} phoneme IDs; maximum is {limit}"
                )
            }
        }
    }
}

impl std::error::Error for PipelineError {}

fn split_keep_delimiter(text: &str, delimiters: &[char]) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut start = 0;
    for (byte, ch) in text.char_indices() {
        if delimiters.contains(&ch) {
            let end = byte + ch.len_utf8();
            let piece = text[start..end].trim();
            if !piece.is_empty() {
                pieces.push(piece.to_owned());
            }
            start = end;
        }
    }
    let tail = text[start..].trim();
    if !tail.is_empty() {
        pieces.push(tail.to_owned());
    }
    pieces
}

/// Match the Python front end: sentence and Burmese clause boundaries first, then
/// bounded 200-character pieces with iterative whitespace-aware cuts.
fn python_text_pieces(text: &str) -> Result<Vec<String>, PipelineError> {
    if text.trim().is_empty() {
        return Err(PipelineError::EmptyText);
    }

    let mut pieces = Vec::new();
    for sentence in split_keep_delimiter(text, &['။', '!', '?', '…', '\n']) {
        for clause in split_keep_delimiter(&sentence, &['၊']) {
            let mut rest = clause.as_str();
            loop {
                let Some(character_200) = rest.char_indices().nth(PYTHON_PIECE_CHARS) else {
                    break;
                };
                let mut boundary = None;
                for (char_index, (byte, ch)) in rest.char_indices().enumerate() {
                    if char_index >= PYTHON_PIECE_CHARS {
                        break;
                    }
                    if ch.is_whitespace() {
                        boundary = Some(byte);
                    }
                }
                let cut = boundary.unwrap_or(character_200.0);
                let head = rest[..cut].trim();
                if !head.is_empty() {
                    pieces.push(head.to_owned());
                }
                rest = rest[cut..].trim_start();
            }
            let tail = rest.trim();
            if !tail.is_empty() {
                pieces.push(tail.to_owned());
            }
        }
    }

    // Python repacks nearby fragments with a single space without exceeding 200 chars.
    let mut packed: Vec<String> = Vec::new();
    for piece in pieces {
        if let Some(last) = packed.last_mut() {
            if last.chars().count() + 1 + piece.chars().count() <= PYTHON_PIECE_CHARS {
                last.push(' ');
                last.push_str(&piece);
                continue;
            }
        }
        packed.push(piece);
    }
    Ok(packed)
}

fn looks_like_english(token: &str) -> bool {
    token.chars().any(|c| {
        c.is_ascii_alphabetic()
            || ('\u{0250}'..='\u{02af}').contains(&c)
            || matches!(c, 'ᵻ' | 'ˈ' | 'ˌ' | 'ː' | 'ð' | 'θ' | 'ŋ' | 'ʒ')
    })
}

fn phonetic_characters(text: &str, resources_dir: &Path) -> String {
    let named = char_map::replace_names(text);
    let english_tokens = english::to_tokens(&named, resources_dir);
    let (phonemes, _parse_errors) = g2p_my::g2p(&english_tokens);
    let mut out = Vec::new();
    for token in phonemes.split_whitespace() {
        if matches!(token, "," | "." | "?" | "!") {
            out.push(token.to_owned());
        } else if token.contains('-') {
            if let Ok(mapped) = char_map::syl_to_chars(token) {
                out.push(mapped);
            }
        } else if char_map::is_rhyme(token) || looks_like_english(token) {
            out.push(token.to_owned());
        } else if token
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() && !c.is_numeric())
        {
            if let Ok(mapped) = char_map::syl_to_chars(token) {
                out.push(mapped);
            }
        }
    }
    out.join(" ")
}

fn ids_for_piece(
    text: &str,
    vocab: &HashMap<String, i64>,
    resources_dir: &Path,
) -> Result<Vec<i64>, PipelineError> {
    let normalized = numbers::verbalize(text);
    let characters = phonetic_characters(&normalized, resources_dir);
    let ids: Vec<i64> = characters
        .chars()
        .filter_map(|ch| vocab.get(&ch.to_string()).copied())
        .collect();
    if ids.is_empty() {
        Err(PipelineError::NoPhonemes(text.chars().take(120).collect()))
    } else if ids.len() > MAX_PHONEME_TOKENS {
        Err(PipelineError::TooManyTokens {
            actual: ids.len(),
            limit: MAX_PHONEME_TOKENS,
        })
    } else {
        Ok(ids)
    }
}

/// Produce the Python front end's per-piece phoneme IDs. The engine joins decoded
/// pieces into one continuous output file; these are not user-visible files/chunks.
pub fn text_to_token_ids(
    text: &str,
    vocab: &HashMap<String, i64>,
    resources_dir: &Path,
    _normalize_numbers: bool,
) -> Result<Vec<Vec<i64>>, PipelineError> {
    python_text_pieces(text)?
        .iter()
        .map(|piece| ids_for_piece(piece, vocab, resources_dir))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::text_to_token_ids;
    use serde_json::Value;
    use std::collections::HashMap;
    use std::path::PathBuf;

    #[test]
    fn burmese_and_english_sentence_produces_token_ids() {
        let resources = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
        let voice: Value = serde_json::from_str(
            &std::fs::read_to_string(resources.join("onnx/shoon/voice.json")).unwrap(),
        )
        .unwrap();
        let vocab: HashMap<String, i64> = serde_json::from_value(voice["vocab"].clone()).unwrap();

        let pieces = text_to_token_ids("မင်္ဂလာပါ။ Hello world.", &vocab, &resources, true).unwrap();
        assert!(pieces.iter().any(|ids| !ids.is_empty()));
        assert!(pieces.iter().all(|ids| ids.len() <= 508));
    }

    #[cfg(windows)]
    #[test]
    fn english_tied_phones_reach_the_model_as_single_symbols() {
        let resources = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
        let voice: Value = serde_json::from_str(
            &std::fs::read_to_string(resources.join("onnx/shoon/voice.json")).unwrap(),
        )
        .unwrap();
        let vocab: HashMap<String, i64> = serde_json::from_value(voice["vocab"].clone()).unwrap();
        let pieces = text_to_token_ids(
            "The shower was fresh. She sells six shiny shells beside the church.",
            &vocab,
            &resources,
            true,
        )
        .unwrap();
        let ids: Vec<i64> = pieces.into_iter().flatten().collect();
        assert!(ids.contains(vocab.get("W").unwrap()));
        assert!(ids.contains(vocab.get("I").unwrap()));
        assert!(ids.contains(vocab.get("ʧ").unwrap()));
    }
}
