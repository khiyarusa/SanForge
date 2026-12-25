---
name: samp-openmp-core
description: open.mp primary server, SA-MP classic compatibility, limits, plugins/components, boot testing. Facts: open.mp v1.6.7.3218 baseline (re-check+pin), pawncc 3.10.11, sampctl 1.17.0, Linux 32-bit, 7777/UDP, server_log.txt, Runtime Error 19, crashdetect, limits 1000 objects/2000 vehicles/320 classes/2048+256 textdraws/4096 dialog chars, Streamer for large maps. Always design open.mp first; classic gets fallback or clear warning, never silent breakage. Boot test mandatory.
---

# samp-openmp-core

open.mp primary server, SA-MP classic compatibility, limits, plugins/components, boot testing. Facts: open.mp v1.6.7.3218 baseline (re-check+pin), pawncc 3.10.11, sampctl 1.17.0, Linux 32-bit, 7777/UDP, server_log.txt, Runtime Error 19, crashdetect, limits 1000 objects/2000 vehicles/320 classes/2048+256 textdraws/4096 dialog chars, Streamer for large maps. Always design open.mp first; classic gets fallback or clear warning, never silent breakage. Boot test mandatory.

## Rules

- Read the relevant docs in `docs/` before acting (MASTER-PROMPT.md maps them).
- open.mp primary, SA-MP classic compatibility — always.
- Mutate project state only through typed commands on the Command Bus.
- Evidence over claims: tests, boot log, screenshots in PROGRESS.md.
- Small steps, brief thinking; stuck >20 min on one bug: skip, note, continue.
- No subagents, no secrets in repo, no Rockstar assets, human Persian copy.
