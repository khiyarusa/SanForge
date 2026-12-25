---
name: ai-tool-safety
description: In-tool AI: user API key in OS keyring only, Command Bus only, every change a preview/approval/Undo transaction, scoped context, sandboxed templates/extensions with capability manifests, audit log, atomic failure behavior, never claim success without boot/screenshot evidence.
---

# ai-tool-safety

In-tool AI: user API key in OS keyring only, Command Bus only, every change a preview/approval/Undo transaction, scoped context, sandboxed templates/extensions with capability manifests, audit log, atomic failure behavior, never claim success without boot/screenshot evidence.

## Rules

- Read the relevant docs in `docs/` before acting (MASTER-PROMPT.md maps them).
- open.mp primary, SA-MP classic compatibility — always.
- Mutate project state only through typed commands on the Command Bus.
- Evidence over claims: tests, boot log, screenshots in PROGRESS.md.
- Small steps, brief thinking; stuck >20 min on one bug: skip, note, continue.
- No subagents, no secrets in repo, no Rockstar assets, human Persian copy.
