# Voice Box MM TTS Porting Specification

This specification records the behavior of the Python reference pipeline for the desktop port. Reference source is `../nara-tts-test/nara-mini-v1/`; treat it as read-only. Bundled desktop resources are in `src-tauri/resources/`.

## Workspace and target

- Never modify `nara-tts-test/`. Make source changes only within `voice-box-mm/`.
- Resolve runtime resources from `resources/` beside `current_exe()` for portable ZIP builds, then fall back to Tauri's resolved resource directory (models under `onnx/<voice>/`, rules under `rules/`, eSpeak data under `espeak-ng/`). Do not assume the current working directory or source checkout exists after installation.
- Windows 11 x64 is the desktop target. Use the Windows MSVC Rust toolchain and Tauri v2 packaging. Preserve Unicode text and filesystem paths; use argument arrays for launching eSpeak rather than shell string concatenation. Package every required model, JSON, rule, eSpeak executable/library/data file, LICENSE, and NOTICE.
- The Python reference runs ONNX Runtime CPU with `intra_op_num_threads=threads` (default 4) and `inter_op_num_threads=1`; reject threads below one. No GPU provider is selected.

## Text segmentation and front-end order

For nonblank input, the synthesis pipeline is:

1. By default verbalize numeric expressions (`--no-normalize-numbers` disables this).
2. Split text on sentence punctuation `။!?…` and newline, then split clauses at Burmese comma `၊`. A unit longer than 200 Python characters is cut at the last space before index 200; if none exists, cut exactly at 200. Trim fragments and repack with single spaces so each resulting piece is at most 200 characters.
3. For each piece: replace recognized capitalized Burmese romanized name tokens; phonemize Latin runs with eSpeak-NG `en-us`; run Burmese normalization, lexicon lookup, syllable splitting/parsing and mined rules; convert Myanmar IPA-like syllable strings to model characters.
4. Map every resulting character present in `voice.json`'s `vocab` to its integer ID; silently omit characters absent from that vocabulary. Fail if no tokens remain. Fail if there are more than 508 phoneme IDs.
5. Choose the style row whose center is nearest the token count; run encoder and decoder; validate and concatenate audio.

## Number verbalization (`my_numbers.py`)

- Digits accepted are ASCII `0-9` and Myanmar `၀-၉`; Myanmar digits are converted to ASCII for arithmetic. A run containing Myanmar digits and `ဝ` converts `ဝ` to zero before matching.
- Match grouped or ungrouped integers, optional decimal fraction, optional `k/K` multiplier (only if not followed by ASCII letter), optional whitespace plus `%`, and optional whitespace plus `Ks`, `KS`, `ks`, `MMK`, `mmk`, `Kyat`, `Kyats`, or lowercase equivalents recognized by the regex.
- Group separators are commas and are removed. Leading-zero integers with more than one digit and integers longer than 10 digits are spoken digit by digit. Otherwise parse as integer, multiply by 1,000 for `k`, and verbalize in Burmese.
- Digit words, in order 0–9: `သုည`, `တစ်`, `နှစ်`, `သုံး`, `လေး`, `ငါး`, `ခြောက်`, `ခုနစ်`, `ရှစ်`, `ကိုး`.
- Place names: tens `ဆယ်`, hundreds `ရာ`, thousands `ထောင်`, ten-thousands `သောင်း`; when a non-final nonzero place is followed by another nonzero digit, use creaky forms `ဆယ့်`, `ရာ့`, `ထောင့်` where defined. Omit leading `တစ်` for tens when it begins that number segment. Numbers at/above 100,000 recurse into `သိန်း` groups.
- Decimal separator is spoken `ဒသမ`, followed by fractional digits individually. `%` becomes `ရာခိုင်နှုန်း`; currency becomes `ကျပ်`. Replacement adds surrounding spaces; repeated spaces/tabs collapse and spaces before `!?.,။၊` are removed.

## Burmese normalization and G2P

### Normalization order

1. Remove zero-width space U+200B and BOM U+FEFF.
2. Change `့်` to `့်`; `သြော်`→`ဪ`, `သြ`→`ဩ`.
3. Expand independent vowels: `ဣ`→`အိ`, `ဤ`→`အီ`, `ဥ`→`အု`, `ဦ`→`အူ`, `ဧ`→`အေ`, `ဩ`→`အော`, `ဪ`→`အော်`.
4. `င်္`→`င်`; replace consonant + virama stack with consonant + asat (`်`). `ဿ`→`သ်သ`; `၎င်း`→`လည်းကောင်း`; `၌`→`နှိုက်`; `၍`→`ရွေ့`; `၏`→`အိ`.
5. Before lexicon and syllabification, replace `ော်` and `ေါ်` by private-use marker U+E001. Lexicon keys undergo the same normalization and marker conversion.

