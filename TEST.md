# Test: M465E Multi-tap Echo

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/Multi-Tap-Echo.WBSps.ca`): `cargo test` in `rust/`, or
`cargo test -p wbs-multi-tap-echo` from a workspace that patches it in. Known answers:

- **impulse_taps_at_the_set_times_and_levels**: the done-when (1) of XTM.WBSps.ca#140: an impulse gives four echoes at 10 / 125 / 333 / 1000 ms at 0 / −6 / −12 / −20 dB and nothing else; PAN hard left and centre (−3 dB) on stereo.
- **feedback_decays_as_set**: the done-when (2): the longest tap's repeats at 50 % and 80 % are 0.5ᵏ and 0.8ᵏ to 1e-5; DAMP makes them softer and darker.
- **sync_snaps_to_sixteenths_and_mix_and_out**: SYNC at 100 BPM, MIX 0, IN out.
- **settings_are_checked**: a bad set changes nothing.

The insert wrapper and its golden file (`tests/golden/M465E.json`): `cargo test -p wbs-inserts` in
Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Multi-Tap-Echo.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on the view, and
`/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM.

1. On an M465E pick a flow on the RECEIVER. Its output is `<source>.Echoed`.
2. Clap: four echoes at the red screen's times, placed left and right.
3. FEEDBACK up: the repeats go on; DAMP down: each darker.
4. LOGGING ▸ BPM on a music flow, then the ♩ key: BPM takes its tempo; SYNC: the times snap to sixteenths.
5. IN off: straight through.

Last test by hand: not recorded.
