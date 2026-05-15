//! Business rules for pricing & allocation calculations used by the cashier UI.
//!
//! This module turns a [`CalculationInput`] into a [`CalculationResult`]. It is
//! deliberately pure (no database access) so it is easy to test and reason about.
//!
//! Notes about VAT:
//! - Juice prices include 3% VAT (see `vat_rate_juice`).
//! - Bottle/container deposits have 0% VAT.

use serde::{Deserialize, Serialize};

/// Input values coming from the cashier form.
///
/// The frontend sends raw quantities only. Pricing, apple-credit allocation, deposits,
/// and VAT are calculated here so the business rules stay in one backend location.
#[derive(Deserialize)]
pub struct CalculationInput {
    /// Delivered apples in kilograms.
    pub apples_kg: f64,
    /// Bottles the customer returns.
    pub returned_bottles: u32,
    /// Boxes the customer returns.
    pub returned_boxes: u32,
    /// Caissons the customer returns.
    pub returned_caissons: u32,
    /// Bottles of boiled juice requested (1 bottle = 1 liter).
    pub requested_liters_boiled: u32,
    /// Bottles of fresh juice requested (1 bottle = 1 liter).
    pub requested_liters_fresh: u32,
    /// Fresh liters poured into customer's own canister.
    pub own_canister_fresh_liters: f64,
    /// Number of containers (boxes/caissons) the customer wants to take.
    pub requested_containers: u32,
    /// Either `"box"` or `"caisson"`. Affects capacity & deposit.
    pub container_type: String,
    /// If `true`, leftover apples are bought by us at `PRICE_PER_KG_APPLE`.
    pub sell_leftover_apples: bool,
    /// Existing apple-credit liters available from a linked reservation.
    #[serde(default)]
    pub credit_liters_available: f64,
}

/// Computed transaction snapshot returned to the UI and stored with the transaction.
///
/// Reports and storno use these persisted values so historical transactions
/// stay stable even if pricing rules are changed later.
#[derive(Serialize)]
pub struct CalculationResult {
    /// Juice liters derived from apples using half-up rounding of `(kg * 30 / 50)`.
    pub liters_from_apples: u32,

    /// Liter allocation with vs. without customer apples (boiled/fresh).
    pub boiled_with_apples: u32,
    pub boiled_without_apples: u32,
    pub fresh_with_apples: u32,
    pub fresh_without_apples: u32,

    /// Split for canister fresh (fractional).
    pub fresh_canister_with_apples: f64,
    pub fresh_canister_without_apples: f64,

    /// Unused apples (kg), physically correct based on liters actually used.
    pub leftover_apples_kg: f64,
    /// Income we pay to the customer for leftover apples (if enabled).
    pub apple_income: f64,

    /// Suggested number of containers (based on capacity) and leftover single bottles.
    pub containers_suggested: u32,
    pub leftover_bottles: u32,

    /// Deposit diffs: positive means customer pays us, negative means we pay back.
    pub bottle_diff: f64,
    pub container_diff: f64,

    /// Sum of juice costs (gross, 3% VAT **included**).
    pub total_cider_cost: f64,
    /// Final amount (juice + deposits − apple income), rounded to 2 decimals.
    pub final_price: f64,

    /// Convenience flags for the UI.
    pub client_pays: bool,
    pub client_gets_reimbursed: bool,
    pub is_even_exchange: bool,

    /// Juice cost split (gross, 3% VAT included).
    pub juice_cost_with_apples_boiled: f64,
    pub juice_cost_without_apples_boiled: f64,
    pub juice_cost_with_apples_fresh: f64,
    pub juice_cost_without_apples_fresh: f64,

    /// Bottle deposit charged for bottles taken.
    pub bottle_deposit_charge: f64,
    /// Bottle deposit reimbursed for bottles returned.
    pub bottle_deposit_reimburse: f64,

    /// Deposit charged for the selected outgoing container type.
    pub container_deposit_charge: f64,
    /// Deposit reimbursed for returned boxes.
    pub container_deposit_reimburse_boxes: f64,
    /// Deposit reimbursed for returned caissons.
    pub container_deposit_reimburse_caissons: f64,