### Lexicon and mined-rule files

UTF-8, tab-delimited text. Empty lines and lines beginning `#` are ignored; extra columns are ignored.

- `lexicon_exceptions.tsv`: column 1 is Burmese match key; column 2 is a space-separated pronunciation in the parser's IPA syllable format. Longest key wins. Reject a match if the following character is a Burmese medial/vowel/final mark (`ါာိီုူေဲံ့း်ျြွှ`). Lexicon pronunciation is appended directly as PHON output and bypasses normal syllable parsing.
- `mined_rules.tsv`: column 1 is `voicing` or `schwa`; column 2 is preceding context syllable; column 3 is target syllable. The tuple `(context,target)` is stored in the corresponding rule set. `voicing` voices the target onset if it is in the known voicing map. `schwa` replaces the target parse's rhyme/tone with `ə` when the following syllable matches. The special word `တစ်` before another syllable may reduce to `t-ə` unless classifier/repetition guards block it.
- Desktop versions of these files are already in `src-tauri/resources/rules/`; preserve the tab format and UTF-8.

### Syllable parsing and cleanup

- Syllable splitting treats Burmese consonants `က-အ` and independent vowel range as syllable starts; vowel/final/medial marks attach to current syllable. Consonant + asat is retained as a final rather than beginning a new syllable. ASCII letter/apostrophe runs pass through. Other punctuation/characters pass as raw tokens.
- Onset mapping: `က k, ခ kʰ, ဂ g, ဃ g, င ŋ, စ s, ဆ sʰ, ဇ z, ဈ z, ည/ဉ ɲ, ဋ t, ဌ tʰ, ဍ/ဎ d, ဏ/န n, တ t, ထ tʰ, ဒ d, ဓ d, ပ p, ဖ pʰ, ဗ/ဘ b, မ m, ယ/ရ j, လ/ဠ l, ဝ w, သ θ, ဟ h, အ ʔ`.
- Medial `ှ` devoices selected sonorants (`m̥,n̥,ɲ̥,ŋ̊,l̥,w̥`) or turns `j` into `ʃ`. Medial `ျ/ြ` palatalizes velars (`k→tɕ, kʰ→tɕʰ, g→dʑ`), changes `ŋ→ɲ`, or adds `j` to other eligible onsets; `ွ` adds `w`.
- Vowels: inherent `a` with creaky tone `ˀ`; `ာ→a˧`, `ိ→iˀ`, `ီ→i˧`, `ု→uˀ`, `ူ→u˧`, `ေ→e˧`, `ဲ→ɛ˥`, `ော→ɔ˥`, `ို→o˧`. `ါ` normalizes to `ာ`. Closed syllables use explicit `(vowel, final-class)` mappings to checked/creaky or nasal rhymes; unsupported combinations raise a syllable parse error and are omitted from phon output. Finals are grouped as K=`ကဂ`, S=`စဇ`, T=`တဒပဗဋဍသ`, N=`နမဏ`, NG=`င`, NY=`ဉ`. Special finals `ယ`, `လ/ဟ`, `ည`, anusvara, and base `ဝ` have dedicated rules. Visarga sets high tone `˥`; dot marks set creaky `ˀ` where a tone exists. Independent vowels have fixed onset/rhyme/tone tuples.
- This parser's full accepted closed-rhyme mapping and syllable-to-character mapping are represented by the model front end described below; unsupported syllables are collected as errors but do not halt speech generation.
- Spaces between Burmese tokens become commas unless adjacent to English, or adjacent to punctuation. Punctuation is normalized; repeated punctuation is handled as in the Python front end, and leading/trailing commas are dropped.

### Names and English

