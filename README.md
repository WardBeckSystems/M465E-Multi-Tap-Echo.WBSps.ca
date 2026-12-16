# M465E Multi-tap Echo

Four echoes of the input for the Ward-Beck XTM and the Ward-Beck Audio Tap, each at its own time, level and place, the last fed back through a damping filter so the echoes repeat and darken. For a promo, a music show's vocal, a stinger; tempo from the BPM module.

The M465 Reverb Module family, E for echo. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.3
([XTM.WBSps.ca#140](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/140)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB), two units wide.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| TAP 1 … 4 TIME | 1 … 2000 ms | each tap's delay |
| TAP 1 … 4 LEVEL | −60 … 0 dB | each tap's level; its key: on / off |
| TAP 1 … 4 PAN | L … R | each tap's place on a stereo flow (equal power) |
| FEEDBACK   | 0 … 95 % | the longest tap fed back |
| DAMP       | 500 Hz … 20 kHz | a low pass in the feedback (20 kHz: none) |
| MIX        | 0 … 100 % | dry … wet |
| BPM, SYNC  | 40 … 240 | SYNC in: each TIME snaps to the nearest sixteenth at BPM; the ♩ key takes the BPM module's tempo |

Meters: `tap1_play_ms` … `tap4_play_ms` (the times played, SYNC snapped), `peak`, `lamp`.

## How it works

1. One 2 s line per channel (stereo: one line of the mean, so the taps can be panned), written with the input plus FEEDBACK × the damped read of the longest tap.
2. The taps read it at their times, with their levels and pans.
3. Out: (1 − MIX) × the input + MIX × the taps.

## Layout

- `rust/`: the DSP, crate `wbs-multi-tap-echo` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M465E`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M465E`, `M465E.2` …, output
  `<source>.Echoed`).
- `web/M465E.ts`: the face, for the XTM.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
