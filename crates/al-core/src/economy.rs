use crate::catalog::{
    MAX_PUBLIC_GARAGES, MAX_PUBLIC_PROPERTIES, MAX_RENTED_OUT_PROPERTIES, PublicCatalog, Vec3,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const STANDARD_MECHANIC_DELIVERY_FEE: i64 = 50;
pub const MECHANIC_DELIVERY_COOLDOWN_HOURS: f32 = 0.5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnedPropertyState {
    pub property_id: String,
    pub rented_out_to_tenant: bool,
    pub is_primary_safehouse: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredVehicle {
    pub plate: String,
    pub model_id: String,
    pub display_name: String,
    pub primary_color_rgb: [u8; 3],
    pub engine_health: f32,
    pub body_health: f32,
    pub fuel_percent: f32,
    pub custom_tuning_level: u8,
}

impl StoredVehicle {
    pub fn new(
        plate: impl Into<String>,
        model_id: impl Into<String>,
        display_name: impl Into<String>,
    ) -> Self {
        Self {
            plate: plate.into(),
            model_id: model_id.into(),
            display_name: display_name.into(),
            primary_color_rgb: [28, 34, 46],
            engine_health: 1000.0,
            body_health: 1000.0,
            fuel_percent: 100.0,
            custom_tuning_level: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnedGarageState {
    pub garage_id: String,
    pub capacity: usize,
    pub vehicles: Vec<StoredVehicle>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MechanicDeliveryTicket {
    pub garage_id: String,
    pub vehicle: StoredVehicle,
    pub dropoff_coords: Vec3,
    pub fee_charged: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EconomyError {
    UnknownProperty(String),
    AlreadyOwnedProperty(String),
    NotOwnedProperty(String),
    PublicPropertyCapReached { max: usize },
    CannotRentOutPrimarySafehouse(String),
    PublicRentalCapReached { max: usize },
    UnknownGarage(String),
    AlreadyOwnedGarage(String),
    NotOwnedGarage(String),
    PublicGarageCapReached { max: usize },
    GarageFull { garage_id: String, capacity: usize },
    DuplicateVehiclePlate(String),
    VehicleNotFound(String),
    MechanicOnCooldown,
    InsufficientFunds { required: i64, available: i64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PortfolioState {
    pub cash: i64,
    pub bank: i64,
    pub reputation: i32,
    pub properties: BTreeMap<String, OwnedPropertyState>,
    pub garages: BTreeMap<String, OwnedGarageState>,
    pub last_mechanic_delivery_abs_hour: Option<f64>,
    pub last_weekly_rent_payout_day: u32,
}

impl Default for PortfolioState {
    fn default() -> Self {
        Self {
            cash: 1850,
            bank: 650,
            reputation: 0,
            properties: BTreeMap::new(),
            garages: BTreeMap::new(),
            last_mechanic_delivery_abs_hour: None,
            last_weekly_rent_payout_day: 1,
        }
    }
}

impl PortfolioState {
    pub fn total_liquid_funds(&self) -> i64 {
        self.cash.saturating_add(self.bank)
    }

    /// Deducts `amount` from cash first, then bank if needed.
    pub fn spend_funds(&mut self, amount: i64) -> Result<(), EconomyError> {
        if amount <= 0 {
            return Ok(());
        }
        let avail = self.total_liquid_funds();
        if avail < amount {
            return Err(EconomyError::InsufficientFunds {
                required: amount,
                available: avail,
            });
        }
        if self.cash >= amount {
            self.cash -= amount;
        } else {
            let remainder = amount - self.cash;
            self.cash = 0;
            self.bank -= remainder;
        }
        Ok(())
    }

    pub fn rented_out_count(&self) -> usize {
        self.properties
            .values()
            .filter(|p| p.rented_out_to_tenant)
            .count()
    }

    pub fn buy_property(
        &mut self,
        catalog: &PublicCatalog,
        property_id: &str,
    ) -> Result<(), EconomyError> {
        let Some(spec) = catalog.find_property(property_id) else {
            return Err(EconomyError::UnknownProperty(property_id.to_string()));
        };
        if self.properties.contains_key(property_id) {
            return Err(EconomyError::AlreadyOwnedProperty(property_id.to_string()));
        }
        if self.properties.len() >= MAX_PUBLIC_PROPERTIES {
            return Err(EconomyError::PublicPropertyCapReached {
                max: MAX_PUBLIC_PROPERTIES,
            });
        }

        self.spend_funds(spec.purchase_price)?;
        let is_first = self.properties.is_empty();
        self.properties.insert(
            property_id.to_string(),
            OwnedPropertyState {
                property_id: property_id.to_string(),
                rented_out_to_tenant: false,
                is_primary_safehouse: is_first,
            },
        );
        Ok(())
    }

    pub fn set_property_rental(
        &mut self,
        property_id: &str,
        rent_out: bool,
    ) -> Result<(), EconomyError> {
        let current_rented = self.rented_out_count();
        let Some(prop) = self.properties.get(property_id) else {
            return Err(EconomyError::NotOwnedProperty(property_id.to_string()));
        };
        if rent_out {
            if prop.is_primary_safehouse && self.properties.len() == 1 {
                return Err(EconomyError::CannotRentOutPrimarySafehouse(
                    property_id.to_string(),
                ));
            }
            if !prop.rented_out_to_tenant && current_rented >= MAX_RENTED_OUT_PROPERTIES {
                return Err(EconomyError::PublicRentalCapReached {
                    max: MAX_RENTED_OUT_PROPERTIES,
                });
            }
        }
        let prop_mut = self
            .properties
            .get_mut(property_id)
            .expect("checked existence above");
        prop_mut.rented_out_to_tenant = rent_out;
        if rent_out && prop_mut.is_primary_safehouse {
            prop_mut.is_primary_safehouse = false;
            // Reassign primary safehouse to another unrented property if available
            if let Some(other) = self
                .properties
                .values_mut()
                .find(|p| !p.rented_out_to_tenant)
            {
                other.is_primary_safehouse = true;
            }
        }
        Ok(())
    }

    /// Computes and deposits passive weekly rental income from up to 2 rented-out properties.
    pub fn collect_weekly_rental_income(&mut self, catalog: &PublicCatalog) -> i64 {
        let mut payout: i64 = 0;
        for owned in self.properties.values().filter(|p| p.rented_out_to_tenant) {
            if let Some(spec) = catalog.find_property(&owned.property_id) {
                payout = payout.saturating_add(spec.weekly_rent_income);
            }
        }
        self.bank = self.bank.saturating_add(payout);
        payout
    }

    pub fn buy_garage(
        &mut self,
        catalog: &PublicCatalog,
        garage_id: &str,
    ) -> Result<(), EconomyError> {
        let Some(spec) = catalog.find_garage(garage_id) else {
            return Err(EconomyError::UnknownGarage(garage_id.to_string()));
        };
        if self.garages.contains_key(garage_id) {
            return Err(EconomyError::AlreadyOwnedGarage(garage_id.to_string()));
        }
        if self.garages.len() >= MAX_PUBLIC_GARAGES {
            return Err(EconomyError::PublicGarageCapReached {
                max: MAX_PUBLIC_GARAGES,
            });
        }

        self.spend_funds(spec.purchase_price)?;
        self.garages.insert(
            garage_id.to_string(),
            OwnedGarageState {
                garage_id: garage_id.to_string(),
                capacity: spec.capacity,
                vehicles: Vec::new(),
            },
        );
        Ok(())
    }

    pub fn grant_starter_garage(&mut self, catalog: &PublicCatalog, garage_id: &str) {
        if let Some(spec) = catalog.find_garage(garage_id) {
            self.garages
                .entry(garage_id.to_string())
                .or_insert_with(|| OwnedGarageState {
                    garage_id: garage_id.to_string(),
                    capacity: spec.capacity,
                    vehicles: Vec::new(),
                });
        }
    }

    pub fn store_vehicle(
        &mut self,
        garage_id: &str,
        vehicle: StoredVehicle,
    ) -> Result<(), EconomyError> {
        if self
            .garages
            .values()
            .any(|g| g.vehicles.iter().any(|v| v.plate == vehicle.plate))
        {
            return Err(EconomyError::DuplicateVehiclePlate(vehicle.plate));
        }
        let Some(garage) = self.garages.get_mut(garage_id) else {
            return Err(EconomyError::NotOwnedGarage(garage_id.to_string()));
        };
        if garage.vehicles.len() >= garage.capacity {
            return Err(EconomyError::GarageFull {
                garage_id: garage_id.to_string(),
                capacity: garage.capacity,
            });
        }
        garage.vehicles.push(vehicle);
        Ok(())
    }

    /// Dispatches a stored vehicle to the roadside near `player_coords` via the Mechanic service.
    pub fn request_mechanic_delivery(
        &mut self,
        plate: &str,
        player_coords: Vec3,
        current_abs_hour: f64,
        free_mechanic_perk: bool,
    ) -> Result<MechanicDeliveryTicket, EconomyError> {
        if let Some(last_hr) = self.last_mechanic_delivery_abs_hour {
            if current_abs_hour - last_hr < f64::from(MECHANIC_DELIVERY_COOLDOWN_HOURS) {
                return Err(EconomyError::MechanicOnCooldown);
            }
        }

        let mut found: Option<(String, StoredVehicle)> = None;
        for (gid, g) in &self.garages {
            if let Some(v) = g.vehicles.iter().find(|v| v.plate == plate) {
                found = Some((gid.clone(), v.clone()));
                break;
            }
        }
        let Some((garage_id, mut vehicle)) = found else {
            return Err(EconomyError::VehicleNotFound(plate.to_string()));
        };

        let fee = if free_mechanic_perk {
            0
        } else {
            STANDARD_MECHANIC_DELIVERY_FEE
        };
        self.spend_funds(fee)?;

        // Mechanic tops off fluids and delivers 8m ahead of player along roadside
        vehicle.engine_health = vehicle.engine_health.max(950.0);
        vehicle.fuel_percent = vehicle.fuel_percent.max(80.0);
        self.last_mechanic_delivery_abs_hour = Some(current_abs_hour);

        let dropoff_coords = [player_coords[0] + 8.0, player_coords[1] + 4.5, player_coords[2]];
        Ok(MechanicDeliveryTicket {
            garage_id,
            vehicle,
            dropoff_coords,
            fee_charged: fee,
        })
    }
}
