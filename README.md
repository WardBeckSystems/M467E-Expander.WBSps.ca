# M467E Expander

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M467E Expander

```mermaid
flowchart LR
    M467E__input(["INPUT"])
    M467E__chain_on{{"CHAIN ON"}}
    M467E__pre_gain[/"PRE GAIN"\]
    M467E__drive_in["DRIVE IN"]
    M467E__in_switch{{"IN"}}
    M467E__detector>"PEAK ENVELOPE"]
    M467E__link{{"LINK"}}
    M467E__curve[["EXPANDER CURVE"]]
    M467E__attack[["ATTACK"]]
    M467E__gain[/"EXPANDER GAIN"\]
    M467E__meter>"GAIN REDUCTION"]
    M467E__drive_out["DRIVE OUT"]
    M467E__trim_out[/"OUTPUT TRIM"\]
    M467E__output(["OUTPUT"])
    M467E__input --> M467E__chain_on
    M467E__chain_on --> M467E__pre_gain
    M467E__pre_gain --> M467E__drive_in
    M467E__drive_in --> M467E__in_switch
    M467E__in_switch --> M467E__gain
    M467E__in_switch --> M467E__link
    M467E__link --> M467E__detector
    M467E__detector -.-> M467E__curve
    M467E__curve -.-> M467E__attack
    M467E__attack -.-> M467E__gain
    M467E__attack -.-> M467E__meter
    M467E__gain --> M467E__drive_out
    M467E__drive_out --> M467E__trim_out
    M467E__trim_out --> M467E__output
    M467E__chain_on --> M467E__output
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M467E Expander** | SOFTENS ROOM NOISE BETWEEN WORDS | [#level-3](https://xtm.wbsps.ca/#level-3) | new; from [M467](https://github.com/WardBeckSystems/MODULES.DYNAMICS.M467-Noise-Gate-and-Meter-Module) | [wbs-expander](https://github.com/WardBeckSystems/M467E-Expander.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A downward expander for the Ward-Beck XTM and the Ward-Beck Audio Tap: it softens room noise between words without a gate's open and shut. Under THRESHOLD every dB the input falls becomes RATIO dB at the output (1:2: 10 dB under leaves 20 dB under), never more than RANGE.

The M467 Noise Gate family, E for expander. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.1
([XTM.WBSps.ca#138](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/138)); it stands in the XTM's LEVEL bucket 3 (DYNAMICS ▸ LEVEL), five beside five M466R.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M467E Expander

#### What it is for

The M467E makes the pauses quieter. It works more softly than a gate: the lower the sound falls, the more it takes away. Use it for room noise between words.

#### How it works

The Audio Tap runs the M467E as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Expanded at the end; the source flow does not change. Sound above THRESHOLD does not change. Below THRESHOLD, the module takes sound away by RATIO, and never more than RANGE.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Expanded, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Name strip** | The yellow strip names the module. Click it to write 8 letters. |
| 3 | **Setting screen** | Shows the threshold and the ratio. |
| 4 | **THRESHOLD** | Sets the level below which the module works, from −80 to 0 dBFS. It starts at −45 dBFS. |
| 5 | **RATIO** | Sets how strongly the sound falls below the threshold, from 1:1.5 to 1:4. It starts at 1:2. |
| 6 | **RANGE** | Sets the most that the module takes away, from 0 to 80 dB. It starts at 30 dB. |
| 7 | **ATT ms** | Sets how fast the sound comes back when somebody speaks, from 0.1 to 50 ms. It starts at 1 ms. |
| 8 | **RLS ms** | Sets how fast the module turns down in a pause, from 10 to 2000 ms. It starts at 150 ms. |
| 9 | **VU meter** | Shows what the module takes away. At 0 VU it takes nothing, at −20 it takes 20 dB. |
| 10 | **OPEN** | The green lamp lights while the module takes less than 1 dB. |
| 11 | **LINK** | Moves all channels together. It starts in. Push it out and each channel works alone. |
| 12 | **IN lamp** | The red lamp lights while the module is in. |
| 13 | **EXP** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to make the pauses of a voice quieter

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push EXP until the IN lamp lights.
3. Let the talker be silent.
4. Turn THRESHOLD up until the OPEN lamp goes out.
5. Let the talker speak, and look that OPEN lights.
6. Turn RANGE until the pauses are quiet enough.

**Result:** OPEN lights with the voice, and the needle drops in the pauses.

#### How to let each microphone of a group work alone

1. Pick the flow with the microphones at RECEIVER.
2. Push LINK out.
3. Set THRESHOLD just above the room noise.
4. Let one person speak, and listen to the other channels.

**Result:** Only the channel of the person who speaks comes up.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| Quiet words disappear. | THRESHOLD is above the level of quiet speech. | Turn THRESHOLD down, or turn RATIO down. |
| OPEN stays lit in the pauses. | The noise is above THRESHOLD. | Turn THRESHOLD up in small steps. |
| The noise goes up and down with the words. | RLS ms is too short. | Turn RLS ms up. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M467E Expander" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LEVEL in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M467E for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#level-3](https://xtm.wbsps.ca/#level-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH EXP until its lamp lights.
5. TURN THRESHOLD just above the room noise.
6. TURN RATIO up for deeper pauses.
7. WATCH OPEN. It goes out in pauses.
<!-- /made:use -->

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| THRESHOLD  | −80 … 0 dBFS | under it the expansion starts (default −45) |
| RATIO      | 1:1.5 … 1:4 | dB out for each dB in under THRESHOLD (default 1:2) |
| RANGE      | 0 … 80 dB | the most it takes (default 30) |
| ATTACK     | 0.1 … 50 ms | how fast it opens (default 1) |
| RELEASE    | 10 … 2000 ms | how fast the detector falls, so it closes (default 150) |
| LINK       | in / out | the channels together (default), or each alone |

Meters: `gr_db` (the GR VU), `env_db`, `open` (under 1 dB taken), `lamp`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M467E | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M467E | out | `wbs-rack-m467e`, named `<source>.Expanded` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m467e/thld_db` is `GetRacksM467eThldDb` and `SetRacksM467eThldDb`; by OSC, the address `/racks/m467e/thld_db`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M467E.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M467E",
  "module": "M467E",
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
    "thld_db": -45,
    "ratio": 2,
    "range_db": 30,
    "attack_ms": 1,
    "release_ms": 150,
    "link": true,
    "pre_gain_db": 0,
    "…": "3 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M467E","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M467E","settings":{"thld_db":-45}}'
