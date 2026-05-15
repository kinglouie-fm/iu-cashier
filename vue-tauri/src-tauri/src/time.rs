use chrono::{DateTime, Utc};
use chrono_tz::{Europe::Luxembourg, Tz};

pub const APP_TIME_ZONE: Tz = Luxembourg;

pub fn now() -> DateTime<Tz> {
    Utc::now().with_timezone(&APP_TIME_ZONE)
}

pub fn timestamp() -> String {
    now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn timestamp_reservations() -> String {
    now().format("%Y-%m-%d_%H:%M:%S").to_string()
}

pub fn timestamp_minutes() -> String {
    now().format("%Y-%m-%d %H:%M").to_string()
}

pub fn current_year() -> i32 {
    now().format("%Y").to_string().parse().unwrap()
}
