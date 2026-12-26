// Clean A3 solution: explicit `Result` propagation without `.unwrap()`.

use std::num::ParseIntError;

pub fn parse_estimate_mins(raw: &str) -> Result<u32, ParseIntError> {
    raw.trim().parse::<u32>()
}

fn main() {
    match parse_estimate_mins("25") {
        Ok(mins) => println!("Estimate: {mins}"),
        Err(err) => eprintln!("Invalid estimate: {err}"),
    }
}
