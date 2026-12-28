# Block diagrams: Expander.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M467E Expander

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/m467e/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/m467e/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/m467e/pre_drive` |
| IN | switch | IN out: straight through | `racks/m467e/insert` |
| PEAK ENVELOPE | detector | Peak held at once, falls one pole over RELEASE (10 to 2000 ms) | `racks/m467e/release_ms` |
| LINK | switch | In: one detector and gain from the loudest channel; out: one per channel | `racks/m467e/link` |
| EXPANDER CURVE | control | Under THRESHOLD (-80 to 0 dBFS) gain = (RATIO 1.5 to 4 - 1) x (envelope - THRESHOLD), no lower than -RANGE (0 to 80 dB) | `racks/m467e/thld_db` `racks/m467e/ratio` `racks/m467e/range_db` |
| ATTACK | control | Gain opens one pole in dB over ATTACK (0.1 to 50 ms); closes with the envelope | `racks/m467e/attack_ms` |
| EXPANDER GAIN | gain | Multiplies the samples | – |
| GAIN REDUCTION | meter | Deepest reduction, falls 40 dB/s; OPEN under 1 dB of reduction | – |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/m467e/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/m467e/out_db` |
| OUTPUT | output | The flow after the insert | – |
