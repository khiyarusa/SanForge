//! SanForge core — IR, Command Bus, validation, codegen, map data.
//!
//! Stage 00 skeleton: version and pinned target constants. The IR and Command
//! Bus arrive in stage 01.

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
        "primaryTarget": "open.mp",
        "compatTarget": "SA-MP classic",
        "pins": {
            "openmp": pins::OPENMP_SERVER_VERSION,
            "pawncc": pins::PAWNCC_VERSION,
        }
    })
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
