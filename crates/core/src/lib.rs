//! SanForge core — IR, Command Bus, validation, codegen, map data.
//!
//! One IR + one Command Bus: every authoring method and the in-tool AI mutate
//! only through typed commands on the bus.

pub mod ai;
pub mod balance;
pub mod boot;
pub mod bus;
pub mod canonical;
pub mod codegen;
pub mod col;
pub mod command;
pub mod db;
pub mod diagnostics;
pub mod diff;
pub mod helpers;
pub mod ir;
pub mod logic;
pub mod mapdata;
pub mod pack;
pub mod perf;
pub mod realgta;
pub mod realmap;
pub mod renderware;
pub mod security;
pub mod server_mgr;
pub mod store;
pub mod systems;
pub mod templates;
pub mod txd;
pub mod validation;
pub mod zip;

pub use bus::{Actor, BusSnapshot, ChangeSet, CommandBus, HistoryEntry, Transaction};
pub use canonical::{canonical_json, canonical_pretty, canonical_value, from_canonical};
pub use command::Command;
pub use helpers::{
    align_commands, array_commands, distribute_commands, spacing_warnings, AlignMode, Axis,
};
pub use ir::{DatabaseKind, Ir, IrNode, Issue, Node, ProjectMeta, Target, Vec3};
pub use mapdata::{height_at, Catalog};
pub use store::ProjectStore;
pub use systems::Systems;

pub const SANFORGE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pinned server/tool versions (see docs/07-tools-versions-licenses.md).
pub mod pins {
    pub const OPENMP_SERVER_VERSION: &str = "v1.6.7.3218";
    pub const PAWNCC_VERSION: &str = "3.10.10";
    pub const SAMPCTL_VERSION: &str = "1.17.0";
    pub const STREAMER_VERSION: &str = "v2.9.6";
    pub const SSCANF_VERSION: &str = "v2.13.8";
    pub const CRASHDETECT_VERSION: &str = "v4.22";
}

/// World coordinate bounds (locked in docs/03 and docs/04).
pub const WORLD_MIN: f32 = -3000.0;
pub const WORLD_MAX: f32 = 3000.0;

pub fn health() -> serde_json::Value {
    serde_json::json!({
        "ok": true,
        "version": SANFORGE_VERSION,
        "signed": false,
        "unsigned": true,
        "platform": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "primaryTarget": "open.mp",
        "compatTarget": "SA-MP classic",
        "pins": {
            "openmp": pins::OPENMP_SERVER_VERSION,
            "pawncc": pins::PAWNCC_VERSION,
        }
    })
}

/// Exported under a non-conflicting name for the server binary.
pub fn sanforge_health() -> serde_json::Value {
    health()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_reports_openmp_primary() {
        let h = health();
        assert_eq!(h["primaryTarget"], "open.mp");
        assert_eq!(h["pins"]["openmp"], "v1.6.7.3218");
    }

    #[test]
    fn world_bounds_cover_san_andreas() {
        assert_eq!(WORLD_MIN, -3000.0);
        assert_eq!(WORLD_MAX, 3000.0);
    }
}
