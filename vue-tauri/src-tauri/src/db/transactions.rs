use super::{Database, NewTransaction, Transaction};
use crate::time;
use rusqlite::{params, Row};

impl Database {
    /// Add a transaction and persist the calculation snapshot used for reports and receipts.
    ///
    /// When a reservation is linked, the reservation is updated with the transaction deltas
    /// for picked-up liters, apple credit, delivered apples, and returned packaging.
    pub fn add_transaction(&self, t: NewTransaction) -> Result<i64, rusqlite::Error> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        let date_time = time::timestamp();

        let (
            reservation_liters_delta,
            reservation_credit_total_delta,
            reservation_credit_used_delta,
        ) = reservation_deltas_for_transaction(&t);

        tx.execute(
            r#"
            INSERT INTO transactions (
                date_time, apples_kg, returned_bottles, returned_boxes, returned_caissons,
                requested_liters_boiled, requested_liters_fresh, own_canister_fresh_liters, requested_containers, container_type,
                sell_leftover_apples, final_price, payment_status, reference_id, notes, reservation_id,
                boiled_with_apples, boiled_without_apples, fresh_with_apples, fresh_without_apples,
                bottle_diff, container_diff, apple_income, total_cider_cost,
                fresh_canister_with_apples, fresh_canister_without_apples,
                juice_cost_with_apples_boiled, juice_cost_without_apples_boiled,
                juice_cost_with_apples_fresh, juice_cost_without_apples_fresh,
                bottle_deposit_charge, bottle_deposit_reimburse,
                container_deposit_charge, container_deposit_reimburse_boxes, container_deposit_reimburse_caissons,
                vat_rate_juice, vat_amount_juice_included,
                is_storno, storno_of_id, stornoed_by_id,
                reservation_liters_delta, reservation_credit_total_delta, reservation_credit_used_delta
            )
            VALUES (
                ?1, ?2, ?3, ?4, ?5,
                ?6, ?7, ?8, ?9, ?10,
                ?11, ?12, ?13, ?14, ?15, ?16,
                ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24,
                ?25, ?26,
                ?27, ?28,
                ?29, ?30,
                ?31, ?32,
                ?33, ?34, ?35,
                ?36, ?37,
                ?38, ?39, ?40,
                ?41, ?42, ?43
            );
            "#,
            params![
                date_time,
                t.apples_kg,
                t.returned_bottles,
                t.returned_boxes,
                t.returned_caissons,
                t.requested_liters_boiled,
                t.requested_liters_fresh,
                t.own_canister_fresh_liters,
                t.requested_containers,
                t.container_type,
                t.sell_leftover_apples,
                t.final_price,
                t.payment_status,
                t.reference_id,
                t.notes,
                t.reservation_id,
                // breakdown
                t.boiled_with_apples,
                t.boiled_without_apples,
                t.fresh_with_apples,
                t.fresh_without_apples,
                t.bottle_diff,
                t.container_diff,
                t.apple_income,
                t.total_cider_cost,
                // new fields
                t.fresh_canister_with_apples,
                t.fresh_canister_without_apples,
                t.juice_cost_with_apples_boiled,
                t.juice_cost_without_apples_boiled,
                t.juice_cost_with_apples_fresh,
                t.juice_cost_without_apples_fresh,
                t.bottle_deposit_charge,
                t.bottle_deposit_reimburse,
                t.container_deposit_charge,
                t.container_deposit_reimburse_boxes,
                t.container_deposit_reimburse_caissons,
                t.vat_rate_juice,
                t.vat_amount_juice_included,
                false,
                Option::<i32>::None,
                Option::<i32>::None,
                reservation_liters_delta,
                reservation_credit_total_delta,
                reservation_credit_used_delta,
            ],
        )?;

        let row_id = tx.last_insert_rowid();

