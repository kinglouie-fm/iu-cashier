# Backend Documentation (Tauri + Rust + SQLite)

This document describes the backend functionality exposed to the frontend (cashier UI) and the core business rules used for pricing, persistence, and PDF reporting.

---

## Overview

The backend consists of three main modules:

- **`calculations`**: Pure pricing & allocation rules (no DB access).
- **`db`**: SQLite data-access layer (schema + CRUD operations).
- **`pdf`**: Report generation (Tagesabrechnung + Reservations PDF).
- **`main`**: Tauri entrypoint wiring commands to the frontend.

Design principles:
- **Business calculations are pure** and deterministic (`calculations::perform_calculation`) to simplify testing.
- **Computed totals are persisted** in each transaction row to avoid recomputation later (especially for reporting / PDFs).
- **SQLite stores timestamps as TEXT** in `YYYY-MM-DD HH:MM:SS` (UTC).
- **VAT handling**:
  - Juice prices include **3% VAT** (gross prices).
  - Deposits (bottles/containers) have **0% VAT**.

---

## Module: `calculations`

### Purpose

Transforms UI inputs (`CalculationInput`) into a fully computed `CalculationResult`, containing:
- Allocation of liters into pricing groups (with apples vs without apples).
- Deposit differences (bottles + containers).
- Apple buyback calculation (leftover apples).
- Cost breakdown for reporting (grouped € totals and VAT included amount).

This function is intended to be called by the frontend UI before saving a transaction, so all numbers are visible and consistent.

---

### Input: `CalculationInput`

Fields originate from the cashier UI:

- `apples_kg` *(f64)*: Apples delivered in kg.
- `returned_bottles` *(u32)*: Bottles returned.
- `returned_boxes` *(u32)*: Boxes returned.
- `returned_caissons` *(u32)*: Caissons returned.
- `requested_liters_boiled` *(u32)*: Boiled liters requested (1 bottle = 1 liter).
- `requested_liters_fresh` *(u32)*: Fresh liters requested (1 bottle = 1 liter).
- `own_canister_fresh_liters` *(f64)*: Fresh juice poured into client’s own canister (fractional liters allowed).
- `requested_containers` *(u32)*: Number of containers (boxes or caissons) the customer takes.
- `container_type` *(String)*: `"box"` or `"caisson"`; controls capacity and deposit.
- `sell_leftover_apples` *(bool)*: If true, leftover apples are bought from client at a fixed kg price.

---

### Output: `CalculationResult`

#### Allocation results
- `liters_from_apples` *(u32)*: Potential liters derived from apples via **half-up rounding** of `(kg * 30 / 50)`.
- Pricing-group splits:
  - `boiled_with_apples`, `boiled_without_apples`
  - `fresh_with_apples`, `fresh_without_apples`
- Canister split (fresh only, fractional):
  - `fresh_canister_with_apples` *(f64)*
  - `fresh_canister_without_apples` *(f64)*

#### Apples + buyback
- `leftover_apples_kg` *(f64)*: Apples not needed for the requested liters (physically correct).
- `apple_income` *(f64)*: If `sell_leftover_apples=true`, money paid to client for leftover apples.

#### Container/bottle logistics
- `containers_suggested` *(u32)*: Suggested containers (based on boiled liters / container capacity).
- `leftover_bottles` *(u32)*: Remaining bottles after filling full containers.
- Deposit diffs (positive = client pays, negative = reimburse):
  - `bottle_diff` *(f64)*
  - `container_diff` *(f64)*

#### Price totals
- `total_cider_cost` *(f64)*: Juice total gross price (includes VAT).
- `final_price` *(f64)*: `juice + deposits - apple_income`, rounded to 2 decimals.

#### UI flags
- `client_pays` *(bool)*: `final_price > 0`
- `client_gets_reimbursed` *(bool)*: `final_price < 0`
- `is_even_exchange` *(bool)*: `final_price == 0`

