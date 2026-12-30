# BI-LINGUAL-RECOGNITION

Two resident models, one worker thread each, identical audio. Text is inserted once, after stop.
The engine gives word timestamps but no confidence. Fusion: see app/src/fusion.rs.
A phrase with at least 30% English function words uses the English result; otherwise the Hindi result, with words from %APPDATA%\TheGardenScribe\vocabulary.txt taken from English.
Known weaknesses: short English phrases without function words stay in Devanagari; unlisted English terms stay in Devanagari; code switching without a pause can pick the wrong phrase. No accuracy has been measured.
