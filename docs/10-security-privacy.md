# 10 — Security and privacy

- **API keys:** user's own AI key in the OS keyring only. Never in project
  files, exports, logs, screenshots, or repo. Key entry UI never echoes the
  full key back.
- **AI agent:** Command Bus only; transactions with preview/approval/Undo;
  scoped context; sandboxed templates/extensions with declared capabilities;
  full audit log in project history. No shell, no arbitrary filesystem access.
- **Extensions/templates:** capability manifest, sandbox execution, explicit
  install approval, one-click removal, no keyring access.
- **Exports:** no secrets embedded; RCON password is a placeholder the user
  sets; generated account code hashes passwords; SQL is parameterized in
  generated code (no string-built queries with player input).
- **User GTA install (real-asset mode):** read locally, cache locally, never
  uploaded, excluded from exports/sharing. No Rockstar assets redistributed.
- **Network:** the tool works fully offline for human building. Network use is
  limited to: user's AI provider, optional update check, optional catalog/
  server-binary downloads with pinned checksums. Each is visible and
  disableable.
- **Project files:** autosave + transaction log for crash recovery; imports
  (project/template/extension) validated before apply; malformed files fail
  with human Persian errors, never partial corruption.
- **Privacy:** no telemetry by default. If ever added: opt-in, documented,
  no project content, no keys, no coordinates of user servers.