#### Persisted detailed splits (for Tagesabrechnung)
- Juice (gross, VAT included):
  - `juice_cost_with_apples_boiled`
  - `juice_cost_without_apples_boiled`
  - `juice_cost_with_apples_fresh`
  - `juice_cost_without_apples_fresh`
- Bottle deposit split:
  - `bottle_deposit_charge` (charged for bottles taken)
  - `bottle_deposit_reimburse` (reimbursed for bottles returned)
- Container deposit split:
  - `container_deposit_charge`
  - `container_deposit_reimburse_boxes`
  - `container_deposit_reimburse_caissons`
- VAT snapshot:
  - `vat_rate_juice` (0.03)
  - `vat_amount_juice_included` (portion included within `total_cider_cost`)
  - `vat_rate_deposits` (0.00)

---

### Key Business Rules

#### 1) Liters from apples
Potential liters are computed with:
- `liters_from_apples = round((apples_kg * 30) / 50)`

This is a half-up rounding approximation used for allocation tiers.

#### 2) Allocation order
Allocation of “with apples” liters is done in this order:
1. `boiled_with_apples` (boiled first)
2. `fresh_with_apples`
3. `fresh_canister_with_apples` (fractional)

Anything not covered becomes “without apples” tiers.

#### 3) Canister rule
`own_canister_fresh_liters` is **always fresh** (never boiled) and may be fractional.

#### 4) Leftover apples are physically correct
The apples actually used are based on requested liters:
- `kg_per_liter = 50 / 30`
- `kg_needed = requested_total_liters * kg_per_liter`
- `used_apples = min(apples_kg, kg_needed)`
- `leftover_apples = apples_kg - used_apples`

If `sell_leftover_apples=true`, buyback:
- `apple_income = leftover_apples_kg * PRICE_PER_KG_APPLE`

#### 5) Deposits are calculated independently
- Bottle deposit:
  - `bottle_deposit_charge = bottles_out * bottle_price`
  - `bottle_deposit_reimburse = bottles_in * bottle_price`
  - `bottle_diff = charge - reimburse`
- Container deposit:
  - Charge is based on requested container type.
  - Reimburse is split by returned boxes + caissons.

#### 6) VAT handling
- Juice prices are gross (include 3% VAT).
- VAT included part is computed as:
  - `vat_included = gross * (rate / (1 + rate))`
- Deposits are VAT-free (0%).

---

## Module: `db` (SQLite)

### Purpose

Provides a thread-safe SQLite connection and CRUD endpoints for:
- Transactions
- Seasons
- Reservations

### DB Initialization

`Database::initialize(db_path)`:
- Creates parent directories if needed.
- Opens SQLite DB file.
- Executes schema via `execute_batch(...)`.
- Seeds a default active season (current year) if none exists.

---

### Schema

#### Table: `seasons`
- `season_year INTEGER PRIMARY KEY`
- `is_active INTEGER NOT NULL DEFAULT 0`

Rules:
- Exactly one season is typically active.
- On first run, current year is inserted and marked active if none exists.

#### Table: `transactions`

Stores cashier transactions and *persists all calculation outputs*.

Key columns:
- `id INTEGER PRIMARY KEY AUTOINCREMENT`
- `date_time TEXT NOT NULL` (UTC)
- Inputs:
  - `apples_kg`, returns (bottles/boxes/caissons), requests (boiled/fresh/canister), containers, container_type, etc.
- Totals:
  - `final_price`, `payment_status`, optional `reference_id`, `notes`, `reservation_id`
- Persisted breakdown:
  - liters splits (with/without apples)
  - canister splits
  - total cost + apple_income
  - deposit charge/reimburse splits
  - VAT snapshot fields

Foreign keys:
- `reference_id` → `transactions(id)` (links e.g. corrections)
- `reservation_id` → `reservations(id)` (links a transaction to a reservation)

#### Table: `reservations`

