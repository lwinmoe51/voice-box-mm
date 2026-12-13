# Voice Box MM

Voice Box MM is a Windows desktop speech synthesis app built with Tauri v2, Rust, and vanilla HTML/CSS/JavaScript. It uses the Nara Mini v1 model. Preserve the reference behavior documented in [the porting specification](.claude/skills/tts-porting-spec.md).

## Workspace boundaries

- `../nara-tts-test/` is a read-only reference. Never edit, generate files in, or clean files from that tree.
- Implement desktop application changes only under this `voice-box-mm/` directory.
- Runtime model/rule/eSpeak resources are under `src-tauri/resources/`. In portable builds, resolve `resources/` beside `current_exe()` first; use Tauri's managed resource directory for development or installer builds. Never depend on the process working directory.
- Keep generated build output in the desktop project's normal build directories; do not copy generated or user audio into the reference tree.

## Porting requirements

- Follow the exact normalization, Burmese G2P, names, lexicon/rule formats, token mapping, model calls, style selection, duration expansion, and WAV math in `.claude/skills/tts-porting-spec.md`.
- Target Windows 11 x64. Build the Tauri application with the Windows MSVC Rust toolchain and package the resource tree. Keep paths Unicode-safe and pass subprocess arguments as distinct arguments; never depend on a shell or current-directory-relative paths.
- Keep inference on CPU and use the bundled ONNX files. Preserve sample rate 24,000 Hz and mono PCM16 WAV output.
- Build portable Windows ZIP releases with `package-portable.ps1`; package the executable with its sibling `resources/` directory and ONNX Runtime DLL.
- Do not start Rust or UI implementation until the user requests the next chunk.