    /// VAT rate included in juice prices.
    pub vat_rate_juice: f64,
    /// VAT amount included inside `total_cider_cost`.
    pub vat_amount_juice_included: f64,
    /// VAT rate for deposits.
    pub vat_rate_deposits: f64,
}

// Prices for juices (VAT included)
const PRICE_PER_LITER_BOILED_WITH_APPLES: f64 = 1.00;
const PRICE_PER_LITER_BOILED_WITHOUT_APPLES: f64 = 1.80;
const PRICE_PER_LITER_FRESH_WITH_APPLES: f64 = 0.50;
const PRICE_PER_LITER_FRESH_WITHOUT_APPLES: f64 = 1.50;

// Prices for containers (no VAT)
const BOTTLE_PRICE: f64 = 0.15;
const BOX_PRICE: f64 = 7.00;
const CAISSON_PRICE: f64 = 1.50;

// Price for leftover apples
const PRICE_PER_KG_APPLE: f64 = 0.22;

// Capacities
const BOX_CAPACITY: u32 = 15;
const CAISSON_CAPACITY: u32 = 6;

/// Capacity in bottles for the given container type.
fn capacity_for(container_type: &str) -> u32 {
    match container_type {
        "caisson" => CAISSON_CAPACITY,
        _ => BOX_CAPACITY,
    }
}

/// Deposit price per container for the given type.
fn container_price(container_type: &str) -> f64 {
    match container_type {
        "caisson" => CAISSON_PRICE,
        _ => BOX_PRICE,
    }
}

