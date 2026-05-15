use super::{Database, Season};
use rusqlite::params;

impl Database {
    /// Insert a season; optionally mark it active (exclusively).
    pub fn add_season(&self, season_year: i32, set_active: bool) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO seasons (season_year, is_active) VALUES (?1, 0);",
            params![season_year],
        )?;
        if set_active {
            self.set_active_season(season_year)?;
        }
        Ok(())
    }

    /// Make exactly one season active.
    pub fn set_active_season(&self, season_year: i32) -> Result<(), rusqlite::Error> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        tx.execute("UPDATE seasons SET is_active=0 WHERE is_active=1;", [])?;
        tx.execute(
            "UPDATE seasons SET is_active=1 WHERE season_year=?1;",
            params![season_year],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Return the currently active season, if any.
    pub fn get_active_season(&self) -> Result<Option<Season>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT season_year, is_active FROM seasons WHERE is_active=1 LIMIT 1;")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Season {
                season_year: row.get(0)?,
                is_active: row.get(1)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// List all seasons, newest first.
    pub fn list_seasons(&self) -> Result<Vec<Season>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT season_year, is_active FROM seasons ORDER BY season_year DESC;")?;
        let rows = stmt.query_map([], |row| {
            Ok(Season {
                season_year: row.get(0)?,
                is_active: row.get(1)?,
            })
        })?;
        rows.collect()
    }
}
