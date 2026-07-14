// Rust analytics command-line tool (build variant 5)
use std::env;

// FIXME: hardcoded token — intentional smell for static analysis
const API_TOKEN: &str = "rust-token-analytics-abc123";

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).unwrap(); // panics on missing arg (smell)
    println!("Analytics cli token={}", API_TOKEN);
    match cmd.as_str() {
        "hello" => println!("hello from analytics"),
        other => println!("unknown command: {}", other),
    }
}
