use serde::{Deserialize, Serialize};

/// Strict Free Public Edition content caps.
pub const MAX_PUBLIC_ARCHETYPES: usize = 3;
pub const MAX_PUBLIC_JOBS: usize = 3;
pub const MAX_PUBLIC_PROPERTIES: usize = 6;
pub const MAX_PUBLIC_GARAGES: usize = 4;
pub const MAX_RENTED_OUT_PROPERTIES: usize = 2;
pub const MAX_PUBLIC_STORY_CHAPTERS: usize = 2;

pub type Vec3 = [f32; 3];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PublicCatalog {
    pub edition: String,
    pub target_game_version: String,
    pub target_runtime: String,
    pub archetypes: Vec<StarterArchetype>,
    pub jobs: Vec<LegalDailyJob>,
    pub properties: Vec<ResidentialProperty>,
    pub garages: Vec<GarageFacility>,
    pub consumables: Vec<ConsumableItem>,
    pub romance_partners: Vec<RomancePartnerProfile>,
    pub neon_crown_act1_chapters: Vec<NeonCrownChapter>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarterArchetype {
    pub id: String,
    pub name_en: String,
    pub name_zh: String,
    pub description_en: String,
    pub description_zh: String,
    pub spawn_coords: Vec3,
    pub starting_cash: i64,
    pub starting_bank: i64,
    pub starter_vehicle_model: Option<String>,
    pub starter_vehicle_name: Option<String>,
    pub starter_property_id: Option<String>,
    pub starter_garage_id: Option<String>,
    pub perks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegalDailyJob {
    pub id: String,
    pub name_en: String,
    pub name_zh: String,
    pub legal: bool,
    pub region: String,
    pub checkin_coords: Vec3,
    pub shift_hours: f32,
    pub base_pay: i64,
    pub hunger_cost: f32,
    pub thirst_cost: f32,
    pub fatigue_cost: f32,
    pub reputation_gain: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResidentialProperty {
    pub id: String,
    pub name_en: String,
    pub name_zh: String,
    pub region: String,
    pub tier: String,
    pub entrance_coords: Vec3,
    pub bed_coords: Vec3,
    pub purchase_price: i64,
    pub weekly_rent_income: i64,
    pub included_parking_slots: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GarageTier {
    #[serde(rename = "2-car")]
    TwoCar,
    #[serde(rename = "6-car")]
    SixCar,
}

impl GarageTier {
    pub fn expected_capacity(self) -> usize {
        match self {
            Self::TwoCar => 2,
            Self::SixCar => 6,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GarageFacility {
    pub id: String,
    pub name_en: String,
    pub name_zh: String,
    pub region: String,
    pub tier: GarageTier,
    pub capacity: usize,
    pub coords: Vec3,
    pub purchase_price: i64,
    pub mechanic_delivery_supported: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConsumableItem {
    pub id: String,
    pub name_en: String,
    pub name_zh: String,
    pub price: i64,
    pub hunger_restore: f32,
    pub thirst_restore: f32,
    pub fatigue_relief: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RomancePartnerProfile {
    pub id: String,
    pub name_en: String,
    pub name_zh: String,
    pub meetup_coords: Vec3,
    pub favorite_activity_en: String,
    pub favorite_activity_zh: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeonCrownChapter {
    pub chapter: u8,
    pub act: u8,
    pub id: String,
    pub title_en: String,
    pub title_zh: String,
    pub briefing_en: String,
    pub briefing_zh: String,
    pub start_coords: Vec3,
    pub stages: Vec<StoryStage>,
    pub choices: Vec<DialogueChoice>,
    pub base_cash_reward: i64,
    pub base_reputation_reward: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoryStage {
    pub index: usize,
    pub objective_en: String,
    pub objective_zh: String,
    pub coords: Vec3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DialogueChoice {
    pub id: String,
    pub label_en: String,
    pub label_zh: String,
    pub cash_bonus: i64,
    pub reputation_bonus: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogValidationError {
    EditionMismatch(String),
    ArchetypeCapExceeded { found: usize, max: usize },
    InvalidArchetypeSet,
    JobCapExceeded { found: usize, max: usize },
    IllegalJobInPublicEdition(String),
    InvalidJobSet,
    PropertyCapExceeded { found: usize, max: usize },
    InvalidPropertyTier(String),
    GarageCapExceeded { found: usize, max: usize },
    GarageCapacityMismatch { garage_id: String, capacity: usize },
    StoryCapExceeded { found: usize, max: usize },
    StoryActOutOfScope { chapter_id: String, act: u8 },
}

impl PublicCatalog {
    /// Embedded compile-time fallback of `data/catalog_public.json` so offline unit tests
    /// and standalone DLL loads always have a verified schema-checked catalog available.
    pub fn embedded() -> Result<Self, String> {
        const RAW: &str = include_str!("../../../data/catalog_public.json");
        Self::from_json_str(RAW)
    }

    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let catalog: Self =
            serde_json::from_str(raw).map_err(|e| format!("JSON parse error: {e}"))?;
        catalog
            .validate_public_caps()
            .map_err(|e| format!("Public edition cap validation failed: {e:?}"))?;
        Ok(catalog)
    }

    /// Enforces all Free Public Edition content boundaries.
    pub fn validate_public_caps(&self) -> Result<(), CatalogValidationError> {
        if self.edition != "public_free" {
            return Err(CatalogValidationError::EditionMismatch(
                self.edition.clone(),
            ));
        }

        if self.archetypes.len() > MAX_PUBLIC_ARCHETYPES {
            return Err(CatalogValidationError::ArchetypeCapExceeded {
                found: self.archetypes.len(),
                max: MAX_PUBLIC_ARCHETYPES,
            });
        }
        let expected_archetypes = ["neon_bouncer", "gellhorn_mechanic", "street_zero"];
        for req in expected_archetypes {
            if !self.archetypes.iter().any(|a| a.id == req) {
                return Err(CatalogValidationError::InvalidArchetypeSet);
            }
        }

        if self.jobs.len() > MAX_PUBLIC_JOBS {
            return Err(CatalogValidationError::JobCapExceeded {
                found: self.jobs.len(),
                max: MAX_PUBLIC_JOBS,
            });
        }
        for job in &self.jobs {
            if !job.legal {
                return Err(CatalogValidationError::IllegalJobInPublicEdition(
                    job.id.clone(),
                ));
            }
        }
        let expected_jobs = ["club_bouncer", "port_logistics", "leonida_tow"];
        for req in expected_jobs {
            if !self.jobs.iter().any(|j| j.id == req) {
                return Err(CatalogValidationError::InvalidJobSet);
            }
        }

        if self.properties.len() > MAX_PUBLIC_PROPERTIES {
            return Err(CatalogValidationError::PropertyCapExceeded {
                found: self.properties.len(),
                max: MAX_PUBLIC_PROPERTIES,
            });
        }
        for prop in &self.properties {
            if prop.tier != "starter" && prop.tier != "mid" {
                return Err(CatalogValidationError::InvalidPropertyTier(prop.id.clone()));
            }
        }

        if self.garages.len() > MAX_PUBLIC_GARAGES {
            return Err(CatalogValidationError::GarageCapExceeded {
                found: self.garages.len(),
                max: MAX_PUBLIC_GARAGES,
            });
        }
        for g in &self.garages {
            if g.capacity != g.tier.expected_capacity() {
                return Err(CatalogValidationError::GarageCapacityMismatch {
                    garage_id: g.id.clone(),
                    capacity: g.capacity,
                });
            }
        }

        if self.neon_crown_act1_chapters.len() > MAX_PUBLIC_STORY_CHAPTERS {
            return Err(CatalogValidationError::StoryCapExceeded {
                found: self.neon_crown_act1_chapters.len(),
                max: MAX_PUBLIC_STORY_CHAPTERS,
            });
        }
        for ch in &self.neon_crown_act1_chapters {
            if ch.act != 1 || ch.chapter > 2 {
                return Err(CatalogValidationError::StoryActOutOfScope {
                    chapter_id: ch.id.clone(),
                    act: ch.act,
                });
            }
        }

        Ok(())
    }

    pub fn find_archetype(&self, id: &str) -> Option<&StarterArchetype> {
        self.archetypes.iter().find(|a| a.id == id)
    }

    pub fn find_job(&self, id: &str) -> Option<&LegalDailyJob> {
        self.jobs.iter().find(|j| j.id == id)
    }

    pub fn find_property(&self, id: &str) -> Option<&ResidentialProperty> {
        self.properties.iter().find(|p| p.id == id)
    }

    pub fn find_garage(&self, id: &str) -> Option<&GarageFacility> {
        self.garages.iter().find(|g| g.id == id)
    }

    pub fn find_consumable(&self, id: &str) -> Option<&ConsumableItem> {
        self.consumables.iter().find(|c| c.id == id)
    }

    pub fn find_partner(&self, id: &str) -> Option<&RomancePartnerProfile> {
        self.romance_partners.iter().find(|p| p.id == id)
    }

    pub fn find_chapter(&self, chapter_num: u8) -> Option<&NeonCrownChapter> {
        self.neon_crown_act1_chapters
            .iter()
            .find(|c| c.chapter == chapter_num)
    }
}
