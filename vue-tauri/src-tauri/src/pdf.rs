use crate::db::Reservation;
use crate::db::Transaction;
use crate::time;
use chrono::NaiveDateTime;
use printpdf::{BuiltinFont, Mm, PdfDocument};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

/// Generate the daily cashier report PDF for one selected date.
///
/// Transactions are expected to already be date-filtered. Totals are built from
/// persisted transaction snapshots, so old reports stay consistent if pricing rules
/// change later.
pub fn generate_daily_summary_pdf(
    transactions: Vec<Transaction>,
    reservations: Vec<Reservation>,
    date: &str,
    output_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if transactions.is_empty() {
        return Err("No transactions provided".into());
    }

    // Compute report totals from persisted fields for audit-safe reporting.
    let totals = compute_day_totals(&transactions);
    let reserved = compute_reserved_juice_summary(&reservations);

    // "Bis" timestamp reflects the print time, like the old paper report.
    let printed_at = time::timestamp_minutes();

    let (first_time, last_time) = compute_time_range(&transactions);

    // Build receipt-like monospace lines so the PDF stays compact and easy to scan.
    let mut lines: Vec<String> = Vec::new();

    lines.push("CASHIER".to_string());
    lines.push("X BERICHT - Tagesabrechnung".to_string());
    lines.push(format!("Datum: {}", date));
    lines.push(format!("Bis: {}", printed_at));
    if let (Some(f), Some(l)) = (first_time.as_ref(), last_time.as_ref()) {
        lines.push(format!("Zeitraum: {}  ->  {}", f, l));
    }
    lines.push(format!("Transaktionen: {}", transactions.len()));
    lines.push("".to_string());
    lines.push("==============================================".to_string());

    // --- Open reservation summary ---
    lines.push("OFFENE RESERVATIONEN".to_string());
    lines.push("----------------------------------------------".to_string());
    lines.push(kv_line_liters(
        "Reserviert mit Aepfeln",
        reserved.with_apples,
    ));
    lines.push(kv_line_liters(
        "Reserviert ohne Aepfel",
        reserved.without_apples,
    ));
    lines.push(kv_line_liters("Reserviert Total", reserved.total));
    lines.push("".to_string());
    lines.push("==============================================".to_string());

    // --- Saft grouped ---
    lines.push("SAFT (MwSt 3%)".to_string());
    lines.push("----------------------------------------------".to_string());
    lines.push(table_header_sales_qty());
    lines.push(table_row_sales_qty(
        "JUS PAST. A POMMES",
        totals.juice_sales_boiled_with_apples,
        totals.juice_liters_boiled_with_apples,
    ));
    lines.push(table_row_sales_qty(
        "JUS PAST. S POMMES",
        totals.juice_sales_boiled_without_apples,
        totals.juice_liters_boiled_without_apples,
    ));
    lines.push(table_row_sales_qty(
        "JUS FRAIS A POMMES",
        totals.juice_sales_fresh_with_apples,
        totals.juice_liters_fresh_with_apples,
    ));
    lines.push(table_row_sales_qty(
        "JUS FRAIS S POMMES",
        totals.juice_sales_fresh_without_apples,
        totals.juice_liters_fresh_without_apples,
    ));
    lines.push("----------------------------------------------".to_string());

    // VAT summary (juice only)
    lines.push("Zwischensumme Saft".to_string());
    lines.push(kv_line_money("Saft Brutto", totals.juice_gross));
    lines.push(kv_line_money("Saft Netto", totals.juice_net));
    lines.push(kv_line_money("Enth. MwSt (3%)", totals.juice_vat_included));
    lines.push("".to_string());
    lines.push("==============================================".to_string());

    // --- Pfand grouped ---
    lines.push("PFAND / GEBINDE (MwSt 0%)".to_string());
    lines.push("----------------------------------------------".to_string());
    lines.push(table_header_deposit());
    lines.push(table_row_deposit(
        "BOUTEILLES",
        totals.bottle_sale_eur,
        totals.bottle_sale_qty,
        totals.bottle_return_eur,
        totals.bottle_return_qty,
    ));
    lines.push(table_row_deposit(
        "KISTEN",
        totals.box_sale_eur,
        totals.box_sale_qty,
        totals.box_return_eur,
        totals.box_return_qty,
    ));
    lines.push(table_row_deposit(
        "CAISSONS",
        totals.caisson_sale_eur,
        totals.caisson_sale_qty,
        totals.caisson_return_eur,
        totals.caisson_return_qty,
    ));
    lines.push("----------------------------------------------".to_string());

    lines.push("Zwischensumme Pfand".to_string());
    lines.push(kv_line_money("Pfand Verkauf", totals.deposit_sales_total));
    lines.push(kv_line_money(
        "Pfand Retouren",
        -totals.deposit_returns_total.abs(),
    ));
    lines.push(kv_line_money("Pfand +/- (Nettoeffekt)", totals.deposit_net));
    lines.push("".to_string());

    // Optional apple buyback line (still part of the final total)
    if totals.apple_buyback_total.abs() > 0.00001 {
        lines.push(kv_line_money(
            "Apfelankauf (Abzug, 0%)",
            -totals.apple_buyback_total.abs(),
        ));
        lines.push("".to_string());
    }

    lines.push("==============================================".to_string());
    lines.push(kv_line_money("TOTAL (Brutto)", totals.total_gross));
    lines.push("==============================================".to_string());

    // Render to A4 portrait. The current report is intentionally one compact page.
    let (doc, page1, layer1) = PdfDocument::new(
        format!("Tagesabrechnung {}", date),
        Mm(210.0),
        Mm(297.0),
        "Layer 1",
    );
    let layer = doc.get_page(page1).get_layer(layer1);

    let font = doc.add_builtin_font(BuiltinFont::Courier)?;

    // Layout
    let font_size = 10.0;
    let left_margin = Mm(15.0);
    let top_start = Mm(285.0); // near top
    let line_height = Mm(5.2);

    for (i, line) in lines.iter().enumerate() {
        let y = top_start - Mm((i as f32) * line_height.0);

        if y.0 < 10.0 {
            break;
        }

        layer.use_text(line, font_size, left_margin, y, &font);
    }

    let file = File::create(output_path)?;
    doc.save(&mut BufWriter::new(file))?;
    Ok(())
}

