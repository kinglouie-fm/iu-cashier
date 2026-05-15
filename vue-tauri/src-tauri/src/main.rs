//! Tauri application entrypoint: wires commands and initializes the database.
//!
//! Exposes calculation, transactions, seasons, reservations, and PDF commands
//! to the frontend via `invoke()`.

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod calculations;
mod db;
mod pdf;
mod settings;
mod time;

use calculations::{perform_calculation, CalculationInput, CalculationResult};
use db::{Database, NewReservation, NewSeason, NewTransaction, Reservation, Season, Transaction};
use pdf::generate_daily_summary_pdf;
use std::fs;
use std::path::PathBuf;
use tauri::{generate_context, AppHandle, Builder, Manager, State};

/// Add a season (and optionally mark as active).
#[tauri::command]
fn add_season(season: NewSeason, db: State<Database>) -> Result<(), String> {
    db.add_season(season.season_year, season.set_active)
        .map_err(|e| e.to_string())
}

/// Set the active season (exclusive).
#[tauri::command]
fn set_active_season(year: i32, db: State<Database>) -> Result<(), String> {
    db.set_active_season(year).map_err(|e| e.to_string())
}

/// Return the active season, if any.
#[tauri::command]
fn get_active_season(db: State<Database>) -> Result<Option<Season>, String> {
    db.get_active_season().map_err(|e| e.to_string())
}

/// List all seasons (newest first).
#[tauri::command]
fn list_seasons(db: State<Database>) -> Result<Vec<Season>, String> {
    db.list_seasons().map_err(|e| e.to_string())
}

/// Calculation endpoint.
#[tauri::command]
fn calculate(input: CalculationInput) -> CalculationResult {
    perform_calculation(input)
}

/// Insert a transaction and update the linked reservation (picked_up liters).
#[tauri::command]
fn add_transaction(transaction: NewTransaction, db: State<Database>) -> Result<i64, String> {
    db.add_transaction(transaction).map_err(|e| e.to_string())
}

/// All transactions for a given `YYYY-MM-DD`.
#[tauri::command]
fn get_transactions_by_date(date: String, db: State<Database>) -> Result<Vec<Transaction>, String> {
    db.get_transactions_by_date(&date)
        .map_err(|e| e.to_string())
}

/// Search transactions globally by transaction id/reference and linked reservation fields.
#[tauri::command]
fn search_transactions(query: String, db: State<Database>) -> Result<Vec<Transaction>, String> {
    db.search_transactions(&query).map_err(|e| e.to_string())
}

/// Reverse a transaction by creating a compensating storno entry.
#[tauri::command]
fn storno_transaction(transaction_id: i32, db: State<Database>) -> Result<i64, String> {
    db.storno_transaction(transaction_id)
}

/// Generate daily summary (Tagesabrechnung) PDF for a date.
/// Returns the absolute output path.
#[tauri::command]
fn generate_pdf(date: String, db: State<Database>, app: AppHandle) -> Result<String, String> {
    let transactions = db
        .get_transactions_by_date(&date)
        .map_err(|e| e.to_string())?;

    if transactions.is_empty() {
        return Err(format!("No transactions found for date: {}", date));
    }

    backup::migrate_legacy_runtime_files(&app)?;

    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {}", e))?;
    let pdf_dir = app_data_dir.join("generated_pdfs");

    if !pdf_dir.exists() {
        fs::create_dir_all(&pdf_dir)
            .map_err(|e| format!("Failed to create PDF directory: {}", e))?;
    }

    let file_name = format!("Daily_Summary_{}.pdf", date);
    let output_path = pdf_dir.join(file_name);

    let reservation_year = date
        .get(0..4)
        .and_then(|year| year.parse::<i32>().ok())
        .or_else(|| {
            db.get_active_season()
                .ok()
                .flatten()
                .map(|season| season.season_year)
        })
        .ok_or_else(|| "Could not determine reservation season for report".to_string())?;
    let reservations = db
        .get_reservations_filtered("all", reservation_year)
        .map_err(|e| e.to_string())?;

    generate_daily_summary_pdf(transactions, reservations, &date, &output_path)
        .map_err(|e| e.to_string())?;

    Ok(output_path.to_string_lossy().to_string())
}

/// Add a reservation.
#[tauri::command]
fn add_reservation(reservation: NewReservation, db: State<Database>) -> Result<i64, String> {
    db.add_reservation(reservation).map_err(|e| e.to_string())
}

