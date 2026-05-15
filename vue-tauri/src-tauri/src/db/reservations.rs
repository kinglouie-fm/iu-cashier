use super::{Database, NewReservation, Reservation};
use crate::time;
use rusqlite::{params, Row};

impl Database {
    /// Insert a reservation with timestamps.
    pub fn add_reservation(&self, r: NewReservation) -> Result<i64, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let now = time::timestamp();
        conn.execute(
            r#"
            INSERT INTO reservations (
                name, first_name, locality, phone,
                apples_kg, liters_reserved, liters_picked_up,
                credit_liters_total, credit_liters_used,
                returned_bottles, returned_boxes, returned_caissons,
                status, already_called, notes,
                season_year,
                created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4,
                    ?5, ?6, ?7,
                    ?8, ?9,
                    ?10, ?11, ?12,
                    ?13, ?14, ?15,
                    ?16,
                    ?17, ?18);
    "#,
            params![
                r.name,
                r.first_name,
                r.locality,
                r.phone,
                r.apples_kg,
                r.liters_reserved,
                r.liters_picked_up,
                r.credit_liters_total,
                r.credit_liters_used,
                r.returned_bottles,
                r.returned_boxes,
                r.returned_caissons,
                r.status,
                r.already_called,
                r.notes,
                r.season_year,
                now,
                now,
            ],
        )?;