/// Aggregated values used by the daily PDF report.
#[derive(Default)]
struct DayTotals {
    // Juice liters (including canisters)
    juice_liters_boiled_with_apples: f64,
    juice_liters_boiled_without_apples: f64,
    juice_liters_fresh_with_apples: f64,
    juice_liters_fresh_without_apples: f64,

    // Juice € sales (gross, VAT included)
    juice_sales_boiled_with_apples: f64,
    juice_sales_boiled_without_apples: f64,
    juice_sales_fresh_with_apples: f64,
    juice_sales_fresh_without_apples: f64,

    // Juice VAT summary
    juice_gross: f64,
    juice_net: f64,
    juice_vat_included: f64,

    // Deposits: sales & returns
    bottle_sale_eur: f64,
    bottle_return_eur: f64,
    box_sale_eur: f64,
    box_return_eur: f64,
    caisson_sale_eur: f64,
    caisson_return_eur: f64,

    bottle_sale_qty: i64,
    bottle_return_qty: i64,
    box_sale_qty: i64,
    box_return_qty: i64,
    caisson_sale_qty: i64,
    caisson_return_qty: i64,

    deposit_sales_total: f64,
    deposit_returns_total: f64,
    deposit_net: f64,

    // Apple buyback (money paid to client) – reduces total
    apple_buyback_total: f64,

    // Final totals
    total_gross: f64,
}

/// Open reservation liter summary included at the top of the daily report.
#[derive(Default)]
struct ReservedJuiceSummary {
    with_apples: f64,
    without_apples: f64,
    total: f64,
}