Stores customer reservations and progress (picked up liters).

Key columns:
- name fields, locality, phone
- `apples_kg`
- `liters_reserved`
- `liters_picked_up`
- deposit returns
- status fields + already_called flag
- `season_year` (FK to seasons)
- `period` in `('pre_opening','in_season')`
- `created_at`, `updated_at`

Index:
- `idx_reservations_period_year` on `(period, season_year)`

---

### Transactions API

#### `add_transaction(NewTransaction) -> rowid`
- Inserts a row into `transactions`.
- Uses `Utc::now()` to set `date_time`.
- Executes the transaction insert and all linked reservation updates inside one SQLite transaction.
- If `reservation_id` exists:
  - increments `reservations.liters_picked_up` by:
    - boiled liters + fresh liters + own_canister_fresh_liters
  - updates `updated_at`

#### `get_transactions_by_date(date: "YYYY-MM-DD") -> Vec<Transaction>`
- Returns all transactions matching SQLite `date(date_time)=?1`.
- Sorted newest first.

---

### Seasons API

#### `add_season(year, set_active)`
- Inserts season if missing.
- If `set_active=true`, sets this season active exclusively.

#### `set_active_season(year)`
- Transactionally sets all seasons inactive, then activates chosen year.

#### `get_active_season() -> Option<Season>`
- Returns active season if one exists.

#### `list_seasons() -> Vec<Season>`
- Lists newest first.

---

### Reservations API

#### `add_reservation(NewReservation) -> rowid`
- Inserts reservation with `created_at` and `updated_at` (UTC now).

#### `update_reservation_status(id, status)`
- Updates only `status` and `updated_at`.

#### `update_reservation(id, NewReservation)`
- Full update of all fields + updated_at.

#### `get_reservation_by_id(id) -> Option<Reservation>`
- Reads one reservation row.

#### `get_reservations_filtered(period, season_year)`
- Filters by `period` and `season_year`.
- Sorts by name + first_name case-insensitive.

#### `search_reservations(query)`
- Searches in `name`, `first_name`, `phone`, `locality` using LIKE.
- No period/season filter.

#### `search_reservations_filtered(query, period?, season_year?)`
- Same search, optionally filtered by period and/or season_year.
- Dynamically builds SQL with correct parameter order.

#### `get_all_reservations()`
- Returns all reservations sorted by name.

---

## Module: `pdf`

### Purpose

Generates printable PDFs:
- **Daily Summary (Tagesabrechnung)** grouped totals for a single date.
- **Reservations list** (landscape) filtered by season/period and sorted.

Uses `printpdf` with builtin Courier font to keep alignment stable.

---

### Daily Summary PDF (Tagesabrechnung)

Function:
- `generate_daily_summary_pdf(transactions, date, output_path)`

Behavior:
1. **Computes day totals** from persisted fields (audit-safe).
2. Determines print time (`Bis`) using local time (like old system).
3. Computes time range based on first/last transaction time.
4. Creates receipt-style text layout (monospace).
5. Saves an A4 portrait PDF.

Grouped sections:
- **SAFT (MwSt 3%)**
  - 4 groups:
    - Boiled with apples
    - Boiled without apples
    - Fresh with apples (includes canister liters)
    - Fresh without apples (includes canister liters)
  - Shows totals in € and liters.
  - Shows VAT summary:
    - gross, net, included VAT amount
- **PFAND / GEBINDE (MwSt 0%)**
  - Bottles: sales vs returns (negative line display)
  - Boxes: sales vs returns
  - Caissons: sales vs returns
  - Shows deposit net effect.
- **Optional apple buyback**
  - Listed as a deduction line if > 0.
- **TOTAL (Brutto)**

Internal helper:
- `compute_day_totals(transactions)` builds totals from each transaction:
  - liters by group
  - € sales by group
  - deposits split by type and returns
  - apple buyback total
  - final gross total

---

