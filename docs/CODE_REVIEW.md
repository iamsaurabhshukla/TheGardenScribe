# Code review by topic (reading only; each row covers 5 tasks)

R reads correctly, needs a Windows run · F fixed in this pass · B open weakness · M missing · E inside TinyASR · N not applicable

Totals: {'R': 130, 'F': 10, 'B': 27, 'M': 22, 'E': 7, 'N': 4}

| # | Verdict | Topic | Note |
|---|---|---|---|
| 1 | R | Cargo workspace membership, package names, targets, and feature flags |  |
| 2 | B | Rust toolchain version, target triples, and compiler configuration | Rust version not pinned |
| 3 | B | direct and transitive dependency versions in Cargo.lock | no Cargo.lock committed |
| 4 | R | Windows-specific dependency features and conditional compilation branches |  |
| 5 | R | application entry points, binary targets, and crate boundaries |  |
| 6 | R | audio, VAD, ASR, UI, and Windows integration module ownership |  |
| 7 | R | model asset inventory, file sizes, hashes, and expected directory structure |  |
| 8 | R | brooch artwork dimensions, alpha channel, formats, and resource references |  |
| 9 | R | installer scripts, build scripts, workflow files, and artifact naming |  |
| 10 | B | README, license files, model cards, third-party notices, and release gates | model licence unresolved |
| 11 | R | Windows GUI subsystem declaration for the release executable |  |
| 12 | R | GUI entry point and console allocation behavior |  |
| 13 | R | startup ordering between window creation and service initialization |  |
| 14 | R | visible main-window creation and initial show operation |  |
| 15 | R | message-loop entry, lifetime, exit codes, and termination conditions |  |
| 16 | R | panic hook, startup exception handling, and early-return paths |  |
| 17 | R | current-working-directory-independent resource lookup |  |
| 18 | R | model-loading worker creation without blocking initial window display |  |
| 19 | R | installer shortcut target, arguments, working directory, and icon |  |
| 20 | R | debug, release, and installed-build startup parity |  |
| 21 | R | main-window creation, ownership, and destruction |  |
| 22 | B | window sizing, minimum dimensions, and resize behavior | fixed-size window can clip at high scaling |
| 23 | M | window placement persistence and off-screen recovery |  |
| 24 | R | event-loop responsiveness during model initialization |  |
| 25 | R | UI-to-service message routing and typed event definitions |  |
| 26 | R | UI state transitions for startup, ready, recording, and error |  |
| 27 | R | thread-safe state access and ownership boundaries |  |
| 28 | R | application close, minimize, hide, and restore semantics |  |
| 29 | F | single-instance detection and second-launch behavior | second launch now reopens the window |
| 30 | B | clean main-window shutdown after worker and device cleanup | worker threads not joined |
| 31 | R | WS_EX_NOACTIVATE behavior on the actual popup HWND |  |
| 32 | R | WS_EX_TOOLWINDOW behavior and task-switcher visibility |  |
| 33 | R | WS_EX_LAYERED behavior with transparent brooch artwork |  |
| 34 | R | WS_POPUP creation and parent/owner relationship |  |
| 35 | R | SW_SHOWNOACTIVATE usage during popup display |  |
| 36 | R | SWP_NOACTIVATE usage during popup positioning and showing |  |
| 37 | R | WM_MOUSEACTIVATE handling and MA_NOACTIVATE response |  |
| 38 | R | SetWindowPos topmost behavior without foreground activation |  |
| 39 | R | popup show/hide calls for accidental activation flags |  |
| 40 | R | popup destruction and recreation without focus or z-order corruption |  |
| 41 | R | GetForegroundWindow capture before popup display |  |
| 42 | R | GetWindowThreadProcessId capture for the original target |  |
| 43 | R | GetGUIThreadInfo lookup for the focused child control |  |
| 44 | R | target HWND validity checks before recording |  |
| 45 | R | immutable target context stored in each dictation session |  |
| 46 | M | session ID association between hotkey, audio, inference, and target |  |
| 47 | R | stop-hotkey handling that preserves the original target context |  |
| 48 | R | popup and main-window handles excluded as user text targets |  |
| 49 | R | user-initiated foreground change detection during inference |  |
| 50 | F | target invalidation and safe transcript recovery behavior | log now capped and scrolls to newest text |
| 51 | R | Unicode SendInput event construction and scan-code handling |  |
| 52 | R | UTF-16 surrogate-pair handling for supplementary characters where relevant |  |
| 53 | R | Devanagari vowel signs, matras, and combining sequence insertion |  |
| 54 | R | Devanagari conjunct and virama sequence insertion |  |
| 55 | R | Latin script, punctuation, numbers, and mixed-script insertion |  |
| 56 | B | modifier-key release and hotkey suppression before injection | Shift and Windows keys not waited for |
| 57 | R | long transcript batching without dropped or reordered characters |  |
| 58 | N | multiline insertion and newline policy |  |
| 59 | R | foreground-target revalidation immediately before injection |  |
| 60 | N | clipboard fallback preservation, restoration, and race handling if used |  |
| 61 | R | Hidden-to-Appearing transition and initial visual timing |  |
| 62 | R | Appearing-to-Listening transition and state synchronization |  |
| 63 | R | Listening-to-Processing transition after recording stops |  |
| 64 | M | Processing-to-Success transition after committed transcription |  |
| 65 | F | Listening-to-Cancelled transition with no transcript insertion | cancel during processing now works |
| 66 | M | any-state-to-Error transition with actionable visual feedback |  |
| 67 | B | Disappearing-to-Hidden transition and resource cleanup | no fade-out |
| 68 | R | transition rejection for invalid or stale events |  |
| 69 | R | animation scheduling without a busy loop or UI-thread blocking |  |
| 70 | R | reduced-motion behavior and animation preference persistence |  |
| 71 | R | recording-device enumeration on initial startup |  |
| 72 | B | default-device identification and display | default device name not shown |
| 73 | R | user-selected device persistence and restoration |  |
| 74 | R | device-open failure reporting and recovery |  |
| 75 | F | microphone permission and access-denied handling | silent microphone now reported |
| 76 | R | input stream initialization across supported device formats |  |
| 77 | R | device removal during an active recording |  |
| 78 | B | device reconnection and explicit recovery behavior | new devices listed only after restart |
| 79 | R | live input-level measurement from actual captured samples |  |
| 80 | R | audio stream stop, callback teardown, and device resource release |  |
| 81 | R | mono input pass-through and stereo channel downmix |  |
| 82 | R | sample-rate detection and supported-rate conversion |  |
| 83 | R | resampling to the exact TinyASR-required rate |  |
| 84 | R | resampler continuity across callback boundaries |  |
| 85 | R | bounded ring-buffer capacity and overflow policy |  |
| 86 | R | audio callback execution time and absence of blocking operations |  |
| 87 | R | bounded fan-out queue behavior under inference backpressure |  |
| 88 | M | segment sequence numbering and sample-boundary consistency |  |
| 89 | B | silence, clipping, NaN, and invalid-sample handling | no NaN guard |
| 90 | R | long-session memory stability and audio-buffer reclamation |  |
| 91 | R | Silero VAD model initialization and actual input format |  |
| 92 | E | speech-onset detection without clipping initial phonemes |  |
| 93 | E | silence threshold behavior in quiet environments |  |
| 94 | E | pause handling within a continuous sentence |  |
| 95 | E | speech-end detection and trailing audio retention |  |
| 96 | E | minimum utterance duration and empty-segment rejection |  |
| 97 | B | maximum segment duration and long-speech handling | no dictation length limit; engine limit unknown |
| 98 | E | overlapping segment prevention and duplicate audio rejection |  |
| 99 | E | VAD failure reporting and deterministic fallback behavior |  |
| 100 | R | recording cancellation and finalization race prevention |  |
| 101 | R | English model file discovery and integrity validation |  |
| 102 | R | Hindi model file discovery and integrity validation |  |
| 103 | R | English model load completion and readiness state |  |
| 104 | R | Hindi model load completion and readiness state |  |
| 105 | R | both model instances resident concurrently in one application session |  |
| 106 | R | separate inference session ownership for English and Hindi |  |
| 107 | R | concurrent model initialization without UI-thread blocking |  |
| 108 | R | partial initialization failure and truthful degraded-mode reporting |  |
| 109 | R | model unload and reload policy without disabling bilingual default mode |  |
| 110 | R | both model resources released during clean application shutdown |  |
| 111 | M | English worker receives the same segment ID as the Hindi worker |  |
| 112 | R | English worker receives the intended normalized audio samples |  |
| 113 | R | English session push/finalize calls match the verified crate API |  |
| 114 | R | English inference runs independently of Hindi inference scheduling |  |
| 115 | R | English result retains source model and segment identity |  |
| 116 | R | English empty or malformed result handling |  |
| 117 | B | English worker panic/error propagation to application state | crashed model worker is not restarted |
| 118 | R | English inference cancellation and stale-result rejection |  |
| 119 | R | English worker queue bounds and backpressure behavior |  |
| 120 | R | English session reuse across consecutive utterances without state leakage |  |
| 121 | M | Hindi worker receives the same segment ID as the English worker |  |
| 122 | R | Hindi worker receives the intended normalized audio samples |  |
| 123 | R | Hindi session push/finalize calls match the verified crate API |  |
| 124 | R | Hindi inference runs independently of English inference scheduling |  |
| 125 | R | Hindi result preserves Devanagari output exactly as returned |  |
| 126 | R | Hindi empty or malformed result handling |  |
| 127 | B | Hindi worker panic/error propagation to application state | crashed model worker is not restarted |
| 128 | R | Hindi inference cancellation and stale-result rejection |  |
| 129 | R | Hindi worker queue bounds and backpressure behavior |  |
| 130 | R | Hindi session reuse across consecutive utterances without state leakage |  |
| 131 | R | fusion input representation for model, segment, and timing metadata |  |
| 132 | R | timestamp availability verification before timestamp-based alignment |  |
| 133 | R | confidence-score availability verification before score-based arbitration |  |
| 134 | R | same-word duplicate detection across English and Hindi hypotheses |  |
| 135 | R | preservation of Hindi words when English model returns a longer sentence |  |
| 136 | B | preservation of English technical terms inside Hindi speech | only terms listed in vocabulary.txt stay English |
| 137 | B | preservation of Hindi words inside English speech | merge rule unmeasured |
| 138 | B | mid-sentence language-switch ordering and segment stitching | language switch needs a pause |
| 139 | B | punctuation, numbers, names, and acronym handling across scripts | no special handling of names or numbers |
| 140 | R | deterministic conflict policy and retention of raw hypotheses for diagnostics |  |
| 141 | R | explicit state machine for idle, arming, listening, processing, and committed |  |
| 142 | R | single active dictation-session invariant |  |
| 143 | R | hotkey debounce and repeated-press behavior |  |
| 144 | R | race between stop event and final audio callback |  |
| 145 | R | race between English completion and Hindi completion |  |
| 146 | R | stale result suppression after a newer session starts |  |
| 147 | F | cancel token propagation to audio and both inference workers | cancel now honoured before typing |
| 148 | R | commit-once guarantee when both models finish |  |
| 149 | R | error recovery without leaving hidden recording or worker tasks |  |
| 150 | B | shutdown ordering across UI, hotkeys, audio, models, and windows | no ordered shutdown |
| 151 | B | home screen visibility and real readiness indicators | status is a text log, no indicators |
| 152 | B | separate English-model, Hindi-model, and bilingual-engine status display | no separate status panel |
| 153 | R | automatic bilingual mode as the default with no mandatory language toggle |  |
| 154 | M | microphone picker and functional microphone test control |  |
| 155 | B | live input meter driven by actual audio amplitude | level shown on brooch only |
| 156 | F | shortcut display and working shortcut configuration screen | taken shortcut now restores the old one |
| 157 | R | settings persistence and validation for every visible control |  |
| 158 | R | Hindi and English typography, glyph fallback, and text clipping |  |
| 159 | B | keyboard navigation, focus indicators, and accessible labels | dropdowns unlabelled |
| 160 | B | high-DPI layout, resizing, contrast, and reduced-motion preferences | no rescale between monitors |
| 161 | F | Alt+Space global registration and conflict reporting | conflict restores previous shortcut |
| 162 | R | Ctrl+Alt+Space fallback behavior where retained |  |
| 163 | M | shortcut picker key capture and invalid-combination rejection |  |
| 164 | R | shortcut unregistration on normal exit and error exit |  |
| 165 | B | tray icon creation and correct application identity | generic tray icon |
| 166 | R | tray Open action restoring the main window |  |
| 167 | M | tray Start/Stop actions preserving original target context |  |
| 168 | M | tray Show/Hide popup action without activation |  |
| 169 | R | close-to-tray and explicit Exit distinction |  |
| 170 | F | single-instance and orphan-process regression behavior | second launch reopens the window |
| 171 | R | per-user application-data directory selection |  |
| 172 | M | versioned configuration schema and migration |  |
| 173 | R | corrupt configuration recovery without startup failure |  |
| 174 | R | atomic settings writes and interrupted-write recovery |  |
| 175 | M | diagnostic log initialization without a console window |  |
| 176 | N | log redaction for credentials and sensitive data |  |
| 177 | R | no microphone audio or transcript network transmission |  |
| 178 | R | no telemetry, advertising, or mandatory account behavior |  |
| 179 | N | local history retention and deletion behavior if history exists |  |
| 180 | R | model and runtime error messages with actionable recovery guidance |  |
| 181 | R | release executable subsystem and GUI startup in installer output |  |
| 182 | F | installer inclusion of the correct executable and dependent resources | installer closes the running app first |
| 183 | R | model asset placement and runtime path resolution after installation |  |
| 184 | R | Start menu shortcut target, icon, arguments, and working directory |  |
| 185 | M | optional desktop shortcut behavior and installer selection |  |
| 186 | F | uninstaller file removal and preservation choice for user settings | uninstall entry added to Windows Apps |
| 187 | R | GitHub Actions Windows x64 build and artifact contents |  |
| 188 | B | Windows version and architecture compatibility claims verified against dependencies | compatibility never verified |
| 189 | B | TinyASR/model upstream revision and exact license evidence | licence evidence conflicts |
| 190 | R | existing signing and MODEL_LICENSE_AUDIT_CONFIRMED release gates preserved |  |
| 191 | B | unit tests for audio conversion, state, config, and fusion boundaries | tests cover only typing and merging |
| 192 | M | integration test for both model workers receiving the same audio segment |  |
| 193 | M | real English speech transcription test with recorded expected text |  |
| 194 | M | real Hindi speech transcription test with recorded expected Devanagari text |  |
| 195 | M | real Hinglish transcription test with mid-utterance language switching |  |
| 196 | M | native Windows Notepad focus-preservation and insertion test |  |
| 197 | M | native Windows browser and word-processor insertion regression tests |  |
| 198 | M | popup animation transition and non-activation regression tests |  |
| 199 | M | cold-start, warm-start, idle CPU, memory, and long-session measurements |  |
| 200 | R | README, test results, audit, bilingual design, focus design, and release report consistency |  |


## Task-by-task reading (0.4.4, not run)
{'NOT IMPLEMENTED': 514, 'READ, NO BUG SEEN': 367, 'NEEDS WINDOWS OR OUTSIDE EVIDENCE': 25, 'WEAKNESS OPEN': 66, 'FIXED': 18}
Critical fix: model workers held the ready channel, so start-up could never finish.
