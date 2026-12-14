//! # `al-core` — Leonida: Another Life (Free Public Edition) Core Engine
//!
//! Pure-Rust, 100% offline-testable gameplay state machine for GTA VI `v1.0.2.1` on **VODKA**:
//! - **3-Dimension Survival**: `Hunger`, `Thirst`, and `Fatigue` with `0x`/`0.5x`/`1.0x`/`2.0x` rates.
//! - **Seamless Main-Story Enhancement**: Runs continuously alongside Rockstar's main story
//!   and includes the **Dual-Protagonist (Jason & Lucia) Freeroam Stage Bootstrap**.
//! - **Free Public Edition Gating**:
//!   - Fade-to-Black Romance Cutscene Transition (`CutsceneFadeTransition`) + parameter recovery.
//!   - 3 Starter Archetypes, 3 Legal Daily Jobs, up to 6 Residential Properties (max 2 rented out),
//!     4 Small/Medium (`2-car` & `6-car`) Garages with Mechanic roadside delivery, and Act 1
//!     (Chapters 1–2) of *The Neon Crown (霓虹王冠)*.
//! - **Non-Invasive JSON Sidecar Persistence**: `data/another_life/another_life_public_save.json`.

pub mod catalog;
pub mod config;
pub mod economy;
pub mod engine;
pub mod quest;
pub mod romance;
pub mod save;
pub mod story_bridge;
pub mod survival;

