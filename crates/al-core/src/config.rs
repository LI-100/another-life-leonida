use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Configurable survival rate multiplier from `mods.ini` (`0x`, `0.5x`, `1.0x`, `2.0x`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurvivalRate {
    /// `0x` — Survival decay paused; food and sleep buffs still grant positive bonuses.
    Off,
    /// `0.5x` — Relaxed tropical pacing.
    Half,
    /// `1.0x` — Standard Leonida realism.
    Standard,
    /// `2.0x` — Hardcore survival challenge.
    Double,
}

impl Default for SurvivalRate {
    fn default() -> Self {
        Self::Standard
    }
}

impl SurvivalRate {
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Half => 0.5,
            Self::Standard => 1.0,
            Self::Double => 2.0,
        }
    }

    pub fn as_label(self) -> &'static str {
        match self {
            Self::Off => "0x",
            Self::Half => "0.5x",
            Self::Standard => "1.0x",
            Self::Double => "2.0x",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let cleaned = raw.trim().to_ascii_lowercase();
        let trimmed = cleaned.trim_end_matches('x').trim();
        match trimmed {
            "0" | "0.0" | "off" | "none" | "false" => Some(Self::Off),
            "0.5" | "half" | "relaxed" => Some(Self::Half),
            "1" | "1.0" | "standard" | "normal" => Some(Self::Standard),
            "2" | "2.0" | "double" | "hardcore" => Some(Self::Double),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModsIniConfig {
    pub enabled: bool,
    pub survival_rate: SurvivalRate,
    pub dual_protagonist_freeroam_bootstrap: bool,
    pub starting_archetype: String,
    pub save_slot: u8,
    pub hud_notifications: bool,
    pub hot_reload_interval_ms: u64,
    pub key_open_life_menu: String,
    pub key_quick_eat_drink: String,
    pub key_mechanic_delivery: String,
    pub key_quick_save_sidecar: String,
}

impl Default for ModsIniConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            survival_rate: SurvivalRate::Standard,
            dual_protagonist_freeroam_bootstrap: true,
            starting_archetype: "neon_bouncer".to_string(),
            save_slot: 0,
            hud_notifications: true,
            hot_reload_interval_ms: 1500,
            key_open_life_menu: "F7".to_string(),
            key_quick_eat_drink: "F8".to_string(),
            key_mechanic_delivery: "F9".to_string(),
            key_quick_save_sidecar: "F10".to_string(),
        }
    }
}

impl ModsIniConfig {
    pub fn parse_ini_str(content: &str) -> Self {
        let mut cfg = Self::default();
        let mut in_section = false;

        for raw_line in content.lines() {
            let line = strip_ini_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                let section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                in_section = section == "another_life" || section == "another-life";
                continue;
            }
            if !in_section {
                continue;
            }
            let Some((raw_k, raw_v)) = line.split_once('=') else {
                continue;
            };
            let key = raw_k.trim().to_ascii_lowercase();
            let val = raw_v.trim().trim_matches('"');

            match key.as_str() {
                "enabled" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.enabled = b;
                    }
                }
                "survival_rate" => {
                    if let Some(rate) = SurvivalRate::parse(val) {
                        cfg.survival_rate = rate;
                    }
                }
                "dual_protagonist_freeroam_bootstrap" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.dual_protagonist_freeroam_bootstrap = b;
                    }
                }
                "starting_archetype" => {
                    if matches!(val, "neon_bouncer" | "gellhorn_mechanic" | "street_zero") {
                        cfg.starting_archetype = val.to_string();
                    }
                }
                "save_slot" => {
                    if let Ok(slot) = val.parse::<u8>() {
                        cfg.save_slot = slot.min(7);
                    }
                }
                "hud_notifications" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.hud_notifications = b;
                    }
                }
                "hot_reload_interval_ms" => {
                    if let Ok(ms) = val.parse::<u64>() {
                        cfg.hot_reload_interval_ms = ms.clamp(250, 60_000);
                    }
                }
                "key_open_life_menu" if !val.is_empty() => {
                    cfg.key_open_life_menu = val.to_ascii_uppercase();
                }
                "key_quick_eat_drink" if !val.is_empty() => {
                    cfg.key_quick_eat_drink = val.to_ascii_uppercase();
                }
                "key_mechanic_delivery" if !val.is_empty() => {
                    cfg.key_mechanic_delivery = val.to_ascii_uppercase();
                }
                "key_quick_save_sidecar" if !val.is_empty() => {
                    cfg.key_quick_save_sidecar = val.to_ascii_uppercase();
                }
                _ => {}
            }
        }

        cfg
    }

    pub fn load_from_path(path: &Path) -> Result<Self, std::io::Error> {
        let raw = fs::read_to_string(path)?;
        Ok(Self::parse_ini_str(&raw))
    }
}

/// Lightweight live hot-reload tracker for `mods.ini`.
#[derive(Debug, Clone)]
pub struct ModsIniHotReloader {
    path: PathBuf,
    last_hash: u64,
    current: ModsIniConfig,
}

impl ModsIniHotReloader {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let (current, last_hash) = match fs::read_to_string(&path) {
            Ok(raw) => (ModsIniConfig::parse_ini_str(&raw), fnv1a_64(raw.as_bytes())),
            Err(_) => (ModsIniConfig::default(), 0),
        };
        Self {
            path,
            last_hash,
            current,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn config(&self) -> &ModsIniConfig {
        &self.current
    }

    /// Checks `mods.ini` for content changes and returns `Some(new_config)` if updated.
    pub fn poll_reload(&mut self) -> Option<ModsIniConfig> {
        let raw = fs::read_to_string(&self.path).ok()?;
        let hash = fnv1a_64(raw.as_bytes());
        if hash == self.last_hash {
            return None;
        }
        self.last_hash = hash;
        let parsed = ModsIniConfig::parse_ini_str(&raw);
        if parsed != self.current {
            self.current = parsed.clone();
            Some(parsed)
        } else {
            None
        }
    }
}

fn strip_ini_comment(line: &str) -> &str {
    let mut cut = line.len();
    for (idx, ch) in line.char_indices() {
        if ch == ';' || ch == '#' {
            cut = idx;
            break;
        }
    }
    &line[..cut]
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
