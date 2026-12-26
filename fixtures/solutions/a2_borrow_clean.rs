// Clean A2 solution: borrow `&str` instead of moving or blindly calling `.clone()`.

fn measure_title(title: &str) -> usize {
    title.len()
}

fn main() {
    let title = String::from("Verify Cargo.lock pinning");
    let len = measure_title(&title);
    println!("Title '{title}' has {len} bytes");
}
