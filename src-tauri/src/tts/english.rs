use once_cell::sync::Lazy;
use regex::Regex;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

static LATIN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[A-Za-z]").expect("valid regex"));
static LATIN_RUN_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[A-Za-z][A-Za-z'\-. ]*[A-Za-z]|[A-Za-z]").expect("valid regex"));
static SPACE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r" {2,}").expect("valid regex"));
const MAX_ESPEAK_INPUT_BYTES: usize = 240;

const MISAKI_ENGLISH_TIE_MAP: &[(&str, &str)] = &[
    ("a^ɪ", "I"),
    ("a^ʊ", "W"),
    ("d^z", "ʣ"),
    ("d^ʒ", "ʤ"),
    ("e^ɪ", "A"),
    ("o^ʊ", "O"),
    ("ə^ʊ", "Q"),
    ("s^s", "S"),
    ("t^s", "ʦ"),
    ("t^ʃ", "ʧ"),
    ("ɔ^ɪ", "Y"),
];

fn espeak_paths(resources_dir: &Path) -> (PathBuf, PathBuf) {
    let root = resources_dir.join("espeak-ng");
    (root.join("espeak-ng.exe"), root.join("espeak-ng-data"))
}

/// Match Misaki EspeakG2P's en-us tie and phoneme-symbol normalization.
fn normalize_misaki_english_ipa(ipa: &str) -> String {
    let mut normalized = ipa.replace('\u{200d}', "^").replace('\u{0361}', "^");
    for (source, target) in MISAKI_ENGLISH_TIE_MAP {
        normalized = normalized.replace(source, target);
    }
    normalized.replace('^', "").replace('-', "")
}

fn espeak_stdin_bytes(text: &str) -> Vec<u8> {
    let mut input = text.as_bytes().to_vec();
    if !input.ends_with(b"\n") {
        input.push(b'\n');
    }
    input
}

fn phonemize_run(run: &str, executable: &Path, data_dir: &Path) -> Option<String> {
    let mut command = Command::new(executable);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command
        .args(["--ipa=3", "-q", "-v", "en-us", "--stdin"])
        .env("ESPEAK_DATA_PATH", data_dir)
        .current_dir(executable.parent()?)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().ok()?;
    child
        .stdin
        .as_mut()?
        .write_all(&espeak_stdin_bytes(run))
        .ok()?;
    drop(child.stdin.take());
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    let result = String::from_utf8(output.stdout).ok()?;
    let mut result = normalize_misaki_english_ipa(result.trim());
    result = result.replace('\u{0329}', "");
    let result = result.trim();
    (!result.is_empty()).then(|| result.to_owned())
}

fn split_espeak_input(run: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < run.len() {
        let limit = (start + MAX_ESPEAK_INPUT_BYTES).min(run.len());
        let mut end = limit;
        if limit < run.len() {
            if let Some(relative_space) = run[start..limit].rfind(' ') {
                if relative_space > 0 {
                    end = start + relative_space + 1;
                }
            }
        }
        chunks.push(&run[start..end]);
        start = end;
    }
    chunks
}

fn phonemize_bounded(run: &str, executable: &Path, data_dir: &Path) -> String {
    let mut output = String::with_capacity(run.len());
    for chunk in split_espeak_input(run) {
        let phrase = chunk.trim();
        if phrase.is_empty() {
            continue;
        }
        if !output.is_empty() {
            output.push(' ');
        }
        output.push_str(
            phonemize_run(phrase, executable, data_dir)
                .as_deref()
                .unwrap_or(phrase),
        );
    }
    output
}

/// Convert English runs to eSpeak-NG IPA. On missing/broken eSpeak, keep the original run.
pub fn to_tokens(text: &str, resources_dir: &Path) -> String {
    if !LATIN_RE.is_match(text) {
        return text.to_owned();
    }
    let (executable, data_dir) = espeak_paths(resources_dir);
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for found in LATIN_RUN_RE.find_iter(text) {
        out.push_str(&text[last..found.start()]);
        out.push_str(&phonemize_bounded(found.as_str(), &executable, &data_dir));
        last = found.end();
    }
    out.push_str(&text[last..]);
    let collapsed = SPACE_RE.replace_all(&out, " ");
    collapsed.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::{espeak_stdin_bytes, normalize_misaki_english_ipa, MISAKI_ENGLISH_TIE_MAP};

    #[test]
    fn adds_one_trailing_newline_for_espeak_stdin() {
        assert_eq!(espeak_stdin_bytes("NASA"), b"NASA\n");
        assert_eq!(espeak_stdin_bytes("NASA\n"), b"NASA\n");
    }

    #[test]
    fn maps_espeak_ties_to_misaki_model_symbols() {
        let raw = "ʃˈa\u{200d}ʊɚ t\u{200d}ʃ d\u{200d}ʒ e\u{200d}ɪ o\u{200d}ʊ a\u{200d}ɪ s\u{200d}s t\u{200d}s ɔ\u{200d}ɪ";
        assert_eq!(normalize_misaki_english_ipa(raw), "ʃˈWɚ ʧ ʤ A O I S ʦ Y");
    }

    #[test]
    fn accepts_phonemizer_caret_ties_too() {
        assert_eq!(normalize_misaki_english_ipa("a^ʊ t^ʃ"), "W ʧ");
    }

    #[test]
    fn mapped_symbols_exist_in_every_voice_vocabulary() {
        for voice in ["shoon", "thazin", "ko-banyar", "htet-myat"] {
            let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("resources/onnx")
                .join(voice)
                .join("voice.json");
            let metadata: serde_json::Value =
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let vocab = metadata["vocab"].as_object().unwrap();
            for (_, target) in MISAKI_ENGLISH_TIE_MAP {
                assert!(
                    target
                        .chars()
                        .all(|symbol| vocab.contains_key(&symbol.to_string())),
                    "mapping target {target:?} missing from {voice} vocabulary"
                );
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn bundled_espeak_flushes_the_final_word() {
        let resources = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
        let (executable, data_dir) = super::espeak_paths(&resources);
        let ipa = super::phonemize_run("NASA", &executable, &data_dir)
            .expect("bundled eSpeak should phonemize NASA");
        assert!(ipa.ends_with("ɐ"), "unexpected final phonemes: {ipa:?}");
    }

    #[cfg(windows)]
    #[test]
    fn bundled_english_g2p_matches_reference_sentence() {
        let resources = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
        let text = "The thin thief thought the shower was fresh.";
        assert_eq!(
            super::to_tokens(text, &resources),
            "ðə θˈɪn θˈiːf θˈɔːt ðə ʃˈWɚ wʌz fɹˈɛʃ."
        );
    }
}
