// Intentional A2 borrow-checker bug fixture. Copy to work/ before fixing!
// Compile test: rustc --edition 2024 work/a2_borrow_broken.rs -o work/a2_check

fn take_and_log(title: String) -> usize {
    title.len()
}

fn main() {
    let title = String::from("Verify Cargo.lock pinning");
    let len = take_and_log(title);
    // E0382: `title` was moved above; fix by borrowing `&str` instead of cloning!
    println!("Title '{title}' has {len} bytes");
}
