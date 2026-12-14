use crate::survival::SurvivalNeeds;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PARTNER_AFFINITY_GAIN_PER_REST: i32 = 15;
pub const DEFAULT_FADE_OUT_MS: u32 = 1200;
pub const DEFAULT_FADE_IN_MS: u32 = 1200;

/// Venue where a companion rest / date evening concludes in the Free Public Edition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RomanceVenue {
    /// Overnight stay at an owned safehouse (`+7h` game clock advance).
    SafehouseOvernight { property_id: String },
    /// Late-night scenic date in a parked vehicle (`+2h` game clock advance).
    ParkedCarDate { vehicle_plate: String },
}

impl RomanceVenue {
    pub fn clock_advance_hours(&self) -> f32 {
        match self {
            Self::SafehouseOvernight { .. } => 7.0,
            Self::ParkedCarDate { .. } => 2.0,
        }
    }

    pub fn ambient_transition_cue(&self) -> &'static str {
        match self {
            Self::SafehouseOvernight { .. } => "ambient_vice_night_breeze_safehouse_rest",
            Self::ParkedCarDate { .. } => "ambient_ocean_drive_radio_fade_rest",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RomanceCompletionSummary {
    pub partner_id: String,
    pub hours_advanced: f32,
    pub new_affinity: i32,
    pub fatigue_after: f32,
    pub hunger_after: f32,
    pub thirst_after: f32,
    pub well_rested_buff_granted: bool,
}

/// Fade-to-Black Cutscene State Machine for Free Public Edition companion rest.
///
/// Sequence:
/// `FadingOut` -> `ClockAdvanceAndAmbientRest` -> `FadingIn` -> `Completed`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CutsceneFadeState {
    Idle,
    FadingOut {
        partner_id: String,
        venue: RomanceVenue,
        elapsed_ms: u32,
        duration_ms: u32,
    },
    ClockAdvanceAndAmbientRest {
        partner_id: String,
        venue: RomanceVenue,
        hours_advanced: f32,
        ambient_cue: String,
    },
    FadingIn {
        partner_id: String,
        venue: RomanceVenue,
        hours_advanced: f32,
        elapsed_ms: u32,
        duration_ms: u32,
    },
    Completed(RomanceCompletionSummary),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CutsceneFadeTransition {
    pub state: CutsceneFadeState,
    pub partner_affinities: BTreeMap<String, i32>,
}

impl Default for CutsceneFadeTransition {
    fn default() -> Self {
        Self {
            state: CutsceneFadeState::Idle,
            partner_affinities: BTreeMap::new(),
        }
    }
}

impl CutsceneFadeTransition {
    pub fn affinity_for(&self, partner_id: &str) -> i32 {
        self.partner_affinities
            .get(partner_id)
            .copied()
            .unwrap_or(20)
    }

    /// Initiates a clean fade-to-black rest transition with a companion.
    pub fn begin_interaction(&mut self, partner_id: impl Into<String>, venue: RomanceVenue) {
        let partner_id = partner_id.into();
        self.partner_affinities
            .entry(partner_id.clone())
            .or_insert(20);
        self.state = CutsceneFadeState::FadingOut {
            partner_id,
            venue,
            elapsed_ms: 0,
            duration_ms: DEFAULT_FADE_OUT_MS,
        };
    }

    /// Returns screen fade alpha in `0.0..=1.0` (`1.0` = solid black screen).
    pub fn screen_black_alpha(&self) -> f32 {
        match &self.state {
            CutsceneFadeState::Idle | CutsceneFadeState::Completed(_) => 0.0,
            CutsceneFadeState::FadingOut {
                elapsed_ms,
                duration_ms,
                ..
            } => (*elapsed_ms as f32 / (*duration_ms).max(1) as f32).clamp(0.0, 1.0),
            CutsceneFadeState::ClockAdvanceAndAmbientRest { .. } => 1.0,
            CutsceneFadeState::FadingIn {
                elapsed_ms,
                duration_ms,
                ..
            } => (1.0 - (*elapsed_ms as f32 / (*duration_ms).max(1) as f32)).clamp(0.0, 1.0),
        }
    }

    /// Advances the fade-to-black state machine by `dt_ms`.
    /// When reaching completion, applies clock advance, parameter recovery, and `+15` affinity.
    pub fn step(
        &mut self,
        dt_ms: u32,
        needs: &mut SurvivalNeeds,
    ) -> Option<RomanceCompletionSummary> {
        match self.state.clone() {
            CutsceneFadeState::Idle | CutsceneFadeState::Completed(_) => None,
            CutsceneFadeState::FadingOut {
                partner_id,
                venue,
                elapsed_ms,
                duration_ms,
            } => {
                let next_ms = elapsed_ms.saturating_add(dt_ms);
                if next_ms >= duration_ms {
                    let hours_advanced = venue.clock_advance_hours();
                    let ambient_cue = venue.ambient_transition_cue().to_string();
                    self.state = CutsceneFadeState::ClockAdvanceAndAmbientRest {
                        partner_id,
                        venue,
                        hours_advanced,
                        ambient_cue,
                    };
                } else {
                    self.state = CutsceneFadeState::FadingOut {
                        partner_id,
                        venue,
                        elapsed_ms: next_ms,
                        duration_ms,
                    };
                }
                None
            }
            CutsceneFadeState::ClockAdvanceAndAmbientRest {
                partner_id,
                venue,
                hours_advanced,
                ..
            } => {
                self.state = CutsceneFadeState::FadingIn {
                    partner_id,
                    venue,
                    hours_advanced,
                    elapsed_ms: 0,
                    duration_ms: DEFAULT_FADE_IN_MS,
                };
                None
            }
            CutsceneFadeState::FadingIn {
                partner_id,
                venue,
                hours_advanced,
                elapsed_ms,
                duration_ms,
            } => {
                let next_ms = elapsed_ms.saturating_add(dt_ms);
                if next_ms >= duration_ms {
                    needs.apply_romance_rest_recovery();
                    let prev_aff = self.affinity_for(&partner_id);
                    let new_affinity = (prev_aff + PARTNER_AFFINITY_GAIN_PER_REST).min(100);
                    self.partner_affinities
                        .insert(partner_id.clone(), new_affinity);

                    let summary = RomanceCompletionSummary {
                        partner_id,
                        hours_advanced,
                        new_affinity,
                        fatigue_after: needs.fatigue,
                        hunger_after: needs.hunger,
                        thirst_after: needs.thirst,
                        well_rested_buff_granted: needs.well_rested_buff_hours_remaining > 0.0,
                    };
                    self.state = CutsceneFadeState::Completed(summary.clone());
                    Some(summary)
                } else {
                    self.state = CutsceneFadeState::FadingIn {
                        partner_id,
                        venue,
                        hours_advanced,
                        elapsed_ms: next_ms,
                        duration_ms,
                    };
                    None
                }
            }
        }
    }

    /// Convenience helper to execute the entire fade-out -> clock-advance -> fade-in cycle.
    pub fn execute_full_transition(
        &mut self,
        partner_id: impl Into<String>,
        venue: RomanceVenue,
        needs: &mut SurvivalNeeds,
    ) -> RomanceCompletionSummary {
        self.begin_interaction(partner_id, venue);
        // Step 1: Complete fade-out
        let _ = self.step(DEFAULT_FADE_OUT_MS, needs);
        // Step 2: Process clock advance & ambient rest transition
        let _ = self.step(250, needs);
        // Step 3: Complete fade-in and finalize parameter recovery
        self.step(DEFAULT_FADE_IN_MS, needs)
            .expect("full fade-to-black transition must complete")
    }

    pub fn reset_to_idle(&mut self) {
        self.state = CutsceneFadeState::Idle;
    }
}
