// Intentional A3 error-handling bug fixture. Copy to work/ before fixing!
// Anti-pattern: raw `.unwrap()` in library parsing helper instead of `Result` + `?`.

pub fn parse_estimate_mins(raw: &str) -> u32 {
    raw.trim().parse::<u32>().unwrap()
}

fn main() {
    let mins = parse_estimate_mins("not-a-number");
    println!("Estimate: {mins}");
}