/// Perform the calculation used by the cashier.
///
/// Algorithm overview:
/// 1. Compute potential liters from apples using **half-up** rounding.
/// 2. Allocate requested liters: prefer “with apples” liters (boiled first).
/// 3. Compute physically-correct leftover apples (based on liters actually used).
/// 4. Compute deposit diffs (bottles & chosen container type).
/// 5. Compute juice cost (gross, includes 3% VAT).
/// 6. Compute final price (rounded to 2 decimals).
pub fn perform_calculation(input: CalculationInput) -> CalculationResult {
    let CalculationInput {
        apples_kg,
        returned_bottles: b_in,
        returned_boxes,
        returned_caissons,
        requested_liters_boiled,
        requested_liters_fresh,
        own_canister_fresh_liters,
        requested_containers,
        container_type,
        sell_leftover_apples,
        credit_liters_available,
    } = input;

    // Liters obtainable from apples; used for allocation and UI guidance.
    let liters_from_apples = ((apples_kg * 30.0) / 50.0).round() as u32;

    let requested_liters_total_f64 = (requested_liters_boiled as f64)
        + (requested_liters_fresh as f64)
        + own_canister_fresh_liters.max(0.0);

    // 2) Allocate "with apples" liters using existing credit + new credit from today's apples.
    let mut credit_remaining_liters =
        credit_liters_available.max(0.0) + (liters_from_apples as f64);

    // Boiled bottles (integer liters)
    let boiled_with_apples = requested_liters_boiled.min(credit_remaining_liters.floor() as u32);
    credit_remaining_liters -= boiled_with_apples as f64;

    // Fresh bottles (integer liters)
    let fresh_with_apples = requested_liters_fresh.min(credit_remaining_liters.floor() as u32);
    credit_remaining_liters -= fresh_with_apples as f64;

    let boiled_without_apples = requested_liters_boiled - boiled_with_apples;
    let fresh_without_apples = requested_liters_fresh - fresh_with_apples;

    // Canister fresh (fractional) can consume remaining credit too
    let fresh_canister_with_apples =
        own_canister_fresh_liters.min(credit_remaining_liters.max(0.0));
    let fresh_canister_without_apples =
        (own_canister_fresh_liters - fresh_canister_with_apples).max(0.0);

    // 3) Leftover apples (physically correct, based on kg needed for the order)
    let kg_per_liter = 50.0 / 30.0;
    let kg_needed_for_request = requested_liters_total_f64 * kg_per_liter;
    let used_apples_kg = kg_needed_for_request.min(apples_kg);
    let mut leftover_apples_kg = (apples_kg - used_apples_kg).max(0.0);
    if leftover_apples_kg.abs() < 1e-9 {
        leftover_apples_kg = 0.0;
    }
    let apple_income = if sell_leftover_apples {
        leftover_apples_kg * PRICE_PER_KG_APPLE
    } else {
        0.0
    };

    // Packaging suggestion and deposit split for bottles plus the selected container type.
    let total_bottles_out = requested_liters_boiled + requested_liters_fresh;
    let cap = capacity_for(&container_type);
    let containers_suggested = requested_liters_boiled / cap;
    let leftover_bottles = requested_liters_boiled % cap;

    // Deposits are stored as separate charge and reimbursement values for reporting.
    let bottle_deposit_charge = (total_bottles_out as f64) * BOTTLE_PRICE;
    let bottle_deposit_reimburse = (b_in as f64) * BOTTLE_PRICE;
    let bottle_diff = bottle_deposit_charge - bottle_deposit_reimburse;

    // Container deposit: charge chosen type, reimburse both returns (+ split)
    let container_deposit_charge = (requested_containers as f64) * container_price(&container_type);
    let container_deposit_reimburse_boxes = (returned_boxes as f64) * BOX_PRICE;
    let container_deposit_reimburse_caissons = (returned_caissons as f64) * CAISSON_PRICE;
    let container_diff = container_deposit_charge
        - container_deposit_reimburse_boxes
        - container_deposit_reimburse_caissons;

    // 5) Cider cost (gross, 3% VAT included)
    let juice_cost_with_apples_boiled =
        (boiled_with_apples as f64) * PRICE_PER_LITER_BOILED_WITH_APPLES;
    let juice_cost_without_apples_boiled =
        (boiled_without_apples as f64) * PRICE_PER_LITER_BOILED_WITHOUT_APPLES;
    let juice_cost_with_apples_fresh = (fresh_with_apples as f64)
        * PRICE_PER_LITER_FRESH_WITH_APPLES
        + fresh_canister_with_apples * PRICE_PER_LITER_FRESH_WITH_APPLES;
    let juice_cost_without_apples_fresh = (fresh_without_apples as f64)
        * PRICE_PER_LITER_FRESH_WITHOUT_APPLES
        + fresh_canister_without_apples * PRICE_PER_LITER_FRESH_WITHOUT_APPLES;

    let cost_boiled = juice_cost_with_apples_boiled + juice_cost_without_apples_boiled;
    let cost_fresh = juice_cost_with_apples_fresh + juice_cost_without_apples_fresh;
    let total_cider_cost = cost_boiled + cost_fresh;

    // VAT info (for display/reporting)
    let vat_rate_juice = 0.03;
    let vat_amount_juice_included = total_cider_cost * (vat_rate_juice / (1.0 + vat_rate_juice));
    let vat_rate_deposits = 0.00;

    // 6) Final price (rounded to 2 decimals)
    let final_price =
        ((total_cider_cost + bottle_diff + container_diff - apple_income) * 100.0).round() / 100.0;

    let client_pays = final_price > 0.0;
    let client_gets_reimbursed = final_price < 0.0;
    let is_even_exchange = final_price == 0.0;

    CalculationResult {
        liters_from_apples,
        boiled_with_apples,
        boiled_without_apples,
        fresh_with_apples,
        fresh_without_apples,
        fresh_canister_with_apples,
        fresh_canister_without_apples,
        leftover_apples_kg,
        apple_income,
        containers_suggested,
        leftover_bottles,
        bottle_diff,
        container_diff,
        total_cider_cost,
        final_price,
        client_pays,
        client_gets_reimbursed,
        is_even_exchange,

        juice_cost_with_apples_boiled,
        juice_cost_without_apples_boiled,
        juice_cost_with_apples_fresh,
        juice_cost_without_apples_fresh,

        bottle_deposit_charge,
        bottle_deposit_reimburse,

        container_deposit_charge,
        container_deposit_reimburse_boxes,
        container_deposit_reimburse_caissons,

        vat_rate_juice,
        vat_amount_juice_included,
        vat_rate_deposits,
    }
}