        Ok(conn.last_insert_rowid())
    }

    /// Update only the reservation status (and `updated_at`).
    pub fn update_reservation_status(
        &self,
        reservation_id: i32,
        new_status: &str,
    ) -> Result<usize, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let now = time::timestamp();
        conn.execute(
            "UPDATE reservations SET status=?1, updated_at=?2 WHERE id=?3;",
            params![new_status, now, reservation_id],
        )
    }

    /// Full update of a reservation row.
    pub fn update_reservation(
        &self,
        reservation_id: i32,
        r: NewReservation,
    ) -> Result<usize, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let now = time::timestamp();
        let total = r.credit_liters_total.max(0.0);
        let used = r.credit_liters_used.max(0.0).min(total);
        conn.execute(
            r#"
            UPDATE reservations
            SET name=?1,
                first_name=?2,
                locality=?3,
                phone=?4,
                apples_kg=?5,
                liters_reserved=?6,
                liters_picked_up=?7,
                credit_liters_total=?8,
                credit_liters_used=?9,
                returned_bottles=?10,
                returned_boxes=?11,
                returned_caissons=?12,
                status=?13,
                already_called=?14,
                notes=?15,
                season_year=?16,
                updated_at=?17
            WHERE id=?18;
            "#,
            params![
                r.name,
                r.first_name,
                r.locality,
                r.phone,
                r.apples_kg,
                r.liters_reserved,
                r.liters_picked_up,
                total,
                used,
                r.returned_bottles,
                r.returned_boxes,
                r.returned_caissons,
                r.status,
                r.already_called,
                r.notes,
                r.season_year,
                now,
                reservation_id
            ],
        )
    }

    /// Get a reservation by id.
    pub fn get_reservation_by_id(
        &self,
        reservation_id: i32,
    ) -> Result<Option<Reservation>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, first_name, locality, phone, apples_kg, liters_reserved,
                   liters_picked_up, credit_liters_total,
                   credit_liters_used, returned_bottles, returned_boxes, returned_caissons,
                   status, already_called, notes,
                   season_year,
                   created_at, updated_at
            FROM reservations
            WHERE id=?1;
            "#,
        )?;

        let mut rows = stmt.query([reservation_id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Reservation {
                id: row.get(0)?,
                name: row.get(1)?,
                first_name: row.get(2)?,
                locality: row.get(3)?,
                phone: row.get(4)?,
                apples_kg: row.get(5)?,
                liters_reserved: row.get(6)?,
                liters_picked_up: row.get(7)?,

                credit_liters_total: row.get(8)?,
                credit_liters_used: row.get(9)?,

                returned_bottles: row.get(10)?,
                returned_boxes: row.get(11)?,
                returned_caissons: row.get(12)?,
                status: row.get(13)?,
                already_called: row.get(14)?,
                notes: row.get(15)?,
                season_year: row.get(16)?,
                created_at: row.get(17)?,
                updated_at: row.get(18)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// Filter reservations by `season_year` and apple status.
    pub fn get_reservations_filtered(
        &self,
        apple_status: &str,
        season_year: i32,
    ) -> Result<Vec<Reservation>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut sql = String::from(
            r#"
            SELECT id, name, first_name, locality, phone, apples_kg, liters_reserved,
                   liters_picked_up, credit_liters_total,
                   credit_liters_used, returned_bottles, returned_boxes, returned_caissons,
                   status, already_called, notes,
                   season_year,
                   created_at, updated_at
            FROM reservations
            "#,
        );

        sql.push_str(" WHERE season_year = ?1");
        match apple_status {
            "with_apples" => sql.push_str(" AND apples_kg > 0"),
            "without_apples" => sql.push_str(" AND apples_kg = 0"),
            _ => {}
        }
        sql.push_str(
            " ORDER BY CASE WHEN apples_kg > 0 THEN 0 ELSE 1 END, name COLLATE NOCASE ASC, first_name COLLATE NOCASE ASC;",
        );

        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params![season_year], row_to_reservation)?;
        rows.collect()
    }

    /// Search reservations by name/first_name/phone/locality (no apple-status/season filter).
    pub fn search_reservations(&self, query: &str) -> Result<Vec<Reservation>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let pattern = format!("%{}%", query);

        let mut stmt = conn.prepare(
            r#"
        SELECT id, name, first_name, locality, phone, apples_kg, liters_reserved,
               liters_picked_up, credit_liters_total,
               credit_liters_used, returned_bottles, returned_boxes, returned_caissons,
               status, already_called, notes,
               season_year,
               created_at, updated_at
        FROM reservations
        WHERE name LIKE ?1 OR first_name LIKE ?1 OR phone LIKE ?1 OR locality LIKE ?1
        ORDER BY CASE WHEN apples_kg > 0 THEN 0 ELSE 1 END, name COLLATE NOCASE ASC;
        "#,
        )?;

        let rows = stmt.query_map([pattern], row_to_reservation)?;
        rows.collect()
    }

    /// Search with optional `apple_status` and `season_year` filters.
    pub fn search_reservations_filtered(
        &self,
        query: &str,
        apple_status: Option<&str>,
        season_year: Option<i32>,
    ) -> Result<Vec<Reservation>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let pattern = format!("%{}%", query);

        let mut sql = String::from(
            r#"
            SELECT id, name, first_name, locality, phone, apples_kg, liters_reserved,
                   liters_picked_up, credit_liters_total,
                   credit_liters_used, returned_bottles, returned_boxes, returned_caissons,
                   status, already_called, notes,
                   season_year,
                   created_at, updated_at
            FROM reservations
            WHERE (name LIKE ?1 OR first_name LIKE ?1 OR phone LIKE ?1 OR locality LIKE ?1)
            "#,
        );
        if let Some(status) = apple_status {
            match status {
                "with_apples" => sql.push_str(" AND apples_kg > 0"),
                "without_apples" => sql.push_str(" AND apples_kg = 0"),
                _ => {}
            }
        }
        if season_year.is_some() {
            sql.push_str(" AND season_year = ?2");
        }
        sql.push_str(
            " ORDER BY CASE WHEN apples_kg > 0 THEN 0 ELSE 1 END, name COLLATE NOCASE ASC, first_name COLLATE NOCASE ASC;",
        );

        let mut stmt = conn.prepare(&sql)?;
        let rows = match season_year {
            Some(y) => stmt.query_map(params![pattern, y], row_to_reservation)?,
            None => stmt.query_map(params![pattern], row_to_reservation)?,
        };

        rows.collect()
    }

    /// All reservations (useful for admin lists).
    pub fn get_all_reservations(&self) -> Result<Vec<Reservation>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, first_name, locality, phone, apples_kg, liters_reserved,
                   liters_picked_up, credit_liters_total,
                   credit_liters_used, returned_bottles, returned_boxes, returned_caissons,
                   status, already_called, notes,
                   season_year,
                   created_at, updated_at
            FROM reservations
            ORDER BY CASE WHEN apples_kg > 0 THEN 0 ELSE 1 END, name COLLATE NOCASE ASC, first_name COLLATE NOCASE ASC;
            "#,
        )?;

        let rows = stmt.query_map([], row_to_reservation)?;
        rows.collect()
    }
}

/// Map a DB row into a [`Reservation`].
fn row_to_reservation(row: &Row) -> rusqlite::Result<Reservation> {
    Ok(Reservation {
        id: row.get(0)?,
        name: row.get(1)?,
        first_name: row.get(2)?,
        locality: row.get(3)?,
        phone: row.get(4)?,
        apples_kg: row.get(5)?,
        liters_reserved: row.get(6)?,
        liters_picked_up: row.get(7)?,
        credit_liters_total: row.get(8)?,
        credit_liters_used: row.get(9)?,
        returned_bottles: row.get(10)?,
        returned_boxes: row.get(11)?,
        returned_caissons: row.get(12)?,
        status: row.get(13)?,
        already_called: row.get(14)?,
        notes: row.get(15)?,
        season_year: row.get(16)?,
        created_at: row.get(17)?,
        updated_at: row.get(18)?,
    })
}