- Name replacement scans case-sensitive `\b[A-Z][a-z]+\b` plus standalone `U`; known romanizations are replaced with Burmese phoneme spellings before English conversion. The mappings are the fixed `NAME_MAP` in the Python source; ambiguous `win, may, san, u, so, soe, ye, tin, ma` only convert when immediately adjacent (with no intervening characters) to another known name token. Other words remain English.
- Every ASCII Latin run matching `[A-Za-z][A-Za-z'\-. ]*[A-Za-z]` (or a single letter) is passed to eSpeak G2P configured `en-us`. Remove combining syllabic mark U+0329 from output, trim it, concatenate, collapse repeated spaces and trim. Non-Latin spans pass unchanged. eSpeak-NG executable, DLL and `espeak-ng-data` must be found via packaged resource paths.

## Character-to-ID mapping

The Burmese front end first maps parsed syllable parts into the model's phonetic alphabet. Consonant/IPA mappings include: `k→k, g→ɡ, ŋ→ŋ, s→s, z→z, ɲ→ɲ, t→t, d→d, n→n, p→p, b→b, m→m, j→j, r→r, l→l, w→w, θ→θ, ð→ð, h→h, ʔ→ʔ, ʃ→ʃ, f→f`; aspirates stay `kʰ,sʰ,tʰ,pʰ`; `tɕ→ʧ, tɕʰ→ʧʰ, dʑ→ʤ`; devoiced sonorants map to `ʰm,ʰn,ʰɲ,ʰŋ,ʰl,w`. Vowels are `a,i,u,e,ɛ,ɔ,o,ə`; nasal `ɴ`; diphthongs `eɪ→A, oʊ→O, aɪ→I, aʊ→W`; tones `˧→→, ˥→↗, ˀ→↓`. Rhyme splitting decomposes `ɪɴ,aɴ,eɪɴ,oʊɴ,ʊɴ,aɪɴ,aʊɴ,ɪʔ,ʊʔ,aʔ,ɛʔ,eɪʔ,oʊʔ,aɪʔ,aʊʔ` into the prescribed vowel-plus-final symbols (`eɪ/oʊ/aɪ/aʊ` use `A/O/I/W`).

The model vocabulary is exactly `voice.json.vocab` (178 symbols, IDs 0–177). The ordered symbol list below defines every ID: item position is the ID, beginning at 0. Preserve invisible private-use symbols exactly; they are valid vocabulary entries.

### Complete ordered model vocabulary
```text
0: "$"
1: ";"
2: ":"
3: ","
4: "."
5: "!"
6: "?"
7: ""
8: ""
9: "—"
10: "…"
11: "\""
12: "("
13: ")"
14: "“"
15: "”"
16: " "
17: "̃"
18: "ʣ"
19: "ʥ"
20: "ʦ"
21: "ʨ"
22: "ᵝ"
23: "ꭧ"
24: "A"
25: "I"
26: ""
27: ""
28: ""
29: ""
30: ""
31: "O"
32: ""
33: "Q"
34: ""
35: "S"
36: "T"
37: ""
38: ""
39: "W"
40: ""
41: "Y"
42: "ᵊ"
43: "a"
44: "b"
45: "c"
46: "d"
47: "e"
48: "f"
49: ""
50: "h"
51: "i"
52: "j"
53: "k"
54: "l"
55: "m"
56: "n"
57: "o"
58: "p"
59: "q"
60: "r"
61: "s"
62: "t"
63: "u"
64: "v"
65: "w"
66: "x"
67: "y"
68: "z"
69: "ɑ"
70: "ɐ"
71: "ɒ"
72: "æ"
73: ""
74: ""
75: "β"
76: "ɔ"
77: "ɕ"
78: "ç"
79: ""
80: "ɖ"
81: "ð"
82: "ʤ"
83: "ə"
84: ""
85: "ɚ"
86: "ɛ"
87: "ɜ"
88: ""
89: ""
90: "ɟ"
91: ""
92: "ɡ"
93: ""
94: ""
95: ""
96: ""
97: ""
98: ""
99: "ɥ"
100: ""
101: "ɨ"
102: "ɪ"
103: "ʝ"
104: ""
105: ""
106: ""
107: ""
108: ""
109: ""
110: "ɯ"
111: "ɰ"
112: "ŋ"
113: "ɳ"
114: "ɲ"
115: "ɴ"
116: "ø"
117: ""
118: "ɸ"
119: "θ"
120: "œ"
121: ""
122: ""
123: "ɹ"
124: ""
125: "ɾ"
126: "ɻ"
127: ""
128: "ʁ"
129: "ɽ"
130: "ʂ"
131: "ʃ"
132: "ʈ"
133: "ʧ"
134: ""
135: "ʊ"
136: "ʋ"
137: ""
138: "ʌ"
139: "ɣ"
140: "ɤ"
141: ""
142: "χ"
143: "ʎ"
144: ""
145: ""
146: ""
147: "ʒ"
148: "ʔ"
149: ""
150: ""
151: ""
152: ""
153: ""
154: ""
155: ""
156: "ˈ"
157: "ˌ"
158: "ː"
159: ""
160: ""
161: ""
162: "ʰ"
163: ""
164: "ʲ"
165: ""
166: ""
167: ""
168: ""
169: "↓"
170: ""
171: "→"
172: "↗"
173: "↘"
174: ""
175: ""
176: ""
177: "ᵻ"
```


