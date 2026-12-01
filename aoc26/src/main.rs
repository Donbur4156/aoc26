use time::{self, UtcOffset};
use std::time::{Duration, Instant};
mod days;
mod input;

fn main() {
    let start_time: Instant = Instant::now();

    let day = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .unwrap_or_else(|| today());
    
    println!("Resolving Day: {}", day);
    days::run(day);

    println!("Benötigte Zeit: {} ms", start_time.elapsed().as_millis());
}

fn today() -> u8 {
    time::OffsetDateTime::now_utc().day()
}