### Reservations PDF

Function:
- `generate_reservations_pdf(items, year, period_mode, sort_label, output_path)`

Behavior:
- Creates **A4 landscape** PDF.
- Header includes year, period mode, sort label, printed time, count.
- Prints a fixed-width table:
  - Name, locality, phone
  - reserved liters, picked up liters, apples kg
  - status, called flag
- Uses `truncate()` to keep rows aligned.

---

## Module: `main` (Tauri entrypoint)

### Purpose

- Initializes the app and database in the Tauri `app_data_dir`.
- Exposes backend functions via `#[tauri::command]` for the frontend `invoke()` API.

DB location:
- `app_handle.path().app_data_dir()/database.sqlite`

PDF output location:
- `config_dir()/vue-tauri/generated_pdfs/`

---

## Tauri Commands (Frontend API)

### Calculation
- `calculate(input: CalculationInput) -> CalculationResult`
  - Pure calculation; no persistence.
  - Used by the cashier UI to preview results.

### Transactions
- `add_transaction(transaction: NewTransaction) -> i64`
  - Inserts transaction row.
  - Updates linked reservation liters if `reservation_id` exists.

- `get_transactions_by_date(date: String) -> Vec<Transaction>`
  - Returns all transactions for a calendar date.

### PDF
- `generate_pdf(date: String) -> String`
  - Loads transactions for date.
  - Fails if none found.
  - Generates Tagesabrechnung PDF.
  - Returns absolute output path.

- `generate_reservations_pdf(year, period_mode, sort_key) -> String`
  - Collects reservations by season year + period selection:
    - `"in_season"`, `"pre_opening"`, `"both"`
  - Excludes `status == "fulfilled"`.
  - Sorting:
    - `"name"`: name + first_name
    - `"created_at"`: chronological
    - `"already_called"`: `"no"` before `"yes"`
  - Writes landscape PDF and returns absolute output path.

### Reservations
- `add_reservation(reservation: NewReservation) -> i64`
- `update_reservation_status(reservation_id, new_status)`
- `update_reservation(reservation_id, reservation)`
- `get_reservation_by_id(reservation_id) -> Option<Reservation>`
- `get_reservations_filtered(period, season_year) -> Vec<Reservation>`
- `search_reservations(query) -> Vec<Reservation>`
- `search_reservations_filtered(query, period?, season_year?) -> Vec<Reservation>`
- `get_all_reservations() -> Vec<Reservation>`

### Seasons
- `add_season(season: NewSeason)`
- `set_active_season(year)`
- `get_active_season() -> Option<Season>`
- `list_seasons() -> Vec<Season>`

---

## Data Integrity Notes

- Transaction totals are persisted to guarantee that reports remain stable even if pricing rules change later.
- VAT on juice is stored as a snapshot field (`vat_rate_juice`, `vat_amount_juice_included`) for auditability.
- Deposits have 0% VAT by design.
- Reservation “picked up liters” is incremented automatically when transactions reference a reservation.

---

## Expected Frontend Flow (Cashier)

1. Frontend gathers inputs.
2. Frontend calls:
   - `invoke("calculate", { input })`
3. UI shows computed splits and total.
4. When confirmed:
   - frontend posts a `NewTransaction` that includes persisted breakdown fields from the calculation result.
5. Backend inserts transaction and updates reservation pickup liters (if linked).

---

## Reporting Flow

### Tagesabrechnung
- frontend selects a date (`YYYY-MM-DD`)
- calls:
  - `invoke("generate_pdf", { date })`
- backend:
  - loads all transactions for that date
  - computes grouped totals from persisted fields
  - produces PDF with stable formatting

### Reservations PDF
- frontend selects year + period_mode + sort_key
- calls:
  - `invoke("generate_reservations_pdf", { year, period_mode, sort_key })`
- backend:
  - collects non-fulfilled reservations
  - sorts them
  - produces landscape PDF

---