/// Summarize open reservation liters by whether apples were brought.
fn compute_reserved_juice_summary(reservations: &[Reservation]) -> ReservedJuiceSummary {
    let mut summary = ReservedJuiceSummary::default();

    for reservation in reservations {
        if reservation.status == "fulfilled" || reservation.status == "canceled" {
            continue;
        }

        let remaining = (reservation.liters_reserved - reservation.liters_picked_up).max(0.0);
        if remaining <= 0.0 {
            continue;
        }

        if reservation.apples_kg > 0.0 {
            summary.with_apples += remaining;
        } else {
            summary.without_apples += remaining;
        }
    }

    summary.total = summary.with_apples + summary.without_apples;
    summary
}

/// Aggregate all daily totals from stored transaction snapshot values.
///
/// Storno rows contain negative values, so summing all rows naturally produces the
/// correct net daily report.
fn compute_day_totals(transactions: &[Transaction]) -> DayTotals {
    let mut t = DayTotals::default();

    // Use the saved VAT rate when present, otherwise fall back to the current juice VAT rate.
    let mut vat_rate_juice = 0.03_f64;

    for x in transactions {
        // Fresh canister liters are part of fresh juice totals, but not bottle counts.
        t.juice_liters_boiled_with_apples += x.boiled_with_apples as f64;
        t.juice_liters_boiled_without_apples += x.boiled_without_apples as f64;

        t.juice_liters_fresh_with_apples +=
            (x.fresh_with_apples as f64) + x.fresh_canister_with_apples;
        t.juice_liters_fresh_without_apples +=
            (x.fresh_without_apples as f64) + x.fresh_canister_without_apples;

        // Euro sales are persisted snapshots, not recalculated rates.
        t.juice_sales_boiled_with_apples += x.juice_cost_with_apples_boiled;
        t.juice_sales_boiled_without_apples += x.juice_cost_without_apples_boiled;
        t.juice_sales_fresh_with_apples += x.juice_cost_with_apples_fresh;
        t.juice_sales_fresh_without_apples += x.juice_cost_without_apples_fresh;

        // Deposits are persisted as charge/reimbursement splits for report transparency.
        t.bottle_sale_eur += x.bottle_deposit_charge;
        t.bottle_return_eur += x.bottle_deposit_reimburse;

        // For containers: charge depends on chosen type, reimburse is split.
        // We classify the charge into "boxes sale" or "caissons sale" based on container_type.
        if x.container_type == "caisson" {
            t.caisson_sale_eur += x.container_deposit_charge;
            t.caisson_sale_qty += x.requested_containers as i64;
        } else {
            t.box_sale_eur += x.container_deposit_charge;
            t.box_sale_qty += x.requested_containers as i64;
        }

        t.box_return_eur += x.container_deposit_reimburse_boxes;
        t.caisson_return_eur += x.container_deposit_reimburse_caissons;

        // quantities for returns
        t.bottle_sale_qty += (x.requested_liters_boiled + x.requested_liters_fresh) as i64;
        t.bottle_return_qty += x.returned_bottles as i64;

        t.box_return_qty += x.returned_boxes as i64;
        t.caisson_return_qty += x.returned_caissons as i64;

        // Apple buyback is money paid to the client and therefore reduces the final total.
        t.apple_buyback_total += x.apple_income;

        // Keep compatibility with older rows by taking the first non-zero saved VAT rate.
        if x.vat_rate_juice > 0.0 {
            vat_rate_juice = x.vat_rate_juice;
        }
    }

    // Juice totals
    t.juice_gross = t.juice_sales_boiled_with_apples
        + t.juice_sales_boiled_without_apples
        + t.juice_sales_fresh_with_apples
        + t.juice_sales_fresh_without_apples;

    t.juice_net = if vat_rate_juice > 0.0 {
        t.juice_gross / (1.0 + vat_rate_juice)
    } else {
        t.juice_gross
    };
    t.juice_vat_included = t.juice_gross - t.juice_net;

    // Deposit totals: sales are positive, returns reduce the total.
    t.deposit_sales_total = t.bottle_sale_eur + t.box_sale_eur + t.caisson_sale_eur;
    t.deposit_returns_total = t.bottle_return_eur + t.box_return_eur + t.caisson_return_eur;
    t.deposit_net = t.deposit_sales_total - t.deposit_returns_total;

    // Business total: juice gross + net deposits - apple buyback.
    t.total_gross = t.juice_gross + t.deposit_net - t.apple_buyback_total;

    t
}

