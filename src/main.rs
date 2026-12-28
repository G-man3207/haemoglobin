fn main() { std::process::exit(std::process::Command::new("blood").args(std::env::args_os().skip(1)).status().expect("Blood is at lunch").code().unwrap_or(1)); }
