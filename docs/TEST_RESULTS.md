# Test results

Static checks (Linux, Python):

- PASS en-es-it-pt.tzf.gz: SHA-256 matches engine.rs, gzip decompresses (7f2dcfcf16ab)
- PASS hi-mr-ur.tzf.gz: SHA-256 matches engine.rs, gzip decompresses (e3e961db0dfb)
- PASS silero_vad.onnx.gz: SHA-256 matches engine.rs, gzip decompresses (4f4fd094f7d0)
- PASS art byte sizes match the dimensions in brooch.rs and window.rs
- PASS checklist holds 1000 unique IDs

Not run: cargo fmt, test, build; installer; anything on Windows. No Rust toolchain available.
