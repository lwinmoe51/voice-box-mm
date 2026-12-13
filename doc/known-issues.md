# Known issues

## `htet-myat` background noise

- **Status:** Deferred; investigate after release `2026.12.12`.
- **Observed:** The `htet-myat` voice has low-level background-like noise in generated audio. The noise has been observed in both the upstream `nara-mini-v1` Python reference and the Voice Box MM Rust ONNX runtime, including at speeds such as `1.50x`.
- **Scope:** This is currently tracked as a model/vocoder investigation. Since it reproduces in the upstream reference, it is not currently attributed to the Voice Box MM Rust audio export path.
- **Next step:** Compare raw decoder output and model/vocoder behavior for `htet-myat` after the `2026.12.12` release, using matching text, speed, and output format.