### Exact front-end lookup tables
These are the lookup tables used by the Burmese G2P, name handling, and IPA-to-model-character conversion. JSON object keys are literal source symbols.

#### `ONSET`
```json
{
  "က": "k",
  "ခ": "kʰ",
  "ဂ": "g",
  "ဃ": "g",
  "င": "ŋ",
  "စ": "s",
  "ဆ": "sʰ",
  "ဇ": "z",
  "ဈ": "z",
  "ဉ": "ɲ",
  "ည": "ɲ",
  "ဋ": "t",
  "ဌ": "tʰ",
  "ဍ": "d",
  "ဎ": "d",
  "ဏ": "n",
  "တ": "t",
  "ထ": "tʰ",
  "ဒ": "d",
  "ဓ": "d",
  "န": "n",
  "ပ": "p",
  "ဖ": "pʰ",
  "ဗ": "b",
  "ဘ": "b",
  "မ": "m",
  "ယ": "j",
  "ရ": "j",
  "လ": "l",
  "ဝ": "w",
  "သ": "θ",
  "ဟ": "h",
  "ဠ": "l",
  "အ": "ʔ"
}
```

#### `VELAR_PAL`
```json
{
  "g": "dʑ",
  "k": "tɕ",
  "kʰ": "tɕʰ"
}
```

#### `ASPIRATE`
```json
{
  "j": "ʃ",
  "l": "l̥",
  "m": "m̥",
  "n": "n̥",
  "w": "w̥",
  "ŋ": "ŋ̊",
  "ɲ": "ɲ̥"
}
```

#### `INDEP_SYL`
```json
{
  "ဣ": [
    "ʔ",
    "i",
    "ˀ"
  ],
  "ဤ": [
    "ʔ",
    "i",
    "˧"
  ],
  "ဥ": [
    "ʔ",
    "u",
    "ˀ"
  ],
  "ဦ": [
    "ʔ",
    "u",
    "˧"
  ],
  "ဧ": [
    "ʔ",
    "e",
    "˧"
  ],
  "ဩ": [
    "ʔ",
    "ɔ",
    "˥"
  ],
  "ဪ": [
    "ʔ",
    "ɔ",
    "˧"
  ]
}
```

#### `VOWELS`
```json
{
  "": [
    "a",
    "ˀ"
  ],
  "ာ": [
    "a",
    "˧"
  ],
  "ိ": [
    "i",
    "ˀ"
  ],
  "ို": [
    "o",
    "˧"
  ],
  "ီ": [
    "i",
    "˧"
  ],
  "ု": [
    "u",
    "ˀ"
  ],
  "ူ": [
    "u",
    "˧"
  ],
  "ေ": [
    "e",
    "˧"
  ],
  "ော": [
    "ɔ",
    "˥"
  ],
  "ဲ": [
    "ɛ",
    "˥"
  ]
}
```

#### `CLOSED_RHYMES`
```json
{
  " | F_K": "ɛʔ",
  " | F_N": "aɴ",
  " | F_NG": "ɪɴ",
  " | F_NY": "ɪɴ",
  " | F_S": "ɪʔ",
  " | F_T": "aʔ",
  "ာ | F_N": "aɴ",
  "ာ | F_NY": "ɪɴ",
  "ာ | F_T": "aʔ",
  "ိ | F_K": "eɪʔ",
  "ိ | F_N": "eɪɴ",
  "ိ | F_NG": "eɪɴ",
  "ိ | F_S": "ɪʔ",
  "ိ | F_T": "eɪʔ",
  "ို | F_K": "aɪʔ",
  "ို | F_N": "aɪɴ",
  "ို | F_NG": "aɪɴ",
  "ု | F_K": "oʊʔ",
  "ု | F_N": "oʊɴ",
  "ု | F_S": "ʊʔ",
  "ု | F_T": "oʊʔ",
  "ေ | F_T": "ɪʔ",
  "ော | F_K": "aʊʔ",
  "ော | F_NG": "aʊɴ",
  "ွ | F_N": "ʊɴ",
  "ွ | F_S": "ɪʔ",
  "ွ | F_T": "ʊʔ"
}
```