/// Compute first and last transaction timestamps for the printed report header.
fn compute_time_range(transactions: &[Transaction]) -> (Option<String>, Option<String>) {
    let mut times: Vec<String> = transactions.iter().map(|t| t.date_time.clone()).collect();
    times.sort();
    let first = times.first().cloned();
    let last = times.last().cloned();

    // Drop seconds when the stored format parses cleanly.
    let fmt = |s: &str| -> Option<String> {
        let dt = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok()?;
        Some(dt.format("%Y-%m-%d %H:%M").to_string())
    };

    (
        first.as_deref().and_then(fmt).or(first),
        last.as_deref().and_then(fmt).or(last),
    )
}

/// Format a monetary amount for the monospace PDF tables.
fn eur(v: f64) -> String {
    format!("{:.2} €", v)
}
/// Format liters, preserving fractional canister quantities when needed.
fn qty_l(v: f64) -> String {
    // liters can be fractional because of canisters
    if v.fract().abs() < 1e-9 {
        format!("{:.0} L", v)
    } else {
        format!("{:.2} L", v)
    }
}

/// Create a two-column key/value line with right-aligned money.
fn kv_line_money(label: &str, value: f64) -> String {
    // Monospace-friendly line
    format!("{:<28} {:>16}", label, eur(value))
}

/// Create a two-column key/value line with right-aligned liters.
fn kv_line_liters(label: &str, value: f64) -> String {
    format!("{:<28} {:>16}", label, qty_l(value))
}

/// Header for juice sale rows in the daily report.
fn table_header_sales_qty() -> String {
    format!("{:<24} {:>12} {:>10}", "ARTIKEL", "VERKAUF", "MENGE")
}

/// One juice sale row with article name, euro amount, and liters.
fn table_row_sales_qty(name: &str, sale_eur: f64, liters: f64) -> String {
    format!("{:<24} {:>12} {:>10}", name, eur(sale_eur), qty_l(liters))
}

/// Header for deposit rows in the daily report.
fn table_header_deposit() -> String {
    // sale + qty | returns amount + returns qty
    format!(
        "{:<14} {:>10} {:>6}  {:>10} {:>6}",
        "ARTIKEL", "VERK", "MENGE", "RET(-)", "MENGE"
    )
}

/// One deposit row showing outgoing deposits and returned deposits side by side.
fn table_row_deposit(
    name: &str,
    sale_eur: f64,
    sale_qty: i64,
    ret_eur: f64,
    ret_qty: i64,
) -> String {
    // receipt style: returns appear as negative
    let ret_display = -ret_eur.abs();
    format!(
        "{:<14} {:>10} {:>6}  {:>10} {:>6}",
        name,
        eur(sale_eur),
        sale_qty,
        eur(ret_display),
        ret_qty
    )
}

