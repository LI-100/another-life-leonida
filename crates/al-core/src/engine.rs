use crate::catalog::{PublicCatalog, Vec3};
use crate::config::ModsIniConfig;
use crate::economy::{EconomyError, MechanicDeliveryTicket, StoredVehicle};
use crate::quest::{ChapterCompletionReceipt, QuestError};
use crate::romance::{RomanceCompletionSummary, RomanceVenue};
use crate::save::SidecarSaveData;
use crate::story_bridge::Protagonist;
use crate::survival::SurvivalModifiers;
use std::path::Path;

/// High-level runtime commands emitted by `AnotherLifeEngine` for the VODKA RAGE9 bridge DLL.
#[derive(Debug, Clone, PartialEq)]
pub enum BridgeCommand {
    FeedToast {
        title: String,
        body: String,
    },
    ModalAlert {
        title: String,
        body: String,
    },
    SyncHudCash {
        total_cash: i64,
    },
    TeleportPlayer {
        coords: Vec3,
    },
    SetMapBlipAndRoute {
        label: String,
        coords: Vec3,
    },
    SpawnDeliveredVehicle {
        model_id: String,
        plate: String,
        coords: Vec3,
    },
    ScreenBlackFade {
        alpha: f32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum EngineError {
    UnknownArchetype(String),
    UnknownJob(String),
    UnknownConsumable(String),
    UnknownPartner(String),
    Economy(EconomyError),
    Quest(QuestError),
    StorySwitch(&'static str),
    SaveIo(String),
}

impl From<EconomyError> for EngineError {
    fn from(e: EconomyError) -> Self {
        Self::Economy(e)
    }
}

impl From<QuestError> for EngineError {
    fn from(e: QuestError) -> Self {
        Self::Quest(e)
    }
}

/// Pure-Rust core gameplay engine for **Leonida: Another Life — Free Public Edition**.
/// 100% deterministic and offline unit-testable without requiring `vodka.exe` in memory.
#[derive(Debug, Clone)]
pub struct AnotherLifeEngine {
    pub catalog: PublicCatalog,
    pub config: ModsIniConfig,
    pub state: SidecarSaveData,
    pending_commands: Vec<BridgeCommand>,
}

impl AnotherLifeEngine {
    /// Creates a new engine instance from the catalog and `mods.ini` configuration,
    /// applying the configured Starter Archetype and Dual-Protagonist Freeroam Bootstrap.
    pub fn new_with_archetype(
        catalog: PublicCatalog,
        config: ModsIniConfig,
        archetype_id: &str,
    ) -> Result<Self, EngineError> {
        let Some(arch) = catalog.find_archetype(archetype_id).cloned() else {
            return Err(EngineError::UnknownArchetype(archetype_id.to_string()));
        };

        let mut state = SidecarSaveData {
            save_slot: config.save_slot,
            archetype_id: arch.id.clone(),
            ..SidecarSaveData::default()
        };
        state.portfolio.cash = arch.starting_cash;
        state.portfolio.bank = arch.starting_bank;

        if let Some(gid) = &arch.starter_garage_id {
            state.portfolio.grant_starter_garage(&catalog, gid);
            if let (Some(model), Some(vname)) =
                (&arch.starter_vehicle_model, &arch.starter_vehicle_name)
            {
                let plate = format!("VICE{}", (arch.starting_cash % 900 + 100));
                let _ = state.portfolio.store_vehicle(
                    gid,
                    StoredVehicle::new(plate, model.clone(), vname.clone()),
                );
            }
        }

        let mut pending_commands = Vec::new();
        if config.dual_protagonist_freeroam_bootstrap {
            state
                .story_bridge
                .bootstrap_dual_protagonist_freeroam(Some(arch.spawn_coords));
            pending_commands.push(BridgeCommand::FeedToast {
                title: "Leonida: Another Life".to_string(),
                body: format!(
                    "Dual-Protagonist Freeroam active (Jason & Lucia unlocked). Archetype: {}",
                    arch.name_en
                ),
            });
        }

        pending_commands.push(BridgeCommand::TeleportPlayer {
            coords: arch.spawn_coords,
        });
        pending_commands.push(BridgeCommand::SyncHudCash {
            total_cash: state.portfolio.cash,
        });

        Ok(Self {
            catalog,
            config,
            state,
            pending_commands,
        })
    }

    pub fn from_loaded_save(
        catalog: PublicCatalog,
        config: ModsIniConfig,
        mut state: SidecarSaveData,
    ) -> Self {
        if config.dual_protagonist_freeroam_bootstrap
            && !state.story_bridge.dual_stage_bootstrapped
        {
            state
                .story_bridge
                .bootstrap_dual_protagonist_freeroam(None);
        }
        Self {
            catalog,
            config,
            state,
            pending_commands: Vec::new(),
        }
    }

    pub fn drain_commands(&mut self) -> Vec<BridgeCommand> {
        std::mem::take(&mut self.pending_commands)
    }

    /// Live-applies an updated `ModsIniConfig` without restarting the game.
    pub fn apply_hot_reloaded_config(&mut self, new_cfg: ModsIniConfig) {
        if new_cfg.dual_protagonist_freeroam_bootstrap
            && !self.state.story_bridge.dual_stage_bootstrapped
        {
            self.state
                .story_bridge
                .bootstrap_dual_protagonist_freeroam(None);
        }
        self.state.save_slot = new_cfg.save_slot;
        let rate_str = new_cfg.survival_rate.as_label();
        let notify = new_cfg.hud_notifications;
        self.config = new_cfg;

        if notify {
            self.pending_commands.push(BridgeCommand::FeedToast {
                title: "Another Life Hot-Reload".to_string(),
                body: format!(
                    "mods.ini reloaded (enabled={}, survival_rate={})",
                    self.config.enabled, rate_str
                ),
            });
        }
    }

    pub fn absolute_game_hours(&self) -> f64 {
        (f64::from(self.state.in_game_day.saturating_sub(1)) * 24.0)
            + f64::from(self.state.hour_of_day)
    }

    pub fn has_archetype_perk(&self, perk: &str) -> bool {
        self.catalog
            .find_archetype(&self.state.archetype_id)
            .map(|a| a.perks.iter().any(|p| p == perk))
            .unwrap_or(false)
    }

    /// Advances the world simulation clock and 3-dimension survival needs.
    /// Runs continuously alongside Rockstar's main story (no Story-Yield suspension).
    pub fn advance_game_hours(&mut self, hours: f32) {
        if !self.config.enabled || hours <= 0.0 {
            return;
        }
        let decay_scale = if self.has_archetype_perk("street_resilience_decay_minus_10pct") {
            0.90
        } else {
            1.0
        };
        self.state
            .survival
            .tick_hours(hours, self.config.survival_rate, decay_scale);
        self.advance_clock_only(hours);
    }

    fn advance_clock_only(&mut self, hours: f32) {
        let mut total_hr = self.state.hour_of_day + hours;
        while total_hr >= 24.0 {
            total_hr -= 24.0;
            self.state.in_game_day = self.state.in_game_day.saturating_add(1);
        }
        self.state.hour_of_day = total_hr;

        // Weekly passive rent payout every 7 in-game days
        while self
            .state
            .in_game_day
            .saturating_sub(self.state.portfolio.last_weekly_rent_payout_day)
            >= 7
        {
            self.state.portfolio.last_weekly_rent_payout_day += 7;
            let rent = self
                .state
                .portfolio
                .collect_weekly_rental_income(&self.catalog);
            if rent > 0 && self.config.hud_notifications {
                self.pending_commands.push(BridgeCommand::FeedToast {
                    title: "Weekly Tenant Rent Deposited".to_string(),
                    body: format!("+${rent} passive rental yield added to bank account."),
                });
            }
        }
    }

    pub fn survival_modifiers(&self) -> SurvivalModifiers {
        self.state.survival.active_modifiers()
    }

    pub fn switch_protagonist(&mut self, target: Protagonist) -> Result<Protagonist, EngineError> {
        let switched = self
            .state
            .story_bridge
            .switch_protagonist(target)
            .map_err(EngineError::StorySwitch)?;
        if self.config.hud_notifications {
            self.pending_commands.push(BridgeCommand::FeedToast {
                title: "Protagonist Synced".to_string(),
                body: format!(
                    "Active protagonist: {} (shared safehouses & garages ready)",
                    switched.display_name()
                ),
            });
        }
        Ok(switched)
    }

    pub fn buy_and_consume(&mut self, consumable_id: &str) -> Result<(), EngineError> {
        let Some(item) = self.catalog.find_consumable(consumable_id).cloned() else {
            return Err(EngineError::UnknownConsumable(consumable_id.to_string()));
        };
        self.state.portfolio.spend_funds(item.price)?;
        self.state.survival.consume(&item);
        self.pending_commands.push(BridgeCommand::SyncHudCash {
            total_cash: self.state.portfolio.cash,
        });
        Ok(())
    }

    pub fn work_legal_job_shift(&mut self, job_id: &str) -> Result<i64, EngineError> {
        let Some(job) = self.catalog.find_job(job_id).cloned() else {
            return Err(EngineError::UnknownJob(job_id.to_string()));
        };

        let mut pay = job.base_pay;
        if job.id == "club_bouncer"
            && self.has_archetype_perk("nightclub_shift_bonus_10pct")
        {
            pay = (pay * 110) / 100;
        } else if job.id == "leonida_tow"
            && self.has_archetype_perk("tow_shift_bonus_15pct")
        {
            pay = (pay * 115) / 100;
        }

        self.state.survival.apply_shift_cost(
            job.hunger_cost,
            job.thirst_cost,
            job.fatigue_cost,
            self.config.survival_rate,
        );
        self.advance_clock_only(job.shift_hours);
        self.state.portfolio.cash = self.state.portfolio.cash.saturating_add(pay);
        self.state.portfolio.reputation = self
            .state
            .portfolio
            .reputation
            .saturating_add(job.reputation_gain);
        self.state.shifts_completed = self.state.shifts_completed.saturating_add(1);

        self.pending_commands.push(BridgeCommand::SyncHudCash {
            total_cash: self.state.portfolio.cash,
        });
        if self.config.hud_notifications {
            self.pending_commands.push(BridgeCommand::FeedToast {
                title: job.name_en,
                body: format!("Shift complete: +${pay} cash, +{} rep.", job.reputation_gain),
            });
        }
        Ok(pay)
    }

    pub fn purchase_property(&mut self, property_id: &str) -> Result<(), EngineError> {
        self.state
            .portfolio
            .buy_property(&self.catalog, property_id)?;
        self.pending_commands.push(BridgeCommand::SyncHudCash {
            total_cash: self.state.portfolio.cash,
        });
        Ok(())
    }

    pub fn set_property_rented_out(
        &mut self,
        property_id: &str,
        rent_out: bool,
    ) -> Result<(), EngineError> {
        self.state
            .portfolio
            .set_property_rental(property_id, rent_out)?;
        Ok(())
    }

    pub fn sleep_at_owned_safehouse(
        &mut self,
        property_id: &str,
        hours: f32,
    ) -> Result<(), EngineError> {
        let Some(owned) = self.state.portfolio.properties.get(property_id) else {
            return Err(EngineError::Economy(EconomyError::NotOwnedProperty(
                property_id.to_string(),
            )));
        };
        if owned.rented_out_to_tenant {
            return Err(EngineError::Economy(
                EconomyError::CannotRentOutPrimarySafehouse(property_id.to_string()),
            ));
        }
        let clamped = hours.clamp(1.0, 12.0);
        self.state.survival.sleep_at_safehouse(clamped);
        self.advance_clock_only(clamped);
        Ok(())
    }

    pub fn purchase_garage(&mut self, garage_id: &str) -> Result<(), EngineError> {
        self.state.portfolio.buy_garage(&self.catalog, garage_id)?;
        self.pending_commands.push(BridgeCommand::SyncHudCash {
            total_cash: self.state.portfolio.cash,
        });
        Ok(())
    }

    pub fn call_mechanic_roadside_delivery(
        &mut self,
        plate: &str,
        player_coords: Vec3,
    ) -> Result<MechanicDeliveryTicket, EngineError> {
        let abs_hr = self.absolute_game_hours();
        let free_perk = self.has_archetype_perk("free_mechanic_delivery");
        let ticket = self.state.portfolio.request_mechanic_delivery(
            plate,
            player_coords,
            abs_hr,
            free_perk,
        )?;
        self.pending_commands
            .push(BridgeCommand::SpawnDeliveredVehicle {
                model_id: ticket.vehicle.model_id.clone(),
                plate: ticket.vehicle.plate.clone(),
                coords: ticket.dropoff_coords,
            });
        self.pending_commands.push(BridgeCommand::SyncHudCash {
            total_cash: self.state.portfolio.cash,
        });
        Ok(ticket)
    }

    /// Triggers the Free Public Edition Fade-to-Black Romance Cutscene Transition
    /// (`FadingOut` -> `+2h`/`+7h` clock advance + ambient rest -> `FadingIn`),
    /// restoring survival parameters (`fatigue = 0.0`, `hunger >= 85`, `thirst >= 85`,
    /// well-rested stamina/health buff) and `+15` companion affinity.
    pub fn trigger_fade_to_black_romance(
        &mut self,
        partner_id: &str,
        venue: RomanceVenue,
    ) -> Result<RomanceCompletionSummary, EngineError> {
        let Some(partner) = self.catalog.find_partner(partner_id).cloned() else {
            return Err(EngineError::UnknownPartner(partner_id.to_string()));
        };
        if let RomanceVenue::SafehouseOvernight { ref property_id } = venue {
            if !self.state.portfolio.properties.contains_key(property_id) {
                return Err(EngineError::Economy(EconomyError::NotOwnedProperty(
                    property_id.clone(),
                )));
            }
        }

        self.pending_commands
            .push(BridgeCommand::ScreenBlackFade { alpha: 1.0 });
        let summary = self.state.romance.execute_full_transition(
            partner.id.clone(),
            venue,
            &mut self.state.survival,
        );
        self.advance_clock_only(summary.hours_advanced);
        self.pending_commands
            .push(BridgeCommand::ScreenBlackFade { alpha: 0.0 });

        if self.config.hud_notifications {
            self.pending_commands.push(BridgeCommand::FeedToast {
                title: format!("Time Spent with {}", partner.name_en),
                body: format!(
                    "Well-rested (+{:.0}h). Fatigue cleared, Affinity now {}/100.",
                    summary.hours_advanced, summary.new_affinity
                ),
            });
        }
        Ok(summary)
    }

    pub fn start_neon_crown_chapter(&mut self, chapter_num: u8) -> Result<(), EngineError> {
        let ch = self
            .state
            .neon_crown
            .start_chapter(&self.catalog, chapter_num)?
            .clone();
        self.pending_commands
            .push(BridgeCommand::SetMapBlipAndRoute {
                label: ch.title_en.clone(),
                coords: ch.start_coords,
            });
        if self.config.hud_notifications {
            self.pending_commands.push(BridgeCommand::ModalAlert {
                title: ch.title_en,
                body: ch.briefing_en,
            });
        }
        Ok(())
    }

    pub fn advance_neon_crown_stage(&mut self) -> Result<bool, EngineError> {
        let ready_for_choice = self.state.neon_crown.advance_stage(&self.catalog)?;
        if let Some(coords) = self
            .state
            .neon_crown
            .current_objective_coords(&self.catalog)
        {
            self.pending_commands
                .push(BridgeCommand::SetMapBlipAndRoute {
                    label: "Neon Crown Objective".to_string(),
                    coords,
                });
        }
        Ok(ready_for_choice)
    }

    pub fn finish_neon_crown_chapter(
        &mut self,
        choice_id: &str,
    ) -> Result<ChapterCompletionReceipt, EngineError> {
        let receipt = self
            .state
            .neon_crown
            .complete_chapter_with_choice(&self.catalog, choice_id)?;
        self.state.portfolio.cash = self
            .state
            .portfolio
            .cash
            .saturating_add(receipt.total_cash_awarded);
        self.state.portfolio.reputation = self
            .state
            .portfolio
            .reputation
            .saturating_add(receipt.total_reputation_awarded);
        self.pending_commands.push(BridgeCommand::SyncHudCash {
            total_cash: self.state.portfolio.cash,
        });
        if receipt.act1_finale_completed && self.config.hud_notifications {
            self.pending_commands.push(BridgeCommand::ModalAlert {
                title: "The Neon Crown — Act 1 Complete".to_string(),
                body: "You now hold a foothold on Ocean Drive! Acts 2–6 continue in Leonida: Another Life — Enhanced VIP Edition.".to_string(),
            });
        }
        Ok(receipt)
    }

    pub fn save_sidecar(&self, base_dir: &Path) -> Result<std::path::PathBuf, EngineError> {
        let path = SidecarSaveData::resolve_path(base_dir, self.state.save_slot);
        self.state
            .save_atomic(&path)
            .map_err(|e| EngineError::SaveIo(e.to_string()))?;
        Ok(path)
    }
}
