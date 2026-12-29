# MIDI 2.0 profile: Expander.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m467e/attack_ms` | number |
| `racks/m467e/insert` | bool |
| `racks/m467e/link` | bool |
| `racks/m467e/on` | bool |
| `racks/m467e/out_db` | number |
| `racks/m467e/out_drive` | number |
| `racks/m467e/pre_drive` | number |
| `racks/m467e/pre_gain_db` | number |
| `racks/m467e/range_db` | number |
| `racks/m467e/ratio` | number |
| `racks/m467e/release_ms` | number |
| `racks/m467e/thld_db` | number |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
