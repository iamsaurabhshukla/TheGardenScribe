# Policies
**Release target:** x86_64-pc-windows-msvc only.
**Vocabulary:** `%APPDATA%\TheGardenScribe\vocabulary.txt`, whitespace-separated, read at the end of each dictation. In a phrase judged Hindi, a listed English word replaces the Hindi words overlapping it in time.
**Elevation:** Windows blocks SendInput into programs at a higher integrity level (run as administrator), and does not report the block.
**Files the app creates**, all in `%APPDATA%\TheGardenScribe`: language.txt (older versions), mic.txt, key.txt, volume.txt, settings.tmp. vocabulary.txt is created by the user. `--self-test` writes self-test.json or the `--json` path.