#### `VOICING_MAP`
```json
{
  "k": "g",
  "kʰ": "g",
  "p": "b",
  "pʰ": "b",
  "s": "z",
  "sʰ": "z",
  "t": "d",
  "tɕ": "dʑ",
  "tɕʰ": "dʑ",
  "tʰ": "d",
  "θ": "ð"
}
```

#### `MODEL_CHAR_MAP`
```json
{
  "a": "a",
  "aɪ": "I",
  "aʊ": "W",
  "b": "b",
  "d": "d",
  "dʑ": "ʤ",
  "e": "e",
  "eɪ": "A",
  "f": "f",
  "g": "ɡ",
  "h": "h",
  "i": "i",
  "j": "j",
  "k": "k",
  "kʰ": "kʰ",
  "l": "l",
  "l̥": "ʰl",
  "m": "m",
  "m̥": "ʰm",
  "n": "n",
  "n̥": "ʰn",
  "o": "o",
  "oʊ": "O",
  "p": "p",
  "pʰ": "pʰ",
  "r": "r",
  "s": "s",
  "sʰ": "sʰ",
  "t": "t",
  "tɕ": "ʧ",
  "tɕʰ": "ʧʰ",
  "tʰ": "tʰ",
  "u": "u",
  "w": "w",
  "w̥": "w",
  "z": "z",
  "ð": "ð",
  "ŋ": "ŋ",
  "ŋ̊": "ʰŋ",
  "ɔ": "ɔ",
  "ə": "ə",
  "ɛ": "ɛ",
  "ɲ": "ɲ",
  "ɲ̥": "ʰɲ",
  "ɴ": "ɴ",
  "ʃ": "ʃ",
  "ʔ": "ʔ",
  "ʔfin": "ʔ",
  "ˀ": "↓",
  "˥": "↗",
  "˧": "→",
  "θ": "θ"
}
```

#### `RHYME_SPLIT`
```json
{
  "a": [
    "a"
  ],
  "aɪɴ": [
    "I",
    "ɴ"
  ],
  "aɪʔ": [
    "I",
    "ʔ"
  ],
  "aɴ": [
    "a",
    "ɴ"
  ],
  "aʊɴ": [
    "W",
    "ɴ"
  ],
  "aʊʔ": [
    "W",
    "ʔ"
  ],
  "aʔ": [
    "a",
    "ʔ"
  ],
  "e": [
    "e"
  ],
  "eɪɴ": [
    "A",
    "ɴ"
  ],
  "eɪʔ": [
    "A",
    "ʔ"
  ],
  "i": [
    "i"
  ],
  "o": [
    "o"
  ],
  "oʊɴ": [
    "O",
    "ɴ"
  ],
  "oʊʔ": [
    "O",
    "ʔ"
  ],
  "u": [
    "u"
  ],
  "ɔ": [
    "ɔ"
  ],
  "ə": [
    "ə"
  ],
  "ɛ": [
    "ɛ"
  ],
  "ɛʔ": [
    "ɛ",
    "ʔ"
  ],
  "ɪɴ": [
    "i",
    "ɴ"
  ],
  "ɪʔ": [
    "i",
    "ʔ"
  ],
  "ʊɴ": [
    "u",
    "ɴ"
  ],
  "ʊʔ": [
    "u",
    "ʔ"
  ]
}
```