        if let Some(res_id) = t.reservation_id {
            tx.execute(
                r#"
                UPDATE reservations
                SET liters_picked_up = liters_picked_up + ?1,
                    updated_at       = ?2
                WHERE id = ?3;
                "#,
                params![reservation_liters_delta, date_time, res_id],
            )?;

            tx.execute(
                r#"
                UPDATE reservations
                SET credit_liters_total = credit_liters_total + ?1,
                    credit_liters_used  = credit_liters_used  + ?2,
                    updated_at          = ?3
                WHERE id = ?4;
    "#,
                params![
                    reservation_credit_total_delta,
                    reservation_credit_used_delta,
                    date_time,
                    res_id
                ],
            )?;

            tx.execute(
                r#"
                UPDATE reservations
                SET apples_kg        = apples_kg + ?1,
                    returned_bottles = returned_bottles + ?2,
                    returned_boxes   = returned_boxes + ?3,
                    returned_caissons= returned_caissons + ?4,
                    updated_at       = ?5
                WHERE id = ?6;
                "#,
                params![
                    t.apples_kg,
                    t.returned_bottles,
                    t.returned_boxes,
                    t.returned_caissons,
                    date_time,
                    res_id
                ],
            )?;
        }
        tx.commit()?;
        Ok(row_id)
    }

    /// Reverse a transaction by inserting a compensating storno row.
    ///
    /// The original row is kept for audit history, marked with `stornoed_by_id`, and the
    /// linked reservation receives the opposite deltas. Storno rows cannot be reversed again.
    pub fn storno_transaction(&self, transaction_id: i32) -> Result<i64, String> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction().map_err(|e| e.to_string())?;

        let original = {
            let mut stmt = tx
                .prepare(&transaction_select_sql("WHERE id = ?1"))
                .map_err(|e| e.to_string())?;
            stmt.query_row(params![transaction_id], row_to_transaction)
                .map_err(|e| e.to_string())?
        };

        if original.is_storno {
            return Err("Storno entries cannot be reversed again.".to_string());
        }
        if original.stornoed_by_id.is_some() {
            return Err("Transaction has already been stornoed.".to_string());
        }

        let now = time::timestamp();
        let notes = Some(format!(
            "Storno of transaction {} created at {}",
            original.id, now
        ));

        tx.execute(
            r#"
            INSERT INTO transactions (
                date_time, apples_kg, returned_bottles, returned_boxes, returned_caissons,
                requested_liters_boiled, requested_liters_fresh, own_canister_fresh_liters, requested_containers, container_type,
                sell_leftover_apples, final_price, payment_status, reference_id, notes, reservation_id,
                boiled_with_apples, boiled_without_apples, fresh_with_apples, fresh_without_apples,
                bottle_diff, container_diff, apple_income, total_cider_cost,
                fresh_canister_with_apples, fresh_canister_without_apples,
                juice_cost_with_apples_boiled, juice_cost_without_apples_boiled,
                juice_cost_with_apples_fresh, juice_cost_without_apples_fresh,
                bottle_deposit_charge, bottle_deposit_reimburse,
                container_deposit_charge, container_deposit_reimburse_boxes, container_deposit_reimburse_caissons,
                vat_rate_juice, vat_amount_juice_included,
                is_storno, storno_of_id, stornoed_by_id,
                reservation_liters_delta, reservation_credit_total_delta, reservation_credit_used_delta
            )
            VALUES (
                ?1, ?2, ?3, ?4, ?5,
                ?6, ?7, ?8, ?9, ?10,
                ?11, ?12, ?13, ?14, ?15, ?16,
                ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24,
                ?25, ?26,
                ?27, ?28,
                ?29, ?30,
                ?31, ?32,
                ?33, ?34, ?35,
                ?36, ?37,
                ?38, ?39, ?40,
                ?41, ?42, ?43
            );
            "#,
            params![
                original.date_time,
                -original.apples_kg,
                -original.returned_bottles,
                -original.returned_boxes,
                -original.returned_caissons,
                -original.requested_liters_boiled,
                -original.requested_liters_fresh,
                -original.own_canister_fresh_liters,
                -original.requested_containers,
                original.container_type,
                original.sell_leftover_apples,
                -original.final_price,
                "storno",
                Some(original.id),
                notes,
                original.reservation_id,
                -original.boiled_with_apples,
                -original.boiled_without_apples,
                -original.fresh_with_apples,
                -original.fresh_without_apples,
                -original.bottle_diff,
                -original.container_diff,
                -original.apple_income,
                -original.total_cider_cost,
                -original.fresh_canister_with_apples,
                -original.fresh_canister_without_apples,
                -original.juice_cost_with_apples_boiled,
                -original.juice_cost_without_apples_boiled,
                -original.juice_cost_with_apples_fresh,
                -original.juice_cost_without_apples_fresh,
                -original.bottle_deposit_charge,
                -original.bottle_deposit_reimburse,
                -original.container_deposit_charge,
                -original.container_deposit_reimburse_boxes,
                -original.container_deposit_reimburse_caissons,
                original.vat_rate_juice,
                -original.vat_amount_juice_included,
                true,
                Some(original.id),
                Option::<i32>::None,
                -original.reservation_liters_delta,
                -original.reservation_credit_total_delta,
                -original.reservation_credit_used_delta,
            ],
        )
        .map_err(|e| e.to_string())?;

        let storno_id = tx.last_insert_rowid();
        tx.execute(
            "UPDATE transactions SET stornoed_by_id = ?1 WHERE id = ?2;",
            params![storno_id, original.id],
        )
        .map_err(|e| e.to_string())?;

        if let Some(reservation_id) = original.reservation_id {
            tx.execute(
                r#"
                UPDATE reservations
                SET liters_picked_up = liters_picked_up + ?1,
                    credit_liters_total = credit_liters_total + ?2,
                    credit_liters_used = credit_liters_used + ?3,
                    apples_kg = apples_kg + ?4,
                    returned_bottles = returned_bottles + ?5,
                    returned_boxes = returned_boxes + ?6,
                    returned_caissons = returned_caissons + ?7,
                    updated_at = ?8
                WHERE id = ?9;
                "#,
                params![
                    -original.reservation_liters_delta,
                    -original.reservation_credit_total_delta,
                    -original.reservation_credit_used_delta,
                    -original.apples_kg,
                    -original.returned_bottles,
                    -original.returned_boxes,
                    -original.returned_caissons,
                    now,
                    reservation_id
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.commit().map_err(|e| e.to_string())?;
        Ok(storno_id)
    }

    /// All transactions for a given `YYYY-MM-DD` (descending by time).
    pub fn get_transactions_by_date(
        &self,
        date: &str,
    ) -> Result<Vec<Transaction>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&transaction_select_sql(
            "WHERE date(date_time) = ?1 ORDER BY date_time DESC",
        ))?;

        let rows = stmt.query_map([date], row_to_transaction)?;

        rows.collect()
    }

    /// Search transactions globally by transaction id / reference id and, when linked,
    /// reservation name / first_name / phone / locality.
    pub fn search_transactions(&self, query: &str) -> Result<Vec<Transaction>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let pattern = format!("%{}%", query.trim());

        let mut stmt = conn.prepare(&format!(
            r#"
            SELECT
                t.id, t.date_time, t.apples_kg, t.returned_bottles, t.returned_boxes, t.returned_caissons,
                t.requested_liters_boiled, t.requested_liters_fresh, t.own_canister_fresh_liters,
                t.requested_containers, t.container_type,
                t.sell_leftover_apples, t.final_price, t.payment_status, t.reference_id, t.notes, t.reservation_id,

                t.boiled_with_apples, t.boiled_without_apples, t.fresh_with_apples, t.fresh_without_apples,
                t.bottle_diff, t.container_diff, t.apple_income, t.total_cider_cost,

                t.fresh_canister_with_apples, t.fresh_canister_without_apples,

                t.juice_cost_with_apples_boiled, t.juice_cost_without_apples_boiled,
                t.juice_cost_with_apples_fresh, t.juice_cost_without_apples_fresh,

                t.bottle_deposit_charge, t.bottle_deposit_reimburse,
                t.container_deposit_charge, t.container_deposit_reimburse_boxes, t.container_deposit_reimburse_caissons,

                t.vat_rate_juice, t.vat_amount_juice_included,
                t.is_storno, t.storno_of_id, t.stornoed_by_id,
                t.reservation_liters_delta, t.reservation_credit_total_delta, t.reservation_credit_used_delta
            FROM transactions t
            LEFT JOIN reservations r ON r.id = t.reservation_id
            WHERE CAST(t.id AS TEXT) LIKE ?1
               OR CAST(COALESCE(t.reference_id, '') AS TEXT) LIKE ?1
               OR r.name LIKE ?1
               OR r.first_name LIKE ?1
               OR r.phone LIKE ?1
               OR r.locality LIKE ?1
            ORDER BY t.date_time DESC;
            "#
        ))?;

        let rows = stmt.query_map(params![pattern], row_to_transaction)?;

        rows.collect()
    }

    /// Fetch one transaction by id for detail views and receipt reprints.
    pub fn get_transaction_by_id(
        &self,
        transaction_id: i32,
    ) -> Result<Option<Transaction>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&transaction_select_sql("WHERE id = ?1 LIMIT 1"))?;

        match stmt.query_row(params![transaction_id], row_to_transaction) {
            Ok(transaction) => Ok(Some(transaction)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// Compute the exact reservation changes that a transaction applies.
///
/// These deltas are persisted so storno can reverse only the effects of this transaction,
/// even if the reservation has other edits or transactions later.
fn reservation_deltas_for_transaction(t: &NewTransaction) -> (f64, f64, f64) {
    let liters_taken = (t.requested_liters_boiled as f64)
        + (t.requested_liters_fresh as f64)
        + t.own_canister_fresh_liters;

    let liters_from_apples = ((t.apples_kg * 30.0) / 50.0).round().max(0.0);

    let positive_liters_taken = (t.requested_liters_boiled as f64)
        + (t.requested_liters_fresh as f64)
        + t.own_canister_fresh_liters.max(0.0);

    let credit_added = if t.sell_leftover_apples {
        positive_liters_taken.min(liters_from_apples)
    } else {
        liters_from_apples
    };

    let credit_used =
        (t.boiled_with_apples as f64) + (t.fresh_with_apples as f64) + t.fresh_canister_with_apples;

    (liters_taken, credit_added, credit_used)
}

/// Shared transaction SELECT list used by detail, date, and storno queries.
fn transaction_select_sql(tail: &str) -> String {
    format!(
        r#"
        SELECT
            id, date_time, apples_kg, returned_bottles, returned_boxes, returned_caissons,
            requested_liters_boiled, requested_liters_fresh, own_canister_fresh_liters,
            requested_containers, container_type,
            sell_leftover_apples, final_price, payment_status, reference_id, notes, reservation_id,

            boiled_with_apples, boiled_without_apples, fresh_with_apples, fresh_without_apples,
            bottle_diff, container_diff, apple_income, total_cider_cost,

            fresh_canister_with_apples, fresh_canister_without_apples,

            juice_cost_with_apples_boiled, juice_cost_without_apples_boiled,
            juice_cost_with_apples_fresh, juice_cost_without_apples_fresh,

            bottle_deposit_charge, bottle_deposit_reimburse,
            container_deposit_charge, container_deposit_reimburse_boxes, container_deposit_reimburse_caissons,

            vat_rate_juice, vat_amount_juice_included,
            is_storno, storno_of_id, stornoed_by_id,
            reservation_liters_delta, reservation_credit_total_delta, reservation_credit_used_delta
        FROM transactions
        {tail};
        "#
    )
}

/// Map the persisted transaction snapshot into the Rust model.
fn row_to_transaction(row: &Row) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: row.get(0)?,
        date_time: row.get(1)?,
        apples_kg: row.get(2)?,
        returned_bottles: row.get(3)?,
        returned_boxes: row.get(4)?,
        returned_caissons: row.get(5)?,
        requested_liters_boiled: row.get(6)?,
        requested_liters_fresh: row.get(7)?,
        own_canister_fresh_liters: row.get(8)?,
        requested_containers: row.get(9)?,
        container_type: row.get(10)?,
        sell_leftover_apples: row.get(11)?,
        final_price: row.get(12)?,
        payment_status: row.get(13)?,
        reference_id: row.get(14)?,
        notes: row.get(15)?,
        reservation_id: row.get(16)?,

        boiled_with_apples: row.get(17)?,
        boiled_without_apples: row.get(18)?,
        fresh_with_apples: row.get(19)?,
        fresh_without_apples: row.get(20)?,
        bottle_diff: row.get(21)?,
        container_diff: row.get(22)?,
        apple_income: row.get(23)?,
        total_cider_cost: row.get(24)?,

        fresh_canister_with_apples: row.get(25)?,
        fresh_canister_without_apples: row.get(26)?,

        juice_cost_with_apples_boiled: row.get(27)?,
        juice_cost_without_apples_boiled: row.get(28)?,
        juice_cost_with_apples_fresh: row.get(29)?,
        juice_cost_without_apples_fresh: row.get(30)?,

        bottle_deposit_charge: row.get(31)?,
        bottle_deposit_reimburse: row.get(32)?,
        container_deposit_charge: row.get(33)?,
        container_deposit_reimburse_boxes: row.get(34)?,
        container_deposit_reimburse_caissons: row.get(35)?,

        vat_rate_juice: row.get(36)?,
        vat_amount_juice_included: row.get(37)?,
        is_storno: row.get(38)?,
        storno_of_id: row.get(39)?,
        stornoed_by_id: row.get(40)?,
        reservation_liters_delta: row.get(41)?,
        reservation_credit_total_delta: row.get(42)?,
        reservation_credit_used_delta: row.get(43)?,
    })
}