pub use catalog::PublicCatalog;
pub use config::{ModsIniConfig, ModsIniHotReloader, SurvivalRate};
pub use engine::{AnotherLifeEngine, BridgeCommand, EngineError};
pub use romance::{CutsceneFadeState, CutsceneFadeTransition, RomanceVenue};
pub use save::SidecarSaveData;
pub use story_bridge::{MainStoryBridgeState, Protagonist};
pub use survival::{SurvivalModifiers, SurvivalNeeds};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{
        MAX_PUBLIC_ARCHETYPES, MAX_PUBLIC_GARAGES, MAX_PUBLIC_JOBS, MAX_PUBLIC_PROPERTIES,
        MAX_PUBLIC_STORY_CHAPTERS, MAX_RENTED_OUT_PROPERTIES,
    };
    use crate::economy::{EconomyError, StoredVehicle};
    use crate::quest::QuestError;
    use std::fs;

    #[test]
    fn public_catalog_deserializes_and_enforces_free_tier_caps() {
        let catalog = PublicCatalog::embedded().expect("embedded public catalog must be valid");
        assert_eq!(catalog.edition, "public_free");
        assert_eq!(catalog.target_game_version, "1.0.2.1");
        assert_eq!(catalog.archetypes.len(), MAX_PUBLIC_ARCHETYPES);
        assert_eq!(catalog.jobs.len(), MAX_PUBLIC_JOBS);
        assert!(catalog.jobs.iter().all(|j| j.legal));
        assert_eq!(catalog.properties.len(), MAX_PUBLIC_PROPERTIES);
        assert_eq!(catalog.garages.len(), MAX_PUBLIC_GARAGES);
        assert_eq!(
            catalog.neon_crown_act1_chapters.len(),
            MAX_PUBLIC_STORY_CHAPTERS
        );
    }

    #[test]
    fn survival_has_only_three_dimensions_and_honors_all_rates() {
        let serialized = serde_json::to_value(SurvivalNeeds::default()).unwrap();
        let obj = serialized.as_object().unwrap();
        assert!(obj.contains_key("hunger"));
        assert!(obj.contains_key("thirst"));
        assert!(obj.contains_key("fatigue"));
        assert_eq!(
            obj.len(),
            4,
            "SurvivalNeeds must only contain hunger, thirst, fatigue, and well_rested_buff_hours_remaining"
        );

        // 0x rate pauses decay completely
        let mut paused = SurvivalNeeds::new(80.0, 80.0, 10.0);
        paused.tick_hours(5.0, SurvivalRate::Off, 1.0);
        assert_eq!(paused.hunger, 80.0);
        assert_eq!(paused.thirst, 80.0);
        assert_eq!(paused.fatigue, 10.0);

        // 0.5x vs 1.0x vs 2.0x scaling
        let mut half = SurvivalNeeds::new(90.0, 90.0, 0.0);
        let mut std_rate = SurvivalNeeds::new(90.0, 90.0, 0.0);
        let mut double = SurvivalNeeds::new(90.0, 90.0, 0.0);
        half.tick_hours(2.0, SurvivalRate::Half, 1.0);
        std_rate.tick_hours(2.0, SurvivalRate::Standard, 1.0);
        double.tick_hours(2.0, SurvivalRate::Double, 1.0);

        assert!(half.hunger > std_rate.hunger && std_rate.hunger > double.hunger);
        assert!(half.thirst > std_rate.thirst && std_rate.thirst > double.thirst);
        assert!(half.fatigue < std_rate.fatigue && std_rate.fatigue < double.fatigue);
    }

    #[test]
    fn seamless_main_story_enhancement_and_dual_protagonist_bootstrap() {
        let catalog = PublicCatalog::embedded().unwrap();
        let cfg = ModsIniConfig {
            dual_protagonist_freeroam_bootstrap: true,
            ..ModsIniConfig::default()
        };
        let mut engine =
            AnotherLifeEngine::new_with_archetype(catalog, cfg, "neon_bouncer").unwrap();

        // Always active alongside Rockstar's main story
        assert!(engine.state.story_bridge.is_active_during_main_story());
        assert!(engine.state.story_bridge.dual_stage_bootstrapped);
        assert!(engine.state.story_bridge.jason_unlocked);
        assert!(engine.state.story_bridge.lucia_unlocked);
        assert!(engine.state.story_bridge.main_story_playable_intact);

        // Can seamlessly switch between Lucia and Jason
        assert_eq!(
            engine.switch_protagonist(Protagonist::Jason).unwrap(),
            Protagonist::Jason
        );
        assert_eq!(
            engine.switch_protagonist(Protagonist::Lucia).unwrap(),
            Protagonist::Lucia
        );
    }

    #[test]
    fn fade_to_black_romance_cutscene_advances_clock_and_restores_parameters() {
        let catalog = PublicCatalog::embedded().unwrap();
        let cfg = ModsIniConfig::default();
        let mut engine =
            AnotherLifeEngine::new_with_archetype(catalog, cfg, "street_zero").unwrap();

        // Give funds to buy starter motel for overnight test, and drain needs first
        engine.state.portfolio.cash = 50_000;
        engine.purchase_property("prop_south_vice_motel").unwrap();
        engine.state.survival = SurvivalNeeds::new(30.0, 25.0, 78.0);
        let start_hour = engine.state.hour_of_day;

        // 1) Safehouse overnight (+7h)
        let overnight = engine
            .trigger_fade_to_black_romance(
                "partner_valeria_dj",
                RomanceVenue::SafehouseOvernight {
                    property_id: "prop_south_vice_motel".to_string(),
                },
            )
            .unwrap();
        assert_eq!(overnight.hours_advanced, 7.0);
        assert_eq!(engine.state.survival.fatigue, 0.0);
        assert!(engine.state.survival.hunger >= 85.0);
        assert!(engine.state.survival.thirst >= 85.0);
        assert!(overnight.well_rested_buff_granted);
        assert_eq!(overnight.new_affinity, 35); // 20 base + 15
        assert!((engine.state.hour_of_day - (start_hour + 7.0)).abs() < 0.01);

        // 2) Parked car date (+2h)
        engine.state.survival = SurvivalNeeds::new(40.0, 40.0, 50.0);
        let car_date = engine
            .trigger_fade_to_black_romance(
                "partner_valeria_dj",
                RomanceVenue::ParkedCarDate {
                    vehicle_plate: "OCEAN88".to_string(),
                },
            )
            .unwrap();
        assert_eq!(car_date.hours_advanced, 2.0);
        assert_eq!(engine.state.survival.fatigue, 0.0);
        assert!(engine.state.survival.hunger >= 85.0);
        assert!(engine.state.survival.thirst >= 85.0);
        assert_eq!(car_date.new_affinity, 50); // 35 + 15
    }

    #[test]
    fn rental_cap_max_two_properties_and_weekly_rent_payout() {
        let catalog = PublicCatalog::embedded().unwrap();
        let mut engine = AnotherLifeEngine::new_with_archetype(
            catalog,
            ModsIniConfig::default(),
            "neon_bouncer",
        )
        .unwrap();
        engine.state.portfolio.cash = 250_000;

        engine.purchase_property("prop_south_vice_motel").unwrap();
        engine
            .purchase_property("prop_gellhorn_port_studio")
            .unwrap();
        engine.purchase_property("prop_ambrosia_bungalow").unwrap();
        engine.purchase_property("prop_little_cuba_duplex").unwrap();

        // Rent out 2 properties (allowed)
        engine
            .set_property_rented_out("prop_gellhorn_port_studio", true)
            .unwrap();
        engine
            .set_property_rented_out("prop_ambrosia_bungalow", true)
            .unwrap();
        assert_eq!(
            engine.state.portfolio.rented_out_count(),
            MAX_RENTED_OUT_PROPERTIES
        );

        // 3rd rental must fail with PublicRentalCapReached { max: 2 }
        let err = engine
            .set_property_rented_out("prop_little_cuba_duplex", true)
            .unwrap_err();
        assert_eq!(
            err,
            EngineError::Economy(EconomyError::PublicRentalCapReached {
                max: MAX_RENTED_OUT_PROPERTIES
            })
        );

        // Advance 7 in-game days (168 hours) and verify passive rental income deposit (980 + 1250 = 2230)
        let bank_before = engine.state.portfolio.bank;
        engine.advance_game_hours(24.0 * 7.0);
        assert_eq!(engine.state.portfolio.bank - bank_before, 980 + 1250);
    }

    #[test]
    fn garages_persistent_vehicles_and_mechanic_roadside_delivery() {
        let catalog = PublicCatalog::embedded().unwrap();
        let mut engine = AnotherLifeEngine::new_with_archetype(
            catalog,
            ModsIniConfig::default(),
            "gellhorn_mechanic",
        )
        .unwrap();
        engine.state.portfolio.cash = 100_000;

        // Starter 2-car garage already granted with starter pickup
        engine.purchase_garage("garage_little_cuba_6").unwrap();
        engine
            .state
            .portfolio
            .store_vehicle(
                "garage_little_cuba_6",
                StoredVehicle::new("CUBA006", "comet_retro_vice", "Pfister Comet Retro"),
            )
            .unwrap();

        // Port Gellhorn Mechanic has `free_mechanic_delivery` perk ($0 fee!)
        let ticket = engine
            .call_mechanic_roadside_delivery("CUBA006", [300.0, -1100.0, 14.0])
            .unwrap();
        assert_eq!(ticket.fee_charged, 0);
        assert_eq!(ticket.vehicle.plate, "CUBA006");

        // Immediate second request within 0.5h cooldown is rejected
        let cooldown_err = engine
            .call_mechanic_roadside_delivery("CUBA006", [300.0, -1100.0, 14.0])
            .unwrap_err();
        assert_eq!(
            cooldown_err,
            EngineError::Economy(EconomyError::MechanicOnCooldown)
        );
    }

    #[test]
    fn neon_crown_act1_chapters_1_and_2_playable_and_act2_gated() {
        let catalog = PublicCatalog::embedded().unwrap();
        let mut engine = AnotherLifeEngine::new_with_archetype(
            catalog,
            ModsIniConfig::default(),
            "neon_bouncer",
        )
        .unwrap();

        // Chapter 1: 3 stages + choice
        engine.start_neon_crown_chapter(1).unwrap();
        assert!(!engine.advance_neon_crown_stage().unwrap());
        assert!(!engine.advance_neon_crown_stage().unwrap());
        assert!(engine.advance_neon_crown_stage().unwrap());
        let r1 = engine
            .finish_neon_crown_chapter("return_ledger_clean")
            .unwrap();
        assert_eq!(r1.chapter, 1);
        assert!(!r1.act1_finale_completed);

        // Chapter 2: 3 stages + choice
        engine.start_neon_crown_chapter(2).unwrap();
        assert!(!engine.advance_neon_crown_stage().unwrap());
        assert!(!engine.advance_neon_crown_stage().unwrap());
        assert!(engine.advance_neon_crown_stage().unwrap());
        let r2 = engine
            .finish_neon_crown_chapter("partner_door_share")
            .unwrap();
        assert_eq!(r2.chapter, 2);
        assert!(r2.act1_finale_completed);

        // Chapter 3+ is gated for Enhanced VIP Edition
        let gated = engine.start_neon_crown_chapter(3).unwrap_err();
        assert_eq!(
            gated,
            EngineError::Quest(QuestError::FreeEditionAct1CapReached {
                requested_chapter: 3,
                max_chapter: 2
            })
        );
    }

    #[test]
    fn mods_ini_hot_reload_and_atomic_sidecar_json_save_roundtrip() {
        let tmp_root = std::env::temp_dir().join(format!(
            "al_public_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp_root);
        fs::create_dir_all(&tmp_root).unwrap();

        let ini_path = tmp_root.join("mods.ini");
        fs::write(
            &ini_path,
            "[another_life]\nenabled = true\nsurvival_rate = 0.5x\nsave_slot = 0\n",
        )
        .unwrap();

        let mut reloader = ModsIniHotReloader::new(&ini_path);
        assert_eq!(reloader.config().survival_rate, SurvivalRate::Half);
        assert!(reloader.poll_reload().is_none());

        fs::write(
            &ini_path,
            "[another_life]\nenabled = true\nsurvival_rate = 2.0x\nsave_slot = 0\n",
        )
        .unwrap();
        let updated = reloader.poll_reload().expect("must detect live INI change");
        assert_eq!(updated.survival_rate, SurvivalRate::Double);

        let catalog = PublicCatalog::embedded().unwrap();
        let mut engine =
            AnotherLifeEngine::new_with_archetype(catalog.clone(), updated, "neon_bouncer")
                .unwrap();
        engine.work_legal_job_shift("club_bouncer").unwrap();

        let saved_path = engine.save_sidecar(&tmp_root).unwrap();
        assert!(saved_path.ends_with("data/another_life/another_life_public_save.json")
            || saved_path.ends_with("data\\another_life\\another_life_public_save.json"));

        let loaded = SidecarSaveData::load_from_path(&saved_path).unwrap();
        assert_eq!(loaded.shifts_completed, 1);
        assert_eq!(loaded.portfolio.cash, engine.state.portfolio.cash);

        let _ = fs::remove_dir_all(&tmp_root);
    }
}