/// Update only a reservation's status.
#[tauri::command]
fn update_reservation_status(
    reservation_id: i32,
    new_status: String,
    db: State<Database>,
) -> Result<(), String> {
    db.update_reservation_status(reservation_id, &new_status)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Full-update a reservation.
#[tauri::command]
fn update_reservation(
    reservation_id: i32,
    reservation: NewReservation,
    db: State<Database>,
) -> Result<(), String> {
    db.update_reservation(reservation_id, reservation)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Filter reservations by apple status & season.
#[tauri::command]
fn get_reservations_filtered(
    apple_status: String,
    season_year: i32,
    db: State<Database>,
) -> Result<Vec<Reservation>, String> {
    db.get_reservations_filtered(&apple_status, season_year)
        .map_err(|e| e.to_string())
}

/// Search reservations with optional filters.
#[tauri::command]
fn search_reservations_filtered(
    query: String,
    apple_status: Option<String>,
    season_year: Option<i32>,
    db: State<Database>,
) -> Result<Vec<Reservation>, String> {
    db.search_reservations_filtered(&query, apple_status.as_deref(), season_year)
        .map_err(|e| e.to_string())
}

/// Get a reservation by id.
#[tauri::command]
fn get_reservation_by_id(
    reservation_id: i32,
    db: State<Database>,
) -> Result<Option<Reservation>, String> {
    db.get_reservation_by_id(reservation_id)
        .map_err(|e| e.to_string())
}

/// Plain search (no filters).
#[tauri::command]
fn search_reservations(query: String, db: State<Database>) -> Result<Vec<Reservation>, String> {
    db.search_reservations(&query).map_err(|e| e.to_string())
}

/// Admin list: all reservations.
#[tauri::command]
fn get_all_reservations(db: State<Database>) -> Result<Vec<Reservation>, String> {
    db.get_all_reservations().map_err(|e| e.to_string())
}

/// Generate a landscape PDF of reservations (excluding fulfilled), for the given
/// year and apple-status selection, sorted by `name` | `created_at` |
/// `already_called`. Returns the absolute output path.
#[tauri::command]
fn generate_reservations_pdf(
    year: i32,
    apple_status: String,
    sort_key: String,
    sort_dir: Option<String>,
    db: State<Database>,
    app: AppHandle,
) -> Result<String, String> {
    let mut items: Vec<Reservation> = db
        .get_reservations_filtered(&apple_status, year)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|r| r.status != "fulfilled")
        .collect();

    // sort
    match sort_key.as_str() {
        "name" => items.sort_by(|a, b| {
            let an = a.name.to_lowercase();
            let bn = b.name.to_lowercase();
            let ord = an.cmp(&bn);
            if ord == std::cmp::Ordering::Equal {
                a.first_name
                    .to_lowercase()
                    .cmp(&b.first_name.to_lowercase())
            } else {
                ord
            }
        }),
        "created_at" => items.sort_by(|a, b| a.created_at.cmp(&b.created_at)),
        "already_called" => items.sort_by(|a, b| a.already_called.cmp(&b.already_called)),
        _ => {}
    }

    let sort_dir = sort_dir.unwrap_or_else(|| "asc".to_string());
    if sort_dir == "desc" {
        items.reverse();
    }

    // label
    let sort_label = match sort_key.as_str() {
        "name" => format!("name ({})", sort_dir),
        "created_at" => format!("created_at ({})", sort_dir),
        "already_called" => format!("already_called ({})", sort_dir),
        _ => format!("name ({})", sort_dir),
    };

    backup::migrate_legacy_runtime_files(&app)?;

    // output path
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Could not resolve app data directory: {}", e))?;
    let pdf_dir = app_data_dir.join("generated_pdfs");
    if !pdf_dir.exists() {
        std::fs::create_dir_all(&pdf_dir)
            .map_err(|e| format!("Failed to create PDF directory: {}", e))?;
    }
    let file_name = format!(
        "Reservations_{}_{}_bis_{}.pdf",
        year,
        apple_status,
        time::timestamp_reservations()
    );
    let output_path = pdf_dir.join(file_name);

    // call the PDF generator in pdf.rs
    pdf::generate_reservations_pdf(items, year, &apple_status, &sort_label, &output_path)
        .map_err(|e| e.to_string())?;

    Ok(output_path.to_string_lossy().to_string())
}

#[tauri::command]
fn create_backup(app: AppHandle, label: Option<String>) -> Result<backup::BackupResult, String> {
    backup::create_backup(&app, label)
}

#[tauri::command]
fn get_backup_status(app: AppHandle) -> Result<backup::BackupStatus, String> {
    backup::backup_status(&app)
}

#[tauri::command]
fn set_backup_folder(app: AppHandle, folder_path: String) -> Result<backup::BackupStatus, String> {
    backup::set_backup_folder(&app, folder_path)
}

#[tauri::command]
fn reset_backup_folder(app: AppHandle) -> Result<backup::BackupStatus, String> {
    backup::reset_backup_folder(&app)
}

fn main() {
    Builder::default()
        .setup(|app| {
            // Prepare app-owned runtime storage before commands are available.
            let app_handle = app.handle();
            let app_data_dir = app_handle
                .path()
                .app_data_dir()
                .expect("Could not resolve app_data_dir");

            let db_path: PathBuf = app_data_dir.join("database.sqlite");
            let database = Database::initialize(db_path);
            app_handle.manage(database);
            backup::migrate_legacy_runtime_files(&app_handle)
                .expect("Failed to migrate legacy runtime files");
            backup::ensure_runtime_dirs(&app_handle).expect("Failed to prepare runtime folders");

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            calculate,
            add_transaction,
            get_transactions_by_date,
            search_transactions,
            storno_transaction,
            generate_pdf,
            add_reservation,
            update_reservation_status,
            update_reservation,
            get_reservation_by_id,
            search_reservations,
            get_all_reservations,
            add_season,
            set_active_season,
            get_active_season,
            list_seasons,
            get_reservations_filtered,
            search_reservations_filtered,
            generate_reservations_pdf,
            create_backup,
            get_backup_status,
            set_backup_folder,
            reset_backup_folder,
        ])
        .run(generate_context!())
        .expect("error while running tauri application");
}
