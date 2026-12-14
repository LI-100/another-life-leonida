use crate::catalog::ConsumableItem;
use crate::config::SurvivalRate;
use serde::{Deserialize, Serialize};

/// 3-Dimension Survival Needs (`Hunger`, `Thirst`, `Fatigue` ONLY).
///
/// Design invariant:
/// - `hunger`: `0.0..=100.0` (`100.0` = satiated; decays toward `0.0` over game hours).
/// - `thirst`: `0.0..=100.0` (`100.0` = hydrated; decays slightly faster in Leonida's climate).
/// - `fatigue`: `0.0..=100.0` (`0.0` = fully rested; accumulates toward `100.0` while awake).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurvivalNeeds {
    pub hunger: f32,
    pub thirst: f32,
    pub fatigue: f32,
    pub well_rested_buff_hours_remaining: f32,
}

impl Default for SurvivalNeeds {
    fn default() -> Self {
        Self {
            hunger: 92.0,
            thirst: 95.0,
            fatigue: 8.0,
            well_rested_buff_hours_remaining: 6.0,
        }
    }
}

/// Organic gameplay modifiers derived from the 3 survival dimensions.
/// These buffs actively assist Rockstar's main story combat & exploration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurvivalModifiers {
    pub well_fed_health_bonus: bool,
    pub hydrated_stamina_regen_bonus: bool,
    pub well_rested_focus_bonus: bool,
    pub hungry_warning: bool,
    pub dehydrated_warning: bool,
    pub drowsy_warning: bool,
}

impl SurvivalNeeds {
    /// Base hourly rates at `1.0x` standard survival pacing:
    /// - Hunger decays ~3.4 pts/game-hour (~29 hours from full to empty).
    /// - Thirst decays ~4.6 pts/game-hour (~21.5 hours from full to empty).
    /// - Fatigue rises ~4.0 pts/game-hour (~25 waking hours to full exhaustion).
    const BASE_HUNGER_DECAY_PER_HOUR: f32 = 3.4;
    const BASE_THIRST_DECAY_PER_HOUR: f32 = 4.6;
    const BASE_FATIGUE_GAIN_PER_HOUR: f32 = 4.0;

    pub fn new(hunger: f32, thirst: f32, fatigue: f32) -> Self {
        let mut s = Self {
            hunger,
            thirst,
            fatigue,
            well_rested_buff_hours_remaining: 0.0,
        };
        s.clamp_all();
        s
    }

    pub fn clamp_all(&mut self) {
        self.hunger = self.hunger.clamp(0.0, 100.0);
        self.thirst = self.thirst.clamp(0.0, 100.0);
        self.fatigue = self.fatigue.clamp(0.0, 100.0);
        self.well_rested_buff_hours_remaining =
            self.well_rested_buff_hours_remaining.max(0.0);
    }

    /// Advances the 3 survival dimensions over `game_hours` using the configured `SurvivalRate`
    /// and any archetype perk resilience factor (e.g. `0.9` for `-10%` decay).
    pub fn tick_hours(&mut self, game_hours: f32, rate: SurvivalRate, decay_scale: f32) {
        if game_hours <= 0.0 {
            return;
        }
        self.well_rested_buff_hours_remaining =
            (self.well_rested_buff_hours_remaining - game_hours).max(0.0);

        let mult = rate.multiplier() * decay_scale.max(0.0);
        if mult <= 0.0 {
            return;
        }

        self.hunger -= Self::BASE_HUNGER_DECAY_PER_HOUR * game_hours * mult;
        self.thirst -= Self::BASE_THIRST_DECAY_PER_HOUR * game_hours * mult;
        self.fatigue += Self::BASE_FATIGUE_GAIN_PER_HOUR * game_hours * mult;
        self.clamp_all();
    }

    /// Applies direct exertion costs from completing a legal daily shift.
    pub fn apply_shift_cost(
        &mut self,
        hunger_cost: f32,
        thirst_cost: f32,
        fatigue_cost: f32,
        rate: SurvivalRate,
    ) {
        let mult = rate.multiplier();
        self.hunger -= hunger_cost.max(0.0) * mult;
        self.thirst -= thirst_cost.max(0.0) * mult;
        self.fatigue += fatigue_cost.max(0.0) * mult;
        self.clamp_all();
    }

    /// Consumes a food or beverage item.
    pub fn consume(&mut self, item: &ConsumableItem) {
        self.hunger += item.hunger_restore;
        self.thirst += item.thirst_restore;
        self.fatigue -= item.fatigue_relief;
        self.clamp_all();
    }

    /// Sleeps at an owned residential safehouse bed.
    pub fn sleep_at_safehouse(&mut self, sleep_hours: f32) {
        let hours = sleep_hours.clamp(1.0, 12.0);
        if hours >= 6.0 {
            self.fatigue = 0.0;
            self.well_rested_buff_hours_remaining = 12.0;
        } else {
            self.fatigue -= hours * 16.0;
            self.well_rested_buff_hours_remaining =
                self.well_rested_buff_hours_remaining.max(hours);
        }
        // Gentle overnight metabolic appetite while asleep
        self.hunger -= hours * 1.2;
        self.thirst -= hours * 1.5;
        self.clamp_all();
    }

    /// Applies the post-cutscene recovery guaranteed by Free Public fade-to-black romance rest.
    pub fn apply_romance_rest_recovery(&mut self) {
        self.fatigue = 0.0;
        self.hunger = self.hunger.max(85.0);
        self.thirst = self.thirst.max(85.0);
        self.well_rested_buff_hours_remaining = 12.0;
        self.clamp_all();
    }

    pub fn active_modifiers(&self) -> SurvivalModifiers {
        SurvivalModifiers {
            well_fed_health_bonus: self.hunger >= 75.0,
            hydrated_stamina_regen_bonus: self.thirst >= 75.0,
            well_rested_focus_bonus: self.fatigue <= 25.0
                || self.well_rested_buff_hours_remaining > 0.0,
            hungry_warning: self.hunger <= 20.0,
            dehydrated_warning: self.thirst <= 20.0,
            drowsy_warning: self.fatigue >= 80.0,
        }
    }
}
