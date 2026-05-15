use serde::Serialize;

/// Insertable transaction payload coming from the frontend.
#[derive(serde::Deserialize)]
pub struct NewTransaction {
    pub apples_kg: f64,
    pub returned_bottles: i32,
    pub returned_boxes: i32,
    pub returned_caissons: i32,
    pub requested_liters_boiled: i32,
    pub requested_liters_fresh: i32,
    pub own_canister_fresh_liters: f64,
    pub requested_containers: i32,
    pub container_type: String,
    pub sell_leftover_apples: bool,
    pub final_price: f64,
    pub payment_status: String,
    pub reference_id: Option<i32>,
    pub notes: Option<String>,
    pub reservation_id: Option<i32>,
    // Persist calculation breakdown
    pub boiled_with_apples: i32,
    pub boiled_without_apples: i32,
    pub fresh_with_apples: i32,
    pub fresh_without_apples: i32,

    pub bottle_diff: f64,
    pub container_diff: f64,
    pub apple_income: f64,
    pub total_cider_cost: f64,

    // NEW: fresh canister liters by group
    pub fresh_canister_with_apples: f64,
    pub fresh_canister_without_apples: f64,

    // NEW: juice € totals by group
    pub juice_cost_with_apples_boiled: f64,
    pub juice_cost_without_apples_boiled: f64,
    pub juice_cost_with_apples_fresh: f64,
    pub juice_cost_without_apples_fresh: f64,

    // NEW: deposit split
    pub bottle_deposit_charge: f64,
    pub bottle_deposit_reimburse: f64,
    pub container_deposit_charge: f64,
    pub container_deposit_reimburse_boxes: f64,
    pub container_deposit_reimburse_caissons: f64,

    // NEW: VAT snapshot
    pub vat_rate_juice: f64,
    pub vat_amount_juice_included: f64,
}

/// Row returned for a transaction.
#[derive(Serialize)]
pub struct Transaction {
    pub id: i32,
    pub date_time: String,
    pub apples_kg: f64,
    pub returned_bottles: i32,
    pub returned_boxes: i32,
    pub returned_caissons: i32,
    pub requested_liters_boiled: i32,
    pub requested_liters_fresh: i32,
    pub own_canister_fresh_liters: f64,
    pub requested_containers: i32,
    pub container_type: String,
    pub sell_leftover_apples: bool,
    pub final_price: f64,
    pub payment_status: String,
    pub reference_id: Option<i32>,
    pub notes: Option<String>,
    pub reservation_id: Option<i32>,
    // Persisted calculation breakdown
    pub boiled_with_apples: i32,
    pub boiled_without_apples: i32,
    pub fresh_with_apples: i32,
    pub fresh_without_apples: i32,
    pub bottle_diff: f64,
    pub container_diff: f64,
    pub apple_income: f64,
    pub total_cider_cost: f64,

    pub fresh_canister_with_apples: f64,
    pub fresh_canister_without_apples: f64,

    pub juice_cost_with_apples_boiled: f64,
    pub juice_cost_without_apples_boiled: f64,
    pub juice_cost_with_apples_fresh: f64,
    pub juice_cost_without_apples_fresh: f64,

    pub bottle_deposit_charge: f64,
    pub bottle_deposit_reimburse: f64,
    pub container_deposit_charge: f64,
    pub container_deposit_reimburse_boxes: f64,
    pub container_deposit_reimburse_caissons: f64,

    pub vat_rate_juice: f64,
    pub vat_amount_juice_included: f64,

    pub is_storno: bool,
    pub storno_of_id: Option<i32>,
    pub stornoed_by_id: Option<i32>,
    pub reservation_liters_delta: f64,
    pub reservation_credit_total_delta: f64,
    pub reservation_credit_used_delta: f64,
}

/// Payload to insert a season (plus whether to mark active).
#[derive(serde::Deserialize)]
pub struct NewSeason {
    pub season_year: i32,
    pub set_active: bool,
}

/// Season row (year + is_active).
#[derive(Serialize)]
pub struct Season {
    pub season_year: i32,
    pub is_active: bool,
}

/// Insertable reservation payload coming from the UI.
#[derive(serde::Deserialize)]
pub struct NewReservation {
    pub name: String,
    pub first_name: String,
    pub locality: String,
    pub phone: String,
    pub apples_kg: f64,
    pub liters_reserved: f64,
    pub liters_picked_up: f64,
    pub credit_liters_total: f64,
    pub credit_liters_used: f64,
    pub returned_bottles: i32,
    pub returned_boxes: i32,
    pub returned_caissons: i32,
    pub status: String,
    pub already_called: String,
    pub notes: Option<String>,
    pub season_year: i32,
}

/// Reservation row returned to the UI / reports.
#[derive(Serialize)]
pub struct Reservation {
    pub id: i32,
    pub name: String,
    pub first_name: String,
    pub locality: String,
    pub phone: String,
    pub apples_kg: f64,
    pub liters_reserved: f64,
    pub liters_picked_up: f64,
    pub credit_liters_total: f64,
    pub credit_liters_used: f64,
    pub returned_bottles: i32,
    pub returned_boxes: i32,
    pub returned_caissons: i32,
    pub status: String,
    pub already_called: String,
    pub notes: Option<String>,
    pub season_year: i32,
    pub created_at: String,
    pub updated_at: String,
}
