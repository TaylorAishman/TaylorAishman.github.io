---
title: Security advisories closed in serde_json
summary: Three RustSec advisories stopped the daily checks. New lockfiles correct the problem.
project: ESP32-DesktopTerminal
draft: true
---

The daily checks failed from 2026-12-07. The cause was not in the firmware. Three advisories for `serde_json` 1.0.154 made the dependency audit fail:

- RUSTSEC-2026-0649
- RUSTSEC-2026-0650
- RUSTSEC-2026-0659

## Changes

| Crate | Before | After |
| --- | --- | --- |
| `serde_json` | 1.0.154 | 1.0.157 |
| `serde` | 1.0.229 | 1.0.230 |

`serde` 1.0.229 had no advisory, but its authors withdrew it. Only the two lockfiles changed. The dependency audit, the host tests and the firmware build pass.

## Open item

The audit gives a warning for `chrono` 0.4.45, which has no maintainer (RUSTSEC-2026-0543). The warning does not stop the build.
