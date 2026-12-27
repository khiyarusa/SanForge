# 18 — SanForge v3 roadmap note (proposed, not started)

v2.0.0 closed the v1 limits (stages 60–79): unsigned Windows/macOS/Linux
packaging, richer real-map streaming/fidelity/navigation, livelier UI, Rust
core profiling, multi-step agent plans/diff/cost/audit, open.mp/classic parity
proof, systems balance, safe packs/plugins, security/fuzz corpus, full fa/en +
accessibility.

v3 is **not started** and awaits Amin's direction. Proposed themes, honestly
labelled as ideas:

1. **Owner items first**
   - Code-signing certificates (Windows Authenticode, macOS Developer ID +
     notarization) only if Amin personally provides them; never bought, started
     or faked by the builder.
   - Real GTA-folder end-to-end verification on Amin's own machine (read-only
     DFF/TXD/COL), plus multi-material texture edge cases and 16-bit TXD
     formats.
2. **Deeper real-map fidelity** — texture atlas upload batching, collision
   mesh preview, interior/portal linking from the user's own GTA files,
   improved LOD/frustum heuristics within weak-PC budgets.
3. **Agent evolution** — richer plan reasoning, user-editable plan steps,
   per-provider streaming responses, offline/local-provider tuning; always on
   the same Command Bus, visible, undoable, approval for destructive/broad work,
   cost cap + instant stop.
4. **Ecosystem** — optional curated community pack registry (signed by hash,
   provenance/licence required), more RP systems balance presets, Pawn
   diagnostics from real compiler warnings, import from existing open-source
   gamemodes with license checks.
5. **Platform polish** — signed-auto-update channel only after signing exists,
   Windows/macOS parity smoke screenshots, larger fixture gallery.

No v3 stage files exist yet; this note is a planning aid only.