#### `NAME_MAP`
```json
{
  "aung": "ʔaʊɴ→",
  "daw": "dɔ→",
  "hein": "heɪɴ→",
  "hla": "ʰla→",
  "hnin": "ʰniɴ→",
  "htet": "tʰɛʔ",
  "htun": "tʰʊɴ→",
  "kaung": "kaʊɴ→",
  "khin": "kʰiɴ→",
  "ko": "ko→",
  "kyaw": "ʧɔ→",
  "lin": "liɴ→",
  "ma": "ma→",
  "may": "me→",
  "min": "miɴ→",
  "moe": "mo↗",
  "mya": "mja↗",
  "myat": "mjaʔ",
  "myo": "mjo↗",
  "naing": "naɪɴ→",
  "nay": "ne→",
  "nyunt": "ɲʊɴ↓",
  "oo": "ʔu↗",
  "phyo": "pʰjo↗",
  "san": "saɴ↗",
  "shein": "ʃeɪɴ→",
  "shwe": "ʃwe→",
  "soe": "so↗",
  "su": "su→",
  "thant": "θaɴ↓",
  "thet": "θɛʔ",
  "thida": "θi→ də ɡa→",
  "thu": "θu→",
  "tin": "tiɴ→",
  "tun": "tʊɴ→",
  "u": "ʔu↗",
  "wai": "we→",
  "win": "wɪɴ→",
  "ye": "jɛ↗",
  "zaw": "zɔ→",
  "zin": "ziɴ→"
}
```

#### `AMBIGUOUS_ROMANIZATIONS`
```json
[
  "ma",
  "may",
  "san",
  "so",
  "soe",
  "tin",
  "u",
  "win",
  "ye"
]
```

## ONNX model interface and style embeddings

Inspected ONNX graph signatures (ONNX tensor element type numbers: 1=float32, 7=int64):

| Model | Input | Type and shape | Output | Type and shape |
|---|---|---|---|---|
| `encoder.onnx` | `tokens` | int64 `[1, tokens]` | `durations` | int64 `[Castdurations_dim_0, tokens]` |
| | `style` | float32 `[1, 256]` | `prosody` | float32 `[Castdurations_dim_0, Concatprosody_dim_1, tokens]` |
| | | | `text` | float32 `[1, 512, tokens]` |
| `decoder.onnx` | `prosody` | float32 `[1, 640, frames]` | `audio` | float32 `[samples]` |
| | `text` | float32 `[1, 512, frames]` | | |
| | `style` | float32 `[1, 256]` | | |

`tokens` includes ID 0 on both ends, so encoder sequence length is phoneme count + 2. Feed shape `[1,N]`; data is int64. The encoder's output symbolic batch dimension should be 1 at runtime. The number of prosody channels is 640; encoded text channels are 512. `frames` is the sum of predicted durations.

For each voice, `voice.json` contains `centers`, `styles`, `vocab`, and `sample_rate`. Select index `argmin(abs(centers[i] - phoneme_count))`. Pass the entire selected style row as float32 shape `[1,256]` to both models; do not slice it to config `style_dim=128`. Reference center values: Shoon `[82,102,122,142,162,182,202]`; Thazin, Ko Banyar, Htet Myat `[85,105,125,145,165,185,205,225]`. Each style row is 256 floats. All voices use 178 vocab entries and 24,000 Hz sample rate.

## Duration expansion and audio math

- Encoder feed: `tokens = [[0, *phoneme_ids, 0]]` int64 and chosen style float32 `[1,256]`; fetch named outputs `durations`, `prosody`, `text`.
- Reject if any duration is below 1, or if sum is outside `[1,20000]`.
- Repeat encoder `prosody` and `text` along axis 2 by each token's duration: `np.repeat(prosody, durations[0], axis=2)` and same for text. Feed repeated tensors and style into decoder; take first output and flatten to 1-D float32 samples.
- Reject audio shorter than 2,400 samples (100 ms at 24 kHz) or containing NaN/Inf. Between text chunks append exactly 4,800 zero float32 samples (200 ms). Concatenate all pieces and clamp sample amplitudes to `[-1,1]`.
- WAV: mono, 16-bit PCM, 24,000 samples/second, uncompressed little-endian signed integer. Convert with `(samples * 32767).astype('<i2')`; write frames directly. Duration is sample count / 24,000.

## Model config facts

`config.json` and `inference_config.json` in the reference are identical. They specify `dim_in=64`, `hidden_dim=512`, `n_layer=3`, `dropout=0.2`, `n_mels=80`, `style_dim=128`, `n_token=178`, `max_dur=50`; decoder type `istftnet`, initial channels 512, upsample rates `[10,6]`, kernels `[20,12]`, ISTFT hop 5, FFT 20, residual kernels `[3,7,11]`, each dilation set `[1,3,5]`; BERT vocabulary 178, hidden 768, 12 heads, intermediate 2048, max positions 512, 12 layers, dropout 0.1. These training/inference config dimensions do not override the actual ONNX signatures above.
