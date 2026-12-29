# Audit of GardenScribe.zip (the Python prototype)
Basis: reading the source. It was only syntax-checked, never run.

**Keep:** model hashes; atomic settings write; explicit language; commit-only typing; the model owned by
one thread; painting and brooch assets.

**Defects and gaps**
- Partial `SendInput` is treated as total failure and the whole segment goes to the clipboard, so pasting
  can duplicate text.
- No capture of the target window: text goes wherever focus is, including the app's own window.
- The clipboard is overwritten without preserving it.
- The brooch says "listening" before the microphone has started.
- Assumes the device can capture 16 kHz (the prototype uses 16-bit integers, not float).
- The audio callback allocates and emits UI signals.
- Stream is rotated after 4 to 5 minutes (binding limit), possibly mid-speech.
- Depends on a third-party Python binding with no Windows wheel.
- Missing: installer, sleep/resume, device hot-plug, DPI and focus testing.

**Design source:** the original HTML reference is available in the first brief (`Hihihi.zip`).
