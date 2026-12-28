# MIDI 2.0 profile: Multi-Tap-Echo.WBSps.ca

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
| `racks/m465e/bpm` | number |
| `racks/m465e/damp_hz` | number |
| `racks/m465e/feedback_pct` | number |
| `racks/m465e/insert` | bool |
| `racks/m465e/mix_pct` | number |
| `racks/m465e/on` | bool |
| `racks/m465e/out_db` | number |
| `racks/m465e/out_drive` | number |
| `racks/m465e/pre_drive` | number |
| `racks/m465e/pre_gain_db` | number |
| `racks/m465e/sync` | bool |
| `racks/m465e/tap1_db` | number |
| `racks/m465e/tap1_ms` | number |
| `racks/m465e/tap1_on` | bool |
| `racks/m465e/tap1_pan` | number |
| `racks/m465e/tap2_db` | number |
| `racks/m465e/tap2_ms` | number |
| `racks/m465e/tap2_on` | bool |
| `racks/m465e/tap2_pan` | number |
| `racks/m465e/tap3_db` | number |
| `racks/m465e/tap3_ms` | number |
| `racks/m465e/tap3_on` | bool |
| `racks/m465e/tap3_pan` | number |
| `racks/m465e/tap4_db` | number |
| `racks/m465e/tap4_ms` | number |
| `racks/m465e/tap4_on` | bool |
| `racks/m465e/tap4_pan` | number |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
