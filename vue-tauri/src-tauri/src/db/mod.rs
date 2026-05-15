//! SQLite data-access layer.
//!
//! Responsibilities:
//! - Own the SQLite connection (thread-safe via `Arc<Mutex<Connection>>`).
//! - Create & migrate tables on startup.
//! - Provide simple, well-typed CRUD functions for the app (transactions,
//!   seasons, reservations).
//!
//! Design notes:
//! - All timestamps are stored as `TEXT` in `YYYY-MM-DD HH:MM:SS`.
//! - Totals & calculation breakdown are persisted with transactions to avoid
//!   re-computation during reporting (Tagesabrechnung/PDFs).
//! - Storno is represented by a compensating transaction instead of deleting or
//!   mutating historical financial values.

mod models;
mod reservations;
mod schema;
mod seasons;
mod transactions;

use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub use models::{NewReservation, NewSeason, NewTransaction, Reservation, Season, Transaction};

/// Thin wrapper around a thread-safe SQLite connection.
pub struct Database {
    pub(super) conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Initialize the database:
    /// - Create the file & parent directories.
    /// - Apply schema (CREATE TABLE IF NOT EXISTS …).
    /// - Ensure a sensible `seasons` bootstrap (current year inserted; one active).
    pub fn initialize(db_path: PathBuf) -> Self {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).expect("Failed to create DB directories");
        }
        let conn = Connection::open(db_path).expect("Failed to open SQLite DB");

        schema::create_schema_and_seed(&conn);

        Database {
            conn: Arc::new(Mutex::new(conn)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Database, NewReservation, NewTransaction};
    use crate::calculations::{perform_calculation, CalculationInput};
    use crate::time;
    use std::path::PathBuf;

    /// Compare monetary/quantity floats without making tests depend on binary precision.
    fn approx_eq(left: f64, right: f64) {
        let diff = (left - right).abs();
        assert!(
            diff < 1e-6,
            "expected {left} to equal {right} within tolerance, diff={diff}"
        );
    }

    /// Create an isolated in-memory database for one test case.
    fn test_db() -> Database {
        Database::initialize(PathBuf::from(":memory:"))
    }

    /// Date key matching how `get_transactions_by_date` filters stored timestamps.
    fn today_key() -> String {
        time::now().format("%Y-%m-%d").to_string()
    }

    /// Small reservation factory used by workflow tests.
    fn sample_reservation(
        name: &str,
        first_name: &str,
        locality: &str,
        phone: &str,
        apples_kg: f64,
        season_year: i32,
    ) -> NewReservation {
        NewReservation {
            name: name.to_string(),
            first_name: first_name.to_string(),
            locality: locality.to_string(),
            phone: phone.to_string(),
            apples_kg,
            liters_reserved: 0.0,
            liters_picked_up: 0.0,
            credit_liters_total: 0.0,
            credit_liters_used: 0.0,
            returned_bottles: 0,
            returned_boxes: 0,
            returned_caissons: 0,
            status: "pending".to_string(),
            already_called: "no".to_string(),
            notes: Some(format!("note for {name}")),
            season_year,
        }
    }

    /// Build a storable transaction from calculation input and persisted result fields.
    fn transaction_from_input(
        input: CalculationInput,
        reservation_id: Option<i32>,
        returned_bottles: i32,
        returned_boxes: i32,
        returned_caissons: i32,
        requested_containers: i32,
    ) -> NewTransaction {
        let apples_kg = input.apples_kg;
        let requested_liters_boiled = input.requested_liters_boiled;
        let requested_liters_fresh = input.requested_liters_fresh;
        let own_canister_fresh_liters = input.own_canister_fresh_liters;
        let container_type = input.container_type.clone();
        let sell_leftover_apples = input.sell_leftover_apples;
        let credit_liters_available = input.credit_liters_available;

        let result = perform_calculation(CalculationInput {
            apples_kg,
            returned_bottles: returned_bottles as u32,
            returned_boxes: returned_boxes as u32,
            returned_caissons: returned_caissons as u32,
            requested_liters_boiled,
            requested_liters_fresh,
            own_canister_fresh_liters,
            requested_containers: requested_containers as u32,
            container_type: container_type.clone(),
            sell_leftover_apples,
            credit_liters_available,
        });

        NewTransaction {
            apples_kg,
            returned_bottles,
            returned_boxes,
            returned_caissons,
            requested_liters_boiled: requested_liters_boiled as i32,
            requested_liters_fresh: requested_liters_fresh as i32,
            own_canister_fresh_liters,
            requested_containers,
            container_type,
            sell_leftover_apples,
            final_price: result.final_price,
            payment_status: if result.final_price < 0.0 {
                "reimbursed".to_string()
            } else {
                "paid".to_string()
            },
            reference_id: None,
            notes: Some("test transaction".to_string()),
            reservation_id,
            boiled_with_apples: result.boiled_with_apples as i32,
            boiled_without_apples: result.boiled_without_apples as i32,
            fresh_with_apples: result.fresh_with_apples as i32,
            fresh_without_apples: result.fresh_without_apples as i32,
            bottle_diff: result.bottle_diff,
            container_diff: result.container_diff,
            apple_income: result.apple_income,
            total_cider_cost: result.total_cider_cost,
            fresh_canister_with_apples: result.fresh_canister_with_apples,
            fresh_canister_without_apples: result.fresh_canister_without_apples,
            juice_cost_with_apples_boiled: result.juice_cost_with_apples_boiled,
            juice_cost_without_apples_boiled: result.juice_cost_without_apples_boiled,
            juice_cost_with_apples_fresh: result.juice_cost_with_apples_fresh,
            juice_cost_without_apples_fresh: result.juice_cost_without_apples_fresh,
            bottle_deposit_charge: result.bottle_deposit_charge,
            bottle_deposit_reimburse: result.bottle_deposit_reimburse,
            container_deposit_charge: result.container_deposit_charge,
            container_deposit_reimburse_boxes: result.container_deposit_reimburse_boxes,
            container_deposit_reimburse_caissons: result.container_deposit_reimburse_caissons,
            vat_rate_juice: result.vat_rate_juice,
            vat_amount_juice_included: result.vat_amount_juice_included,
        }
    }

    /// Standard small sale used by tests that do not need special pricing behavior.
    fn simple_input() -> CalculationInput {
        CalculationInput {
            apples_kg: 0.0,
            returned_bottles: 0,
            returned_boxes: 0,
            returned_caissons: 0,
            requested_liters_boiled: 2,
            requested_liters_fresh: 1,
            own_canister_fresh_liters: 0.0,
            requested_containers: 0,
            container_type: "box".to_string(),
            sell_leftover_apples: false,
            credit_liters_available: 0.0,
        }
    }

    #[test]
    fn reservation_workflow_supports_create_update_lookup_search_and_filters() {
        let db = test_db();
        db.add_season(2030, false).unwrap();
        db.add_season(2031, false).unwrap();

        let with_apples_id = db
            .add_reservation(sample_reservation(
                "Miller",
                "Anna",
                "Ettelbruck",
                "1111",
                12.0,
                2030,
            ))
            .unwrap() as i32;
        db.add_reservation(sample_reservation(
            "Weber", "Luca", "Wiltz", "2222", 0.0, 2030,
        ))
        .unwrap();
        db.add_reservation(sample_reservation(
            "Schmit", "Lea", "Diekirch", "3333", 8.0, 2031,
        ))
        .unwrap();

        let mut updated = sample_reservation("Miller", "Anja", "Ettelbruck", "9999", 15.0, 2030);
        updated.already_called = "yes".to_string();
        updated.status = "ready".to_string();
        updated.liters_reserved = 42.0;
        updated.notes = Some("updated reservation".to_string());
        db.update_reservation(with_apples_id, updated).unwrap();

        let reservation = db.get_reservation_by_id(with_apples_id).unwrap().unwrap();
        assert_eq!(reservation.first_name, "Anja");
        assert_eq!(reservation.phone, "9999");
        assert_eq!(reservation.status, "ready");
        assert_eq!(reservation.already_called, "yes");
        approx_eq(reservation.apples_kg, 15.0);
        approx_eq(reservation.liters_reserved, 42.0);

        let search_hits = db.search_reservations("9999").unwrap();
        assert_eq!(search_hits.len(), 1);
        assert_eq!(search_hits[0].id, with_apples_id);

        let filtered_search = db
            .search_reservations_filtered("Miller", Some("with_apples"), Some(2030))
            .unwrap();
        assert_eq!(filtered_search.len(), 1);
        assert_eq!(filtered_search[0].id, with_apples_id);

        let with_apples = db.get_reservations_filtered("with_apples", 2030).unwrap();
        assert_eq!(with_apples.len(), 1);
        assert_eq!(with_apples[0].id, with_apples_id);

        let without_apples = db
            .get_reservations_filtered("without_apples", 2030)
            .unwrap();
        assert_eq!(without_apples.len(), 1);
        assert_eq!(without_apples[0].name, "Weber");
    }

    #[test]
    fn transaction_without_reservation_is_stored_and_returned_for_the_day() {
        let db = test_db();
        let transaction = transaction_from_input(simple_input(), None, 0, 0, 0, 0);

        let transaction_id = db.add_transaction(transaction).unwrap() as i32;
        let transactions = db.get_transactions_by_date(&today_key()).unwrap();

        assert_eq!(transactions.len(), 1);
        let stored = transactions
            .iter()
            .find(|tx| tx.id == transaction_id)
            .unwrap();
        assert_eq!(stored.reservation_id, None);
        approx_eq(stored.final_price, 5.55);
        approx_eq(stored.total_cider_cost, 5.10);
        assert_eq!(stored.requested_liters_boiled, 2);
        assert_eq!(stored.requested_liters_fresh, 1);
    }

    #[test]
    fn transaction_with_reservation_updates_linked_reservation_state() {
        let db = test_db();
        db.add_season(2032, false).unwrap();
        let reservation_id = db
            .add_reservation(sample_reservation(
                "Dupont", "Mia", "Clervaux", "4444", 0.0, 2032,
            ))
            .unwrap() as i32;

        let input = CalculationInput {
            apples_kg: 20.0,
            returned_bottles: 1,
            returned_boxes: 1,
            returned_caissons: 0,
            requested_liters_boiled: 4,
            requested_liters_fresh: 2,
            own_canister_fresh_liters: 1.5,
            requested_containers: 1,
            container_type: "box".to_string(),
            sell_leftover_apples: false,
            credit_liters_available: 0.0,
        };
        let transaction = transaction_from_input(input, Some(reservation_id), 1, 1, 0, 1);

        db.add_transaction(transaction).unwrap();

        let reservation = db.get_reservation_by_id(reservation_id).unwrap().unwrap();
        approx_eq(reservation.liters_picked_up, 7.5);
        approx_eq(reservation.credit_liters_total, 12.0);
        approx_eq(reservation.credit_liters_used, 7.5);
        approx_eq(reservation.apples_kg, 20.0);
        assert_eq!(reservation.returned_bottles, 1);
        assert_eq!(reservation.returned_boxes, 1);
        assert_eq!(reservation.returned_caissons, 0);
    }

    #[test]
    fn storno_creates_reversal_marks_original_and_prevents_double_storno() {
        let db = test_db();
        db.add_season(2033, false).unwrap();
        let reservation_id = db
            .add_reservation(sample_reservation(
                "Hoffmann", "Noa", "Vianden", "5555", 0.0, 2033,
            ))
            .unwrap() as i32;

        let input = CalculationInput {
            apples_kg: 20.0,
            returned_bottles: 2,
            returned_boxes: 0,
            returned_caissons: 1,
            requested_liters_boiled: 3,
            requested_liters_fresh: 1,
            own_canister_fresh_liters: 2.0,
            requested_containers: 1,
            container_type: "caisson".to_string(),
            sell_leftover_apples: false,
            credit_liters_available: 0.0,
        };
        let transaction = transaction_from_input(input, Some(reservation_id), 2, 0, 1, 1);
        let original_id = db.add_transaction(transaction).unwrap() as i32;

        let storno_id = db.storno_transaction(original_id).unwrap() as i32;

        let transactions = db.get_transactions_by_date(&today_key()).unwrap();
        assert_eq!(transactions.len(), 2);

        let original = transactions.iter().find(|tx| tx.id == original_id).unwrap();
        assert!(!original.is_storno);
        assert_eq!(original.stornoed_by_id, Some(storno_id));

        let storno = transactions.iter().find(|tx| tx.id == storno_id).unwrap();
        assert!(storno.is_storno);
        assert_eq!(storno.storno_of_id, Some(original_id));
        approx_eq(storno.final_price, -original.final_price);
        approx_eq(storno.total_cider_cost, -original.total_cider_cost);

        let second_try = db.storno_transaction(original_id);
        assert!(second_try.is_err());
        assert!(second_try.err().unwrap().contains("already been stornoed"));

        let reservation = db.get_reservation_by_id(reservation_id).unwrap().unwrap();
        approx_eq(reservation.liters_picked_up, 0.0);
        approx_eq(reservation.credit_liters_total, 0.0);
        approx_eq(reservation.credit_liters_used, 0.0);
        approx_eq(reservation.apples_kg, 0.0);
        assert_eq!(reservation.returned_bottles, 0);
        assert_eq!(reservation.returned_boxes, 0);
        assert_eq!(reservation.returned_caissons, 0);

        let total_final_price: f64 = transactions.iter().map(|tx| tx.final_price).sum();
        let total_cider_cost: f64 = transactions.iter().map(|tx| tx.total_cider_cost).sum();
        let total_liters_delta: f64 = transactions
            .iter()
            .map(|tx| tx.reservation_liters_delta)
            .sum();
        approx_eq(total_final_price, 0.0);
        approx_eq(total_cider_cost, 0.0);
        approx_eq(total_liters_delta, 0.0);
    }

    #[test]
    fn daily_totals_for_one_simple_transaction_match_expected_values() {
        let db = test_db();
        let transaction = transaction_from_input(simple_input(), None, 0, 0, 0, 0);
        db.add_transaction(transaction).unwrap();

        let transactions = db.get_transactions_by_date(&today_key()).unwrap();
        let total_final_price: f64 = transactions.iter().map(|tx| tx.final_price).sum();
        let total_cider_cost: f64 = transactions.iter().map(|tx| tx.total_cider_cost).sum();
        let total_bottle_diff: f64 = transactions.iter().map(|tx| tx.bottle_diff).sum();

        approx_eq(total_final_price, 5.55);
        approx_eq(total_cider_cost, 5.10);
        approx_eq(total_bottle_diff, 0.45);
    }

    #[test]
    fn daily_totals_across_multiple_transactions_reservations_and_storno_stay_correct() {
        let db = test_db();
        db.add_season(2034, false).unwrap();
        let reservation_id = db
            .add_reservation(sample_reservation(
                "Klein", "Eva", "Mersch", "6666", 0.0, 2034,
            ))
            .unwrap() as i32;

        let simple = transaction_from_input(simple_input(), None, 0, 0, 0, 0);
        let original_simple_id = db.add_transaction(simple).unwrap() as i32;

        let reservation_input = CalculationInput {
            apples_kg: 10.0,
            returned_bottles: 0,
            returned_boxes: 0,
            returned_caissons: 0,
            requested_liters_boiled: 2,
            requested_liters_fresh: 0,
            own_canister_fresh_liters: 0.0,
            requested_containers: 0,
            container_type: "box".to_string(),
            sell_leftover_apples: false,
            credit_liters_available: 0.0,
        };
        let reservation_tx =
            transaction_from_input(reservation_input, Some(reservation_id), 0, 0, 0, 0);
        db.add_transaction(reservation_tx).unwrap();

        let returns_input = CalculationInput {
            apples_kg: 0.0,
            returned_bottles: 0,
            returned_boxes: 1,
            returned_caissons: 0,
            requested_liters_boiled: 0,
            requested_liters_fresh: 0,
            own_canister_fresh_liters: 0.0,
            requested_containers: 0,
            container_type: "box".to_string(),
            sell_leftover_apples: false,
            credit_liters_available: 0.0,
        };
        let returns_tx = transaction_from_input(returns_input, None, 0, 1, 0, 0);
        db.add_transaction(returns_tx).unwrap();

        db.storno_transaction(original_simple_id).unwrap();

        let transactions = db.get_transactions_by_date(&today_key()).unwrap();
        assert_eq!(transactions.len(), 4);

        let total_final_price: f64 = transactions.iter().map(|tx| tx.final_price).sum();
        let total_cider_cost: f64 = transactions.iter().map(|tx| tx.total_cider_cost).sum();
        let total_container_diff: f64 = transactions.iter().map(|tx| tx.container_diff).sum();
        let total_vat: f64 = transactions
            .iter()
            .map(|tx| tx.vat_amount_juice_included)
            .sum();
        let reservation_liters_total: f64 = transactions
            .iter()
            .map(|tx| tx.reservation_liters_delta)
            .sum();

        approx_eq(total_final_price, -4.70);
        approx_eq(total_cider_cost, 2.0);
        approx_eq(total_container_diff, -7.0);
        approx_eq(total_vat, 0.058252427184466014);
        approx_eq(reservation_liters_total, 2.0);

        let reservation = db.get_reservation_by_id(reservation_id).unwrap().unwrap();
        approx_eq(reservation.liters_picked_up, 2.0);
        approx_eq(reservation.credit_liters_total, 6.0);
        approx_eq(reservation.credit_liters_used, 2.0);
    }

    #[test]
    fn transaction_search_matches_ids_references_and_linked_reservation_fields() {
        let db = test_db();
        db.add_season(2035, false).unwrap();

        let reservation_id = db
            .add_reservation(sample_reservation(
                "Muller",
                "Sophie",
                "Luxembourg",
                "621234567",
                0.0,
                2035,
            ))
            .unwrap() as i32;

        let linked_tx = transaction_from_input(simple_input(), Some(reservation_id), 0, 0, 0, 0);
        let linked_tx_id = db.add_transaction(linked_tx).unwrap() as i32;

        let mut unlinked_tx = transaction_from_input(
            CalculationInput {
                apples_kg: 0.0,
                returned_bottles: 0,
                returned_boxes: 0,
                returned_caissons: 0,
                requested_liters_boiled: 1,
                requested_liters_fresh: 0,
                own_canister_fresh_liters: 0.0,
                requested_containers: 0,
                container_type: "box".to_string(),
                sell_leftover_apples: false,
                credit_liters_available: 0.0,
            },
            None,
            0,
            0,
            0,
            0,
        );
        unlinked_tx.reference_id = Some(linked_tx_id);
        let unlinked_tx_id = db.add_transaction(unlinked_tx).unwrap() as i32;

        let by_name = db.search_transactions("Muller").unwrap();
        assert_eq!(by_name.len(), 1);
        assert_eq!(by_name[0].id, linked_tx_id);

        let by_first_name = db.search_transactions("Sophie").unwrap();
        assert_eq!(by_first_name.len(), 1);
        assert_eq!(by_first_name[0].id, linked_tx_id);

        let by_phone = db.search_transactions("6212").unwrap();
        assert_eq!(by_phone.len(), 1);
        assert_eq!(by_phone[0].id, linked_tx_id);

        let by_locality = db.search_transactions("Luxem").unwrap();
        assert_eq!(by_locality.len(), 1);
        assert_eq!(by_locality[0].id, linked_tx_id);

        let by_id = db.search_transactions(&unlinked_tx_id.to_string()).unwrap();
        assert!(by_id.iter().any(|tx| tx.id == unlinked_tx_id));

        let by_reference = db.search_transactions(&linked_tx_id.to_string()).unwrap();
        assert!(by_reference.iter().any(|tx| tx.id == linked_tx_id));
        assert!(by_reference.iter().any(|tx| tx.id == unlinked_tx_id));
    }
}