curl -s localhost:8467/api/racks -d '{"id":"M467E","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m467e/on` | M467E · IN | bool | true, false | – | – | get, set |
| `racks/m467e/insert` | M467E · INSERT | bool | true, false | – | – | get, set |
| `racks/m467e/thld_db` | M467E · THRESHOLD | number | −80 … 0 | dBFS | 0.5 | get, set |
| `racks/m467e/ratio` | M467E · RATIO 1: | number | 1.5 … 4 | – | 0.1 | get, set |
| `racks/m467e/range_db` | M467E · RANGE | number | 0 … 80 | dB | 1 | get, set |
| `racks/m467e/attack_ms` | M467E · ATTACK | number | 0.1 … 50 | ms | 0.1 | get, set |
| `racks/m467e/release_ms` | M467E · RELEASE | number | 10 … 2000 | ms | 1 | get, set |
| `racks/m467e/link` | M467E · LINK | bool | true, false | – | – | get, set |
| `racks/m467e/pre_gain_db` | M467E · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m467e/pre_drive` | M467E · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m467e/out_drive` | M467E · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m467e/out_db` | M467E · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-expander`](https://github.com/WardBeckSystems/M467E-Expander.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const THRESHOLD_DECIBELS: (f32, f32) = (-80.0, 0.0)` | THRESHOLD, decibels relative to full scale: lowest and highest. |
| `const RATIO: (f32, f32) = (1.5, 4.0)` | RATIO: decibels out for each decibel in under THRESHOLD (1:1.5 … 1:4). |
| `const RANGE_DECIBELS: (f32, f32) = (0.0, 80.0)` | RANGE, decibels: the most it takes. |
| `const ATTACK_MILLISECONDS: (f32, f32) = (0.1, 50.0)` | ATTACK, milliseconds: how fast it opens. |
| `const RELEASE_MILLISECONDS: (f32, f32) = (10.0, 2000.0)` | RELEASE, milliseconds: how fast it closes. |
| `struct M467E` | The M467E: its controls, the envelopes and the meters. |
| `fn new() -> M467E` (`M467E`) | In, THRESHOLD −45 decibels relative to full scale, RATIO 1:2, RANGE 30 decibels, ATTACK 1 millisecond, RELEASE 150 milliseconds, LINK in. |
| `fn curve_decibels(&self, envelope_decibels: f32) -> f32` (`M467E`) | The gain in decibels (≤ 0) for an envelope of `envelope_decibels`. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M467E`) | Expands `channels` (planar, in place). |
| `fn settings(&self) -> Value` (`M467E`) | The settings, as the insert grammar has them. |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`M467E`) | Changes any of the settings, each checked; nothing changes if one is wrong. |
| `fn meters(&self) -> Value` (`M467E`) | The meters: `"gr_db"` (held, falling 40 decibels a second), `"env_db"` (the detector), `open` (less than 1 decibel taken: the lamp). |

Insert id: `M467E`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `gr_db`, `env_db`, `open`, `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `makeExpanderFace(id, labels, rackBreak)` | [web/M467E.ts](web/M467E.ts) | Makes an M467E face with id `id`; `labels` keeps the yellow labels (the LEVEL bucket's store). |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `thld_db`, `ratio`, `range_db`, `attack_ms`, `release_ms`, `link`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-level-label`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-expander = { git = "https://github.com/WardBeckSystems/M467E-Expander.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
// A tone 10 decibels under THRESHOLD leaves 20 decibels under it.
use wbs_expander::M467E;
use serde_json::json;

fn main() {
    let mut expander = M467E::new();
    expander.set(json!({"thld_db": -40.0, "ratio": 2.0}).as_object().unwrap()).expect("a setting in its range");
    let mut left: Vec<f32> = (0..48000).map(|sample_index| 0.00316228 * (sample_index as f32 * 0.1309).sin()).collect();
    let mut right = left.clone();
    for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        expander.process(48000, &mut [left_block, right_block]); // planar blocks, changed in place
    }
    println!("{}", expander.meters());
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
- **As a crate**: `wbs-expander` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M467E` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a plugin**: `M467E` is in the bundle `wbs-modules` (VST3, CLAP): `cargo xtask bundle wbs-modules --release` in [Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core).
- **As a face**: the XTM mounts this repo as `Expander.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/level-view.ts`):

  ```ts
  import { makeExpanderFace } from '../../Expander.WBSps.ca/web/M467E';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Expander.WBSps.ca
```
<!-- /made:test -->

## Install

The plugin is part of the Ward-Beck Audio Tap. To install the Tap, obey its
[Quick Start](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start).

The Tap gets this DSP (Digital Signal Processing) crate through `wbs-inserts`, from the git address of this repository.
To use a change in the Tap:

1. Push this repository.
2. In the Tap, run `cargo update -p wbs-expander`.
3. Build and install the Tap (`linux/install.sh` on Linux).

In the WBSps.ca workspace, `.cargo/config.toml` uses the local clone instead of the git address.

The face is part of the XTM. At [xtm.wbsps.ca](https://xtm.wbsps.ca) you install nothing.
To make a local build, run these commands in a clone of the XTM with its submodules:

```sh
npm install
npm run build
npm run preview
```

To publish a change:

1. Commit the change in this repository.
2. Move the submodule pointer in the XTM.
3. The owner of the site runs `deploy.sh` in the XTM.

## MIDI 2.0

MIDI (Musical Instrument Digital Interface) 2.0 profile: [midi/README.md](midi/README.md) and
[midi/profile.json](midi/profile.json). The profile is a **draft**. It is not registered with the MIDI Association.
The module is part of the Tap plugin `racks`. Thus the profile lists the parameters of all inserts. The parameters of
this module are `racks/m467e/…`. The profile puts `racks` in bucket CONTROL (`7D 00 00 13 01`).
`tools/midi2_profiles.py` in the WBSps.ca workspace writes the two files. Do not edit them by hand.

## On a job

Put it on a microphone in a noisy room, before the compressor or the leveler, so that they do not lift the noise.
Set THRESHOLD just above the room noise. When the first letters of a word get lost, lower THRESHOLD or ATTACK.

## How it works

1. The detector: the peak of the channels (LINK) held at once and falling with RELEASE (the M467 gate's envelope, instant attack so a sine's crest reads true).
2. The curve: unity over THRESHOLD; under it gain = (RATIO − 1) × (env − THRESHOLD), at most RANGE: a straight line of slope RATIO.
3. The gain opens with ATTACK (one pole in dB) and closes as the envelope falls.

## Layout

- `rust/`: the DSP, crate `wbs-expander` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M467E`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M467E`, `M467E.2` …, output
  `<source>.Expanded`).
- `web/M467E.ts`: the face, for the XTM.
- [rust/examples/use_it.rs](rust/examples/use_it.rs): the module in your own Rust program.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
