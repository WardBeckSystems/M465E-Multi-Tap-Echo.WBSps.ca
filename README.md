# M465E Multi-tap Echo

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M465E Multi-tap Echo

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

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M465E Multi-tap Echo** | FOUR ECHOES WITH FEEDBACK AND TEMPO | [#reverb-3](https://xtm.wbsps.ca/#reverb-3) | new; from [M465](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M465-Reverb-Module) | [wbs-multi-tap-echo](https://github.com/WardBeckSystems/M465E-Multi-Tap-Echo.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

Four echoes of the input for the Ward-Beck XTM and the Ward-Beck Audio Tap, each at its own time, level and place, the last fed back through a damping filter so the echoes repeat and darken. For a promo, a music show's vocal, a stinger; tempo from the BPM module.

The M465 Reverb Module family, E for echo. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.3
([XTM.WBSps.ca#140](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/140)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB), two units wide.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M465E Multi-tap Echo

#### What it is for

The M465E makes four echoes, each with its own time, level and place. Use it on a vocal, a promo or a stinger.

#### How it works

The Audio Tap runs the M465E as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Echoed at the end; the source flow does not change. Each of the four taps reads the sound some time later. FEEDBACK sends the longest tap back to the start, so the echoes repeat. DAMP makes each repeat darker.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Echoed, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Time screen** | Shows the times that the four taps play at now, in ms. |
| 3 | **TIME** | Sets the time of the tap, from 1 to 2000 ms. Each of the four taps has one. They start at 125, 250, 375 and 500 ms. |
| 4 | **LEVEL** | Sets the level of the tap, from −60 to 0 dB. They start at −3, −6, −9 and −12 dB. |
| 5 | **PAN** | Sets the place of the tap between L and R. It works only on a flow of two channels. |
| 6 | **Tap key** | The white key under each tap puts it on or off. All start on. |
| 7 | **FEEDBACK** | Sets how much of the longest tap goes back to the start, from 0 to 95 %. It starts at 30 %. |
| 8 | **DAMP** | Removes high tones from each repeat above this frequency, from 500 Hz to 20 kHz. It starts at 6 kHz. The end of the scale is OFF. |
| 9 | **MIX** | Sets the balance between the source and the echoes, from DRY to WET. It starts at 35 %. |
| 10 | **BPM** | Sets the tempo for SYNC, from 40 to 240 beats a minute. It starts at 120. The screen above shows it. |
| 11 | **♩** | Takes the tempo of the BPM module once for each push. |
| 12 | **SYNC** | The white key moves each tap to the nearest sixteenth note of the tempo. It starts out. |
| 13 | **Masking tape** | A strip to write on. Click it to write, to colour it or to draw on it. |
| 14 | **IN lamp** | The red lamp lights while the module is in. |
| 15 | **ECHO** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. The old echoes are gone when it goes in again. |

#### How to put one echo on a voice

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push ECHO until the IN lamp lights.
3. Push the keys of TAP 2, 3 and 4 out.
4. Turn TIME of TAP 1 to 300 ms.
5. Turn FEEDBACK to 0.
6. Turn MIX until the echo is loud enough.

**Result:** Each word comes back once, 300 ms later.

#### How to put the echoes in time with music

1. Turn BPM to the tempo of the music, or push ♩.
2. Push SYNC in.
3. Turn TIME of each tap near the note that you want.
4. Look at the time screen for the times that play.

**Result:** The echoes fall on the notes of the music.

#### How to let an echo fade away

1. Turn FEEDBACK up to 60 %.
2. Turn DAMP down to 3 kHz.
3. Stop the source and listen.

**Result:** The echoes repeat, get darker and fade out.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| You hear only the source. | MIX is at DRY, or all taps are off. | Turn MIX toward WET, and push a tap key in. |
| The echoes do not stop. | FEEDBACK is high. | Turn FEEDBACK down. Push ECHO out and in to clear them at once. |
| PAN does nothing. | The flow does not have two channels. | Use a stereo flow. |
| TIME moves, but the echo jumps in steps. | SYNC is in. | Push SYNC out. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M465E Multi-tap Echo" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: REVERB in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M465E for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#reverb-3](https://xtm.wbsps.ca/#reverb-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. TURN TIME of TAP 1 for its delay.
5. TURN LEVEL of TAP 1 for its loudness.
6. TURN MIX to WET for more echo.
7. LISTEN to the .Echoed flow at an M470W.
<!-- /made:use -->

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

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M465E | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M465E | out | `wbs-rack-m465e`, named `<source>.Echoed` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m465e/tap1_ms` is `GetRacksM465eTap1Ms` and `SetRacksM465eTap1Ms`; by OSC, the address `/racks/m465e/tap1_ms`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M465E.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M465E",
  "module": "M465E",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "tap1_on": true,
    "tap1_ms": 125,
    "tap1_db": -3,
    "tap1_pan": -0.6,
    "tap2_on": true,
    "tap2_ms": 250,
    "tap2_db": -6,
    "…": "18 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M465E","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M465E","settings":{"tap1_ms":125}}'
curl -s localhost:8467/api/racks -d '{"id":"M465E","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m465e/on` | M465E · IN | bool | true, false | – | – | get, set |
| `racks/m465e/insert` | M465E · INSERT | bool | true, false | – | – | get, set |
| `racks/m465e/tap1_on` | M465E · TAP 1 | bool | true, false | – | – | get, set |
| `racks/m465e/tap1_ms` | M465E · TAP 1 TIME | number | 1 … 2000 | ms | 1 | get, set |
| `racks/m465e/tap1_db` | M465E · TAP 1 LEVEL | number | −60 … 0 | dB | 0.5 | get, set |
| `racks/m465e/tap1_pan` | M465E · TAP 1 PAN | number | −1 … 1 | – | 0.05 | get, set |
| `racks/m465e/tap2_on` | M465E · TAP 2 | bool | true, false | – | – | get, set |
| `racks/m465e/tap2_ms` | M465E · TAP 2 TIME | number | 1 … 2000 | ms | 1 | get, set |
| `racks/m465e/tap2_db` | M465E · TAP 2 LEVEL | number | −60 … 0 | dB | 0.5 | get, set |
| `racks/m465e/tap2_pan` | M465E · TAP 2 PAN | number | −1 … 1 | – | 0.05 | get, set |
| `racks/m465e/tap3_on` | M465E · TAP 3 | bool | true, false | – | – | get, set |
| `racks/m465e/tap3_ms` | M465E · TAP 3 TIME | number | 1 … 2000 | ms | 1 | get, set |
| `racks/m465e/tap3_db` | M465E · TAP 3 LEVEL | number | −60 … 0 | dB | 0.5 | get, set |
| `racks/m465e/tap3_pan` | M465E · TAP 3 PAN | number | −1 … 1 | – | 0.05 | get, set |
| `racks/m465e/tap4_on` | M465E · TAP 4 | bool | true, false | – | – | get, set |
| `racks/m465e/tap4_ms` | M465E · TAP 4 TIME | number | 1 … 2000 | ms | 1 | get, set |
| `racks/m465e/tap4_db` | M465E · TAP 4 LEVEL | number | −60 … 0 | dB | 0.5 | get, set |
| `racks/m465e/tap4_pan` | M465E · TAP 4 PAN | number | −1 … 1 | – | 0.05 | get, set |
| `racks/m465e/feedback_pct` | M465E · FEEDBACK | number | 0 … 95 | % | 1 | get, set |
| `racks/m465e/damp_hz` | M465E · DAMP | number | 500 … 20000 | Hz | 10 | get, set |
| `racks/m465e/mix_pct` | M465E · MIX | number | 0 … 100 | % | 1 | get, set |
| `racks/m465e/bpm` | M465E · BPM | number | 40 … 240 | – | 1 | get, set |
| `racks/m465e/sync` | M465E · SYNC | bool | true, false | – | – | get, set |
| `racks/m465e/pre_gain_db` | M465E · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m465e/pre_drive` | M465E · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m465e/out_drive` | M465E · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m465e/out_db` | M465E · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-multi-tap-echo`](https://github.com/WardBeckSystems/M465E-Multi-Tap-Echo.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const TIME_MILLISECONDS: (f32, f32) = (1.0, 2000.0)` | The range of the time of a tap, milliseconds. |
| `const LEVEL_DECIBELS: (f32, f32) = (-60.0, 0.0)` | The range of the level of a tap, decibels. |
| `const PAN: (f32, f32) = (-1.0, 1.0)` | The range of the place of a tap: −1 left, +1 right. |
| `const FEEDBACK_PERCENT: (f32, f32) = (0.0, 95.0)` | The range of FEEDBACK, percent. |
| `const DAMP_HERTZ: (f32, f32) = (500.0, 20000.0)` | The range of DAMP, hertz: the low pass in the feedback; the top is no filter. |
| `const MIX_PERCENT: (f32, f32) = (0.0, 100.0)` | The range of MIX, percent: 0 dry, 100 wet. |
| `const BEATS_PER_MINUTE: (f32, f32) = (40.0, 240.0)` | The range of the tempo, beats a minute. |
| `const TAPS: usize = 4` | The taps. |
| `struct Tap` | One tap's controls. |
| `struct M465E` | The M465E: its controls, the lines and the meters. |
| `fn new() -> M465E` (`M465E`) | In; taps at 125 / 250 / 375 / 500 milliseconds (sixteenths at 120 BPM) at −3 / −6 / −9 / −12 decibels, panned left, right, left, right; FEEDBACK 30 percent … |
| `fn tap_milliseconds(&self, tap_index: usize) -> f32` (`M465E`) | The time a tap plays at, milliseconds: TIME, or with SYNC its nearest sixteenth at BPM (at least one, at most 2 seconds). |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M465E`) | Echoes `channels` (planar, in place). |
| `fn settings(&self) -> Value` (`M465E`) | The settings, as the insert grammar has them (wire names): tap1_on, tap1_ms, tap1_db, tap1_pan … tap4_*, feedback_pct, damp_hz, mix_pct, sync, bpm. |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`M465E`) | Changes any of the settings, each checked; nothing changes if one is wrong. |
| `fn meters(&self) -> Value` (`M465E`) | The meters: the times the taps play at (`tap1_play_ms` …, SYNC snapped), `peak` (the output), `lamp` (IN). |

Insert id: `M465E`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `tap1_play_ms`, `tap2_play_ms`, `tap3_play_ms`, `tap4_play_ms`, `peak`, `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `m465e(id, rackBreak)` | [web/M465E.ts](web/M465E.ts) | Makes an M465E face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `tap1_ms`, `tap1_db`, `tap1_pan`, `tap1_on`, `tap2_ms`, `tap2_db`, `tap2_pan`, `tap2_on`, `tap3_ms`, `tap3_db`, `tap3_pan`, `tap3_on`, `tap4_ms`, `tap4_db`, `tap4_pan`, `tap4_on`, `feedback_pct`, `damp_hz`, `mix_pct`, `bpm`, `sync`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-cols`, `data-ir-key`, `data-ir-kind`, `data-ir-max`, `data-ir-min`, `data-ir-mod`, `data-ir-screen`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-multi-tap-echo = { git = "https://github.com/WardBeckSystems/M465E-Multi-Tap-Echo.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! The M465E Multi-tap Echo in a program of your own: make it, set it, give it a block of audio.

use serde_json::json;

fn main() -> Result<(), String> {
    let mut echo = wbs_multi_tap_echo::M465E::new();
    // tap 1 at 300 milliseconds on the left, more repeats
    echo.set(json!({"tap1_ms": 300.0, "tap1_pan": -1.0, "feedback_pct": 50.0}).as_object().unwrap())?;
    // one block of 256 samples at 48 kilohertz, stereo: one slice for each channel, changed in place
    let (mut left, mut right) = (vec![0.1f32; 256], vec![0.1f32; 256]);
    echo.process(48_000, &mut [&mut left, &mut right]);
    println!("tap 1 plays at {} ms", echo.tap_milliseconds(0));
    println!("meters: {}", echo.meters());
    Ok(())
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-multi-tap-echo` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M465E` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Multi-Tap-Echo.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/reverb-view.ts`):

  ```ts
  import { m465e } from '../../Multi-Tap-Echo.WBSps.ca/web/M465E';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

Use one `M465E` for each flow: it keeps the 2 s delay lines of that flow. `process` works in place, on blocks of any
length and any number of channels. With two channels the echoes come from the mean of the two, so that PAN can place
them; with any other count each channel has its own echoes and PAN does nothing. IN out clears the lines.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Multi-Tap-Echo.WBSps.ca
```
<!-- /made:test -->

## How it works

1. One 2 s line per channel (stereo: one line of the mean, so the taps can be panned), written with the input plus FEEDBACK × the damped read of the longest tap.
2. The taps read it at their times, with their levels and pans.
3. Out: (1 − MIX) × the input + MIX × the taps.

## Layout

- `rust/`: the DSP, crate `wbs-multi-tap-echo` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M465E`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M465E`, `M465E.2` …, output
  `<source>.Echoed`).
- `rust/examples/use_it.rs`: the DSP in a program of your own.
- `web/M465E.ts`: the face, for the XTM.
- [module.json](module.json): the card of the module: its number, its engine and its guide.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## MIDI (Musical Instrument Digital Interface) 2.0

See [midi/README.md](midi/README.md) and `midi/profile.json`. The profile is a draft and a generator writes it. This profile lists the parameters of all inserts (`racks`), not only `racks/m465e/…`.

## Install and deploy

The Audio Tap gets the DSP (Digital Signal Processing) through `wbs-inserts` of Ward-Beck-Plugin-Core, by the git URL of this repository.
Thus, a change of the DSP goes into the Tap only when the Tap builds with the new version of this crate.

1. Get the Tap from [Ward-Beck-Audio-Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). Its README gives the released installers.
2. In the Tap, run `git submodule update --init Generators PTP Watermark modules`.
3. Run `cargo build --release`.
4. On Linux, run `linux/install.sh` to install your build as a user service.

The face ships with the XTM. The owner of the site deploys it with `python3 deploy.py` in the XTM.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
