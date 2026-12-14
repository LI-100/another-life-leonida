use crate::economy::PortfolioState;
use crate::quest::NeonCrownStoryState;
use crate::romance::CutsceneFadeTransition;
use crate::story_bridge::MainStoryBridgeState;
use crate::survival::SurvivalNeeds;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const SIDECAR_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_SIDECAR_REL_PATH: &str =
    "data/another_life/another_life_public_save.json";

/// Non-invasive JSON sidecar save payload.
/// Never touches or mutates Rockstar's binary GTA VI save files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SidecarSaveData {
    pub schema_version: u32,
    pub edition: String,
    pub save_slot: u8,
    pub archetype_id: String,
    pub in_game_day: u32,
    pub hour_of_day: f32,
    pub survival: SurvivalNeeds,
    pub story_bridge: MainStoryBridgeState,
    pub portfolio: PortfolioState,
    pub romance: CutsceneFadeTransition,
    pub neon_crown: NeonCrownStoryState,
    pub shifts_completed: u32,
}

impl Default for SidecarSaveData {
    fn default() -> Self {
        Self {
            schema_version: SIDECAR_SCHEMA_VERSION,
            edition: "public_free".to_string(),
            save_slot: 0,
            archetype_id: "neon_bouncer".to_string(),
            in_game_day: 1,
            hour_of_day: 9.0,
            survival: SurvivalNeeds::default(),
            story_bridge: MainStoryBridgeState::default(),
            portfolio: PortfolioState::default(),
            romance: CutsceneFadeTransition::default(),
            neon_crown: NeonCrownStoryState::default(),
            shifts_completed: 0,
        }
    }
}

impl SidecarSaveData {
    /// Resolves the sidecar save path for `slot` relative to `base_dir`.
    /// Slot 0 uses the canonical `data/another_life/another_life_public_save.json` path;
    /// slots 1..=7 use `data/another_life/another_life_public_save_slot{N}.json`.
    pub fn resolve_path(base_dir: &Path, slot: u8) -> PathBuf {
        if slot == 0 {
            base_dir.join(DEFAULT_SIDECAR_REL_PATH)
        } else {
            base_dir
                .join("data")
                .join("another_life")
                .join(format!("another_life_public_save_slot{slot}.json"))
        }
    }

    pub fn to_pretty_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let mut parsed: Self =
            serde_json::from_str(raw).map_err(|e| format!("Sidecar JSON error: {e}"))?;
        if parsed.schema_version != SIDECAR_SCHEMA_VERSION {
            return Err(format!(
                "Unsupported sidecar schema version {} (expected {})",
                parsed.schema_version, SIDECAR_SCHEMA_VERSION
            ));
        }
        parsed.survival.clamp_all();
        // Reset any mid-transition screen fade to Idle on cold load
        parsed.romance.reset_to_idle();
        Ok(parsed)
    }

    /// Atomically persists the sidecar JSON file via a `.tmp` sibling + rename.
    pub fn save_atomic(&self, target_path: &Path) -> io::Result<()> {
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = self
            .to_pretty_json()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        let tmp_path = target_path.with_extension("json.tmp");
        fs::write(&tmp_path, json.as_bytes())?;
        fs::rename(&tmp_path, target_path)?;
        Ok(())
    }

    pub fn load_from_path(target_path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(target_path)
            .map_err(|e| format!("Failed reading {}: {e}", target_path.display()))?;
        Self::from_json_str(&raw)
    }
}
