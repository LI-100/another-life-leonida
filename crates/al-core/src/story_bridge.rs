use crate::catalog::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Protagonist {
    Jason,
    Lucia,
}

impl Default for Protagonist {
    fn default() -> Self {
        Self::Lucia
    }
}

impl Protagonist {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Jason => "Jason",
            Self::Lucia => "Lucia",
        }
    }

    pub fn partner(self) -> Self {
        match self {
            Self::Jason => Self::Lucia,
            Self::Lucia => Self::Jason,
        }
    }
}

/// Seamless Main-Story Enhancement & Dual-Protagonist Freeroam Stage Bootstrap.
///
/// Architectural principle:
/// Another Life NEVER pauses, splits, or yields during Rockstar's main story missions.
/// Food/sleep buffs, owned safehouses, persistent garage cars, Mechanic delivery,
/// and legal job / side-story earnings operate continuously alongside main story play.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MainStoryBridgeState {
    pub active_protagonist: Protagonist,
    pub jason_unlocked: bool,
    pub lucia_unlocked: bool,
    pub ankle_monitor_restriction_cleared: bool,
    pub leonida_freeroam_unlocked: bool,
    pub main_story_playable_intact: bool,
    pub dual_stage_bootstrapped: bool,
    pub freeroam_hub_coords: Vec3,
}

impl Default for MainStoryBridgeState {
    fn default() -> Self {
        Self {
            active_protagonist: Protagonist::Lucia,
            jason_unlocked: false,
            lucia_unlocked: true,
            ankle_monitor_restriction_cleared: false,
            leonida_freeroam_unlocked: false,
            main_story_playable_intact: true,
            dual_stage_bootstrapped: false,
            freeroam_hub_coords: [612.0, -1042.5, 19.5],
        }
    }
}

impl MainStoryBridgeState {
    /// Another Life is ALWAYS active as an organic world enhancement — even while a
    /// Rockstar main-story mission is active on the progression manager.
    pub const fn is_active_during_main_story(&self) -> bool {
        true
    }

    /// Bootstraps the player directly into the stage where BOTH Jason and Lucia are
    /// unlocked and switchable across Vice City & Leonida freeroam, while keeping 100%
    /// of Rockstar's main story quests playable and uncorrupted.
    pub fn bootstrap_dual_protagonist_freeroam(&mut self, hub_coords: Option<Vec3>) {
        self.jason_unlocked = true;
        self.lucia_unlocked = true;
        self.ankle_monitor_restriction_cleared = true;
        self.leonida_freeroam_unlocked = true;
        self.main_story_playable_intact = true;
        self.dual_stage_bootstrapped = true;
        if let Some(coords) = hub_coords {
            self.freeroam_hub_coords = coords;
        }
    }

    pub fn can_switch_protagonist(&self) -> bool {
        self.jason_unlocked && self.lucia_unlocked
    }

    pub fn switch_protagonist(&mut self, target: Protagonist) -> Result<Protagonist, &'static str> {
        match target {
            Protagonist::Jason if !self.jason_unlocked => {
                Err("Jason is not yet unlocked; enable dual_protagonist_freeroam_bootstrap")
            }
            Protagonist::Lucia if !self.lucia_unlocked => {
                Err("Lucia is not yet unlocked; enable dual_protagonist_freeroam_bootstrap")
            }
            _ => {
                self.active_protagonist = target;
                Ok(self.active_protagonist)
            }
        }
    }
}
