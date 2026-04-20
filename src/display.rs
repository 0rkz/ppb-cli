//! Pretty-print helpers for CLI output.

use alloy::primitives::{Address, U256};

/// Format a U256 token amount with 18 decimals to human-readable PPB string.
pub fn format_ppb(raw: U256) -> String {
    let decimals = U256::from(10u64).pow(U256::from(18));
    let whole = raw / decimals;
    let frac = raw % decimals;

    // Show up to 4 decimal places
    let frac_scaled = frac * U256::from(10_000u64) / decimals;
    let frac_val: u64 = frac_scaled.try_into().unwrap_or(0);

    if frac_val == 0 {
        format!("{} PPB", whole)
    } else {
        format!("{}.{:04} PPB", whole, frac_val)
    }
}

/// Format basis points as a percentage string (e.g. 9500 -> "95.00%").
pub fn format_bps(bps: U256) -> String {
    let v: u64 = bps.try_into().unwrap_or(0);
    format!("{:.2}%", v as f64 / 100.0)
}

/// Format a Unix timestamp to a human-readable date string.
pub fn format_timestamp(ts: U256) -> String {
    let secs: u64 = ts.try_into().unwrap_or(0);
    if secs == 0 {
        return "N/A".to_string();
    }

    // Simple UTC formatting without pulling in chrono
    let days_since_epoch = secs / 86400;
    let time_of_day = secs % 86400;
    let hours = time_of_day / 3600;
    let minutes = (time_of_day % 3600) / 60;

    // Approximate date from days since 1970-01-01
    let (year, month, day) = days_to_ymd(days_since_epoch);
    format!("{:04}-{:02}-{:02} {:02}:{:02} UTC", year, month, day, hours, minutes)
}

/// Convert days since Unix epoch to (year, month, day).
fn days_to_ymd(days: u64) -> (u64, u64, u64) {
    // Civil calendar algorithm
    let z = days + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

/// Format an address, optionally shortening it.
pub fn format_address(addr: Address) -> String {
    format!("{addr}")
}

/// Format a duration in seconds to human-readable string.
pub fn format_duration_secs(secs: u64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else if secs < 86400 {
        format!("{}h {}m", secs / 3600, (secs % 3600) / 60)
    } else {
        format!("{}d {}h", secs / 86400, (secs % 86400) / 3600)
    }
}

/// Print a key-value row for status displays.
pub fn print_row(label: &str, value: &str) {
    println!("  {:<22} {}", label, value);
}

/// Print a section header.
pub fn print_header(title: &str) {
    println!();
    println!("  {title}");
    println!("  {}", "─".repeat(50));
}

/// Validator tier name from the uint8 enum value.
pub fn tier_name(tier: u8) -> &'static str {
    match tier {
        0 => "JUNIOR",
        1 => "STANDARD",
        2 => "SENIOR",
        _ => "UNKNOWN",
    }
}
