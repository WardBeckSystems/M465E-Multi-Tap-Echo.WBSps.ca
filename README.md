# M465E Multi-tap Echo

Four echoes of the input for the Ward-Beck XTM and the Ward-Beck Audio Tap, each at its own time, level and place, the last fed back through a damping filter so the echoes repeat and darken. For a promo, a music show's vocal, a stinger; tempo from the BPM module.

The M465 Reverb Module family, E for echo. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.3
([XTM.WBSps.ca#140](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/140)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB), two units wide.

## How to use

Each TAP column has, from the top: TIME, LEVEL, PAN (its place from L to R), and its on key.
The red screen at the top shows the four times in milliseconds, or NO TAP.

- FEEDBACK repeats the longest tap that is on. DAMP makes each repeat darker; at OFF the repeats stay bright.
- For echoes in time with music: turn the small knob under the tempo screen, or push ♩ to take the tempo of the BPM module. Then push SYNC.
- The place of a tap works on a stereo flow only.
- Push the red key (IN, lettered ECHO) to compare with the input.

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

## Reuse it

Use one `M465E` for each flow: it keeps the 2 s delay lines of that flow. `process` works in place, on blocks of any
length and any number of channels. With two channels the echoes come from the mean of the two, so that PAN can place
them; with any other count each channel has its own echoes and PAN does nothing. IN out clears the lines.

## Layout

- `rust/`: the DSP, crate `wbs-multi-tap-echo` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M465E`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M465E`, `M465E.2` …, output
  `<source>.Echoed`).
- `rust/examples/use_it.rs`: the DSP in a program of your own.
- `web/M465E.ts`: the face, for the XTM.
- [module.json](module.json): the card of the module: its number, its engine and its guide.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
