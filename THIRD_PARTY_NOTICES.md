# Third-party notices

The Garden Scribe application is licensed under GPL-3.0-or-later. The installer includes a generated `licenses.html` with the complete license text and attribution for every crate in the locked Windows dependency graph.

## Speech recognition and model files

- TinyASR 0.1.0 engine: Apache-2.0, per the [upstream Cargo manifest](https://github.com/dkaraush/tinyasr/blob/main/Cargo.toml).
- Silero VAD model: MIT, per the [upstream Silero VAD license](https://github.com/snakers4/silero-vad/blob/master/LICENSE).
- TinyASR model files: the upstream GitHub repository currently labels these Apache-2.0, while the [Hugging Face model repository](https://huggingface.co/TelegramMessenger/TinyASR/tree/main/models) labels its model files GPL-3.0. The bundled ASR archives match runtime hashes in the [upstream manifest](https://huggingface.co/TelegramMessenger/TinyASR/blob/main/checkpoints/manifest.json), but the source package does not pin that manifest's revision. Their applicable license needs confirmation before public redistribution. The generated Cargo report does not cover model files.

The model archives are included unchanged and are checked against SHA-256 digests at startup. The Cargo-generated license report includes complete crate license texts; it does not settle the model license conflict. Confirm the model terms and preserve the applicable model license text before a public release.
