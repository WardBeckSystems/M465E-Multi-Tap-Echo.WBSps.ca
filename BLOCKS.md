# Block diagrams: Multi-Tap-Echo.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M465E Multi-tap Echo

Read from: [rust/src/lib.rs](rust/src/lib.rs)

```mermaid
flowchart LR
    M465E__input(["RECEIVER"])
    M465E__rack{{"RACK ON"}}
    M465E__pre[/"PRE GAIN AND DRIVE"\]
    M465E__in{{"IN"}}
    M465E__sum(("LINE INPUT"))
    M465E__write(("INPUT PLUS FEEDBACK"))
    M465E__line["DELAY LINE"]
    M465E__tempo[["TEMPO SYNC"]]
    M465E__tap1["TAP 1"]
    M465E__tap2["TAP 2"]
    M465E__tap3["TAP 3"]
    M465E__tap4["TAP 4"]
    M465E__echoes(("TAP SUM"))
    M465E__longest["LONGEST TAP READ"]
    M465E__damping["DAMPING LOW PASS"]
    M465E__feedback[/"FEEDBACK"\]
    M465E__mix(("MIX"))
    M465E__post[/"DRIVE OUT AND TRIM"\]
    M465E__output(["ECHOED FLOW"])
    M465E__input --> M465E__rack
    M465E__rack --> M465E__pre
    M465E__pre --> M465E__in
    M465E__in --> M465E__sum
    M465E__sum --> M465E__write
    M465E__write --> M465E__line
    M465E__line --> M465E__tap1
    M465E__tap1 --> M465E__echoes
    M465E__tempo -.-> M465E__tap1
    M465E__line --> M465E__tap2
    M465E__tap2 --> M465E__echoes
    M465E__tempo -.-> M465E__tap2
    M465E__line --> M465E__tap3
    M465E__tap3 --> M465E__echoes
    M465E__tempo -.-> M465E__tap3
    M465E__line --> M465E__tap4
    M465E__tap4 --> M465E__echoes
    M465E__tempo -.-> M465E__tap4
    M465E__line --> M465E__longest
    M465E__longest --> M465E__damping
    M465E__damping --> M465E__feedback
    M465E__feedback --> M465E__write
    M465E__echoes --> M465E__mix
    M465E__mix --> M465E__post
    M465E__post --> M465E__output
    M465E__rack --> M465E__output
    M465E__in --> M465E__post
    M465E__in --> M465E__mix
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/m465e/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m465e/pre_gain_db` `racks/m465e/pre_drive` |
| IN | switch | IN out: straight through; the line is cleared when it comes back | `racks/m465e/insert` |
| LINE INPUT | mixer | Stereo: mean of the two channels; otherwise each channel on its own | – |
| INPUT PLUS FEEDBACK | mixer | Sum written into the line | – |
| DELAY LINE | delay | 2 s ring, one for stereo, else one per channel | – |
| TEMPO SYNC | control | SYNC snaps each TIME to the nearest sixteenth at 40 to 240 BPM, at most 2 s | `racks/m465e/sync` `racks/m465e/bpm` |
| TAP 1 | delay | Read at 1 to 2000 ms, level -60 to 0 dB or off, equal power pan on stereo | `racks/m465e/tap1_on` `racks/m465e/tap1_ms` `racks/m465e/tap1_db` `racks/m465e/tap1_pan` |
| TAP 2 | delay | Read at 1 to 2000 ms, level -60 to 0 dB or off, equal power pan on stereo | `racks/m465e/tap2_on` `racks/m465e/tap2_ms` `racks/m465e/tap2_db` `racks/m465e/tap2_pan` |
| TAP 3 | delay | Read at 1 to 2000 ms, level -60 to 0 dB or off, equal power pan on stereo | `racks/m465e/tap3_on` `racks/m465e/tap3_ms` `racks/m465e/tap3_db` `racks/m465e/tap3_pan` |
| TAP 4 | delay | Read at 1 to 2000 ms, level -60 to 0 dB or off, equal power pan on stereo | `racks/m465e/tap4_on` `racks/m465e/tap4_ms` `racks/m465e/tap4_db` `racks/m465e/tap4_pan` |
| TAP SUM | mixer | The four taps added, left and right on stereo | – |
| LONGEST TAP READ | processor | The line read at the longest tap that is on | – |
| DAMPING LOW PASS | filter | One pole, 500 Hz to 20 kHz (20 kHz: no filter) | `racks/m465e/damp_hz` |
| FEEDBACK | gain | 0 to 95 percent | `racks/m465e/feedback_pct` |
| MIX | mixer | (1 - MIX) x input + MIX x taps, 0 to 100 percent | `racks/m465e/mix_pct` |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m465e/out_drive` `racks/m465e/out_db` |
| ECHOED FLOW | output | The output flow of the module | – |