#[cfg(test)]
mod tests {
    use super::{perform_calculation, CalculationInput};

    fn approx_eq(left: f64, right: f64) {
        let diff = (left - right).abs();
        assert!(
            diff < 1e-6,
            "expected {left} to equal {right} within tolerance, diff={diff}"
        );
    }

    fn base_input() -> CalculationInput {
        CalculationInput {
            apples_kg: 0.0,
            returned_bottles: 0,
            returned_boxes: 0,
            returned_caissons: 0,
            requested_liters_boiled: 0,
            requested_liters_fresh: 0,
            own_canister_fresh_liters: 0.0,
            requested_containers: 0,
            container_type: "box".to_string(),
            sell_leftover_apples: false,
            credit_liters_available: 0.0,
        }
    }

    #[test]
    fn calculates_no_apples_order_correctly() {
        let mut input = base_input();
        input.requested_liters_boiled = 2;
        input.requested_liters_fresh = 1;

        let result = perform_calculation(input);

        assert_eq!(result.liters_from_apples, 0);
        assert_eq!(result.boiled_with_apples, 0);
        assert_eq!(result.boiled_without_apples, 2);
        assert_eq!(result.fresh_with_apples, 0);
        assert_eq!(result.fresh_without_apples, 1);
        approx_eq(result.total_cider_cost, 5.10);
        approx_eq(result.bottle_diff, 0.45);
        approx_eq(result.final_price, 5.55);
        assert!(result.client_pays);
        assert!(!result.client_gets_reimbursed);
    }

    #[test]
    fn calculates_only_returns_as_reimbursement() {
        let mut input = base_input();
        input.returned_bottles = 4;
        input.returned_boxes = 1;
        input.returned_caissons = 2;

        let result = perform_calculation(input);

        approx_eq(result.total_cider_cost, 0.0);
        approx_eq(result.bottle_diff, -0.60);
        approx_eq(result.container_diff, -10.0);
        approx_eq(result.final_price, -10.60);
        assert!(!result.client_pays);
        assert!(result.client_gets_reimbursed);
    }

    #[test]
    fn calculates_leftover_apples_sale_correctly() {
        let mut input = base_input();
        input.apples_kg = 100.0;
        input.requested_liters_boiled = 10;
        input.sell_leftover_apples = true;

        let result = perform_calculation(input);

        assert_eq!(result.liters_from_apples, 60);
        assert_eq!(result.boiled_with_apples, 10);
        approx_eq(result.leftover_apples_kg, 83.33333333333333);
        approx_eq(result.apple_income, 18.333333333333332);
        approx_eq(result.total_cider_cost, 10.0);
        approx_eq(result.final_price, -6.83);
        assert!(result.client_gets_reimbursed);
    }

    #[test]
    fn calculates_own_canister_without_bottle_deposit() {
        let mut input = base_input();
        input.own_canister_fresh_liters = 3.5;

        let result = perform_calculation(input);

        approx_eq(result.fresh_canister_with_apples, 0.0);
        approx_eq(result.fresh_canister_without_apples, 3.5);
        approx_eq(result.total_cider_cost, 5.25);
        approx_eq(result.bottle_diff, 0.0);
        approx_eq(result.final_price, 5.25);
    }

    #[test]
    fn calculates_reimbursement_when_apple_income_exceeds_charges() {
        let mut input = base_input();
        input.apples_kg = 20.0;
        input.sell_leftover_apples = true;

        let result = perform_calculation(input);

        assert_eq!(result.liters_from_apples, 12);
        approx_eq(result.leftover_apples_kg, 20.0);
        approx_eq(result.apple_income, 4.4);
        approx_eq(result.final_price, -4.4);
        assert!(result.client_gets_reimbursed);
    }
}