/// Generate a landscape reservation list PDF for operational printing.
///
/// The input list is already filtered and sorted by the command layer. This function
/// focuses on compact pagination, repeated headers, and fixed-width columns for large
/// reservation lists.
pub fn generate_reservations_pdf(
    items: Vec<Reservation>,
    year: i32,
    apple_status: &str,
    sort_label: &str,
    output_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let printed_at = time::timestamp_minutes();
    let item_count = items.len();

    // Landscape A4 keeps the compact operational columns readable.
    let (doc, page1, layer1) = PdfDocument::new(
        format!("Reservations {} {}", year, apple_status),
        Mm(297.0),
        Mm(210.0),
        "Layer 1",
    );
    let font = doc.add_builtin_font(BuiltinFont::Courier)?;

    let font_size = 9.0;
    let title_font_size = 11.0;
    let meta_font_size = 8.0;
    let left_margin = Mm(8.0);
    let top_start = Mm(198.0);
    let row_start = Mm(177.0);
    let footer_y = Mm(7.0);
    let line_height = Mm(4.4);
    let rows_per_page = 38usize;
    let table_header =
        "NR  Name               Vorname    Ort          Tel          Kontaktiert? Äpfel Reserviert Abgeholt Verf.Guthaben Flaschen Kisten Caissons";
    let table_rule =
        "-----------------------------------------------------------------------------------------------------------------------------------------";

    let mut rows: Vec<String> = Vec::with_capacity(item_count);
    for (idx, r) in items.iter().enumerate() {
        let name = if r.first_name.trim().is_empty() {
            r.name.as_str()
        } else {
            r.name.as_str()
        };
        let credit_available = (r.credit_liters_total - r.credit_liters_used).max(0.0);
        let called = if r.already_called == "yes" {
            "Ja"
        } else {
            "Nein"
        };

        rows.push(format!(
            "{:>3} {:<18} {:<10} {:<12} {:<12} {:<12} {:>5} {:>10} {:>8} {:>13} {:>8} {:>6} {:>7}",
            idx + 1,
            truncate(name, 18),
            truncate(&r.first_name, 10),
            truncate(&r.locality, 12),
            truncate(&r.phone, 12),
            called,
            r.apples_kg.round() as i64,
            r.liters_reserved.round() as i64,
            r.liters_picked_up.round() as i64,
            credit_available.round() as i64,
            r.returned_bottles,
            r.returned_boxes,
            r.returned_caissons,
        ));
    }

    let total_pages = std::cmp::max(1, (rows.len() + rows_per_page - 1) / rows_per_page);

    for page_idx in 0..total_pages {
        let (page, layer_idx) = if page_idx == 0 {
            (page1, layer1)
        } else {
            doc.add_page(Mm(297.0), Mm(210.0), "Layer 1")
        };
        let layer = doc.get_page(page).get_layer(layer_idx);

        layer.use_text("CASHIER", title_font_size, left_margin, top_start, &font);
        layer.use_text(
            "RESERVATIONEN - KOMPAKTE LISTE",
            title_font_size,
            left_margin,
            top_start - Mm(6.0),
            &font,
        );
        layer.use_text(
            format!(
                "Jahr: {}   Apfelstatus: {}   Sort: {}   Bis: {}   Anzahl: {}",
                year, apple_status, sort_label, printed_at, item_count
            ),
            meta_font_size,
            left_margin,
            top_start - Mm(12.0),
            &font,
        );
        layer.use_text(
            format!("Seite {} / {}", page_idx + 1, total_pages),
            meta_font_size,
            Mm(260.0),
            top_start - Mm(12.0),
            &font,
        );
        layer.use_text(table_header, font_size, left_margin, row_start, &font);
        layer.use_text(
            table_rule,
            font_size,
            left_margin,
            row_start - Mm(4.0),
            &font,
        );

        let start = page_idx * rows_per_page;
        let end = std::cmp::min(start + rows_per_page, rows.len());
        for (row_idx, row) in rows[start..end].iter().enumerate() {
            let y = row_start - Mm(8.0 + (row_idx as f32) * line_height.0);
            layer.use_text(row, font_size, left_margin, y, &font);
        }

        layer.use_text(
            "Liste wird automatisch ueber mehrere Seiten fortgesetzt. Erfuellte Reservationen sind ausgeschlossen.",
            meta_font_size,
            left_margin,
            footer_y,
            &font,
        );
    }

    let file = File::create(output_path)?;
    doc.save(&mut BufWriter::new(file))?;
    Ok(())
}

/// Trim long values so fixed-width reservation PDF columns stay aligned.
fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        s.chars().take(max).collect()
    }
}
