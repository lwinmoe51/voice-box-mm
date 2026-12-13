<p align="center">
  <img src="assets/readme-logo.png" alt="Voice Box MM Saung-Gauk Wave Box logo" width="160" height="160" />
</p>

<h1 align="center">Voice Box MM <sup>v2026.12.12</sup></h1>

<p align="center"><strong>Fast, Private, 100% Offline Burmese &amp; English Desktop Text-to-Speech Studio</strong></p>

<p align="center">
  <img alt="OS: Windows" src="https://img.shields.io/badge/OS-Windows_10_%2F_11-0078D4?style=flat-square&logo=windows" />
  <img alt="License: Apache 2.0" src="https://img.shields.io/badge/License-Apache_2.0-22C55E?style=flat-square" />
  <img alt="Framework: Tauri v2" src="https://img.shields.io/badge/Framework-Tauri_v2-24C8D8?style=flat-square&logo=tauri" />
  <img alt="Backend: Rust" src="https://img.shields.io/badge/Backend-Rust_1.75+-DEA584?style=flat-square&logo=rust" />
  <img alt="Engine: ONNX Runtime" src="https://img.shields.io/badge/Engine-ONNX_Runtime-005A9C?style=flat-square&logo=onnx" />
  <img alt="Version: 2026.12.12" src="https://img.shields.io/badge/Release-2026.12.12-22C55E?style=flat-square" />
</p>

Voice Box MM is an offline desktop voice synthesis workspace for content creators, narrators, and developers working with Burmese and English text. Type or paste a script, select a voice and cadence, then export a single audio file directly to a folder on your Windows PC.

## Features

- 🚀 **Local and private:** Speech synthesis runs on-device with no internet connection required and no telemetry.
- 🎙️ **Four natural voices:** Shoon, Thazin, Ko Banyar, and Htet Myat.
- ⚡ **Adjustable cadence:** Set speaking speed from 0.75× to 1.50×.
- 📁 **Two export formats:** Save uncompressed 24 kHz mono WAV or compressed 128 kbps MP3.
- 🌓 **Two themes:** Emerald Obsidian Dark Mode and Warm Paper Light Mode.
- 📂 **Native Windows file workflow:** Choose an output folder with the Windows folder picker and preview the destination filename before generating.
- 🔒 **Offline after installation:** The ONNX models, ONNX Runtime, and eSpeak-NG resources are bundled with the app.

## Portable release quick start

1. From the project’s **Releases** page, download `VoiceBoxMM-v2026.12.12-win64.zip`.
2. Extract the ZIP to a folder of your choice. Keep `VoiceBoxMM.exe`, `onnxruntime.dll`, and the `resources/` folder together.
3. Run `VoiceBoxMM.exe` and generate your first narration.

The portable app requires the Microsoft Edge WebView2 Runtime. Windows 11 normally includes it; install the runtime separately if it is missing. The release ZIP contains the app’s licenses and notices.

## Development and build

### Prerequisites

- Windows 10 or 11, x64 (the project’s primary build target is Windows 11 x64)
- Rust stable with the MSVC toolchain
- Visual Studio C++ Build Tools and a Windows SDK
- Microsoft Edge WebView2 Runtime
- Node.js LTS is optional; the current vanilla HTML/CSS/JavaScript frontend has no Node-based build step

Install the Tauri CLI if it is not already available:

```powershell
cargo install tauri-cli --version "^2" --locked
```

From the repository root, start the desktop app in development mode:

```powershell
Set-Location .\src-tauri
cargo tauri dev
```

To create a portable release build and ZIP, run the packaging script from the repository root:

```powershell
.\package-portable.ps1
```

The output is written to `release-portable/VoiceBoxMM-v2026.12.12-win64.zip`.

## Known issues

Low-level background noise has been observed with the **Htet Myat** voice in both the upstream Python reference and the Rust ONNX runtime, including at speeds such as 1.50×. It is deferred as a post-v2026.12.12 model/vocoder investigation. See [known issues](doc/known-issues.md).

## Credits and upstream attribution

Voice Box MM uses **Nara Mini v1**, created by YeeNyunn / Nara Audio for Burmese and English speech synthesis. We gratefully acknowledge the model creators and the upstream projects that make this application possible.

- [Nara Audio](https://naraaudio.app) · [Nara Mini v1 model](https://huggingface.co/YeeNyunn/nara-mini-v1)
- [eSpeak-NG](https://github.com/espeak-ng/espeak-ng) for English phonemization
- [Tauri](https://tauri.app/) and its community
- [Rust](https://www.rust-lang.org/) and its community
- [ONNX Runtime](https://onnxruntime.ai/) for local model inference

The project includes components under different license terms. See the root [LICENSE](LICENSE) and [NOTICE](NOTICE), plus the bundled `src-tauri/resources/` notices, for attribution and license details.
