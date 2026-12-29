# Third-party notices

The Garden Scribe application is licensed under GPL-3.0-or-later. The installer includes a generated `licenses.html` with the complete license text and attribution for every crate in the locked Windows dependency graph.

## Speech recognition and model files

- TinyASR 0.1.0 engine: Apache-2.0, per its upstream Cargo manifest.
- Silero VAD model: MIT, per the upstream Silero VAD license.
- TinyASR model files: the upstream GitHub repository currently labels these Apache-2.0, while the Hugging Face model repository labels its model files GPL-3.0. The bundled ASR archives match runtime hashes in the upstream manifest, but the source package does not record that manifest's revision. Their applicable license needs confirmation before public redistribution. The generated Cargo report does not cover model files.

The model archives are included unchanged and are checked against SHA-256 digests at startup. Keep releases private until the model license conflict and exact revision are resolved.
