use crate::time;
use rusqlite::{params, Connection};

pub(super) fn create_schema_and_seed(conn: &Connection) {
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys=ON;

        /* Seasons: year + active flag (no dates needed) */
        CREATE TABLE IF NOT EXISTS seasons (
            season_year INTEGER PRIMARY KEY,
            is_active   INTEGER NOT NULL DEFAULT 0
        );

        /* Transactions */
        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date_time TEXT NOT NULL,
            apples_kg REAL NOT NULL,
            returned_bottles INTEGER NOT NULL,
            returned_boxes INTEGER NOT NULL,
            returned_caissons INTEGER NOT NULL DEFAULT 0,
            requested_liters_boiled INTEGER NOT NULL,
            requested_liters_fresh INTEGER NOT NULL,
            own_canister_fresh_liters REAL NOT NULL DEFAULT 0,
            requested_containers INTEGER NOT NULL DEFAULT 0,
            container_type TEXT NOT NULL DEFAULT 'box',
            sell_leftover_apples BOOLEAN NOT NULL,
            final_price REAL NOT NULL,
            payment_status TEXT NOT NULL,
            reference_id INTEGER,
            notes TEXT,
            reservation_id INTEGER,

            /* NEW breakdown fields */
            boiled_with_apples INTEGER NOT NULL DEFAULT 0,
            boiled_without_apples INTEGER NOT NULL DEFAULT 0,
            fresh_with_apples INTEGER NOT NULL DEFAULT 0,
            fresh_without_apples INTEGER NOT NULL DEFAULT 0,

            fresh_canister_with_apples REAL NOT NULL DEFAULT 0,
            fresh_canister_without_apples REAL NOT NULL DEFAULT 0,

            bottle_diff REAL NOT NULL DEFAULT 0,
            container_diff REAL NOT NULL DEFAULT 0,
            apple_income REAL NOT NULL DEFAULT 0,
            total_cider_cost REAL NOT NULL DEFAULT 0,

            juice_cost_with_apples_boiled REAL NOT NULL DEFAULT 0,
            juice_cost_without_apples_boiled REAL NOT NULL DEFAULT 0,
            juice_cost_with_apples_fresh REAL NOT NULL DEFAULT 0,
            juice_cost_without_apples_fresh REAL NOT NULL DEFAULT 0,

            bottle_deposit_charge REAL NOT NULL DEFAULT 0,
            bottle_deposit_reimburse REAL NOT NULL DEFAULT 0,
            container_deposit_charge REAL NOT NULL DEFAULT 0,
            container_deposit_reimburse_boxes REAL NOT NULL DEFAULT 0,
            container_deposit_reimburse_caissons REAL NOT NULL DEFAULT 0,

            vat_rate_juice REAL NOT NULL DEFAULT 0.03,
            vat_amount_juice_included REAL NOT NULL DEFAULT 0,

            is_storno INTEGER NOT NULL DEFAULT 0,
            storno_of_id INTEGER,
            stornoed_by_id INTEGER,
            reservation_liters_delta REAL NOT NULL DEFAULT 0,
            reservation_credit_total_delta REAL NOT NULL DEFAULT 0,
            reservation_credit_used_delta REAL NOT NULL DEFAULT 0,

            FOREIGN KEY(reference_id) REFERENCES transactions(id),
            FOREIGN KEY(reservation_id) REFERENCES reservations(id),
            FOREIGN KEY(storno_of_id) REFERENCES transactions(id),
            FOREIGN KEY(stornoed_by_id) REFERENCES transactions(id)
        );

        /* Reservations */
        CREATE TABLE IF NOT EXISTS reservations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            first_name TEXT,
            locality TEXT NOT NULL,
            phone TEXT NOT NULL,
            apples_kg REAL NOT NULL,
            liters_reserved REAL NOT NULL,
            liters_picked_up REAL NOT NULL DEFAULT 0,
            credit_liters_total REAL NOT NULL DEFAULT 0,
            credit_liters_used  REAL NOT NULL DEFAULT 0,
            returned_bottles INTEGER NOT NULL,
            returned_boxes INTEGER NOT NULL,
            returned_caissons INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL,
            already_called TEXT NOT NULL DEFAULT 'no' CHECK (already_called IN ('no','yes')),
            notes TEXT,
            season_year INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY(season_year) REFERENCES seasons(season_year)
        );

        /* Helpful index to filter by season and apple status */
        CREATE INDEX IF NOT EXISTS idx_reservations_season_apples
            ON reservations(season_year, apples_kg);
        "#,
    )
    .expect("Failed to create or update tables");

    ensure_column(
        conn,
        "transactions",
        "is_storno",
        "is_storno INTEGER NOT NULL DEFAULT 0",
    );
    ensure_column(conn, "transactions", "storno_of_id", "storno_of_id INTEGER");
    ensure_column(
        conn,
        "transactions",
        "stornoed_by_id",
        "stornoed_by_id INTEGER",
    );
    ensure_column(
        conn,
        "transactions",
        "reservation_liters_delta",
        "reservation_liters_delta REAL NOT NULL DEFAULT 0",
    );
    ensure_column(
        conn,
        "transactions",
        "reservation_credit_total_delta",
        "reservation_credit_total_delta REAL NOT NULL DEFAULT 0",
    );
    ensure_column(
        conn,
        "transactions",
        "reservation_credit_used_delta",
        "reservation_credit_used_delta REAL NOT NULL DEFAULT 0",
    );

    let now_year: i32 = time::current_year();
    let active_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM seasons WHERE is_active=1;", [], |r| {
            r.get(0)
        })
        .unwrap_or(0);
    if active_count == 0 {
        // Insert current year as active season.
        conn.execute(
            "INSERT OR IGNORE INTO seasons (season_year, is_active) VALUES (?1, 1);",
            params![now_year],
        )
        .ok();
    } else {
        // Ensure current year exists (inactive) for convenience.
        conn.execute(
            "INSERT OR IGNORE INTO seasons (season_year, is_active) VALUES (?1, 0);",
            params![now_year],
        )
        .ok();
    }
}

fn ensure_column(conn: &Connection, table: &str, column: &str, definition: &str) {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({})", table))
        .expect("Failed to inspect table schema");
    let exists = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .expect("Failed to read table schema")
        .filter_map(Result::ok)
        .any(|name| name == column);

    if !exists {
        conn.execute(
            &format!("ALTER TABLE {} ADD COLUMN {}", table, definition),
            [],
        )
        .expect("Failed to migrate table schema");
    }
}
