use std::env;

#[derive(Debug)]
struct Size {
    bytes: String,
    kilobytes: String,
    megabytes: String,
    gigabytes: String,
}

impl Size {
    fn parse(input: &str) -> Option<Self> {
        let parts : Vec<&str> = input.trim().split_whitespace().collect();
        if parts.len() != 2 {
            return None;
        }
        let amount: f64 = parts[0].parse().ok()?;
        let unit = parts[1].to_lowercase();

        let bytes = match unit.as_str() {
            "b" => amount,
            "kb" => amount * 1000.0,
            "mb" => amount * 1000.0 * 1000.0,
            "gb" => amount * 1000.0 * 1000.0 * 1000.0,
            _ => return None,
        };

        Some(Size {
            bytes: format!("{:.0} bytes", bytes),
            kilobytes: format!("{:.2} kilobytes", bytes / 1000.0),
            megabytes: format!("{:.2} megabytes", bytes / 1_000_000.0),
            gigabytes: format!("{:.2} gigabytes", bytes / 1_000_000_000.0),
        })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: cargo run \"<amount> <unit>\"");
        return;
    }
    let input = &args[1];
    match Size::parse(input) {
        Some(size) => println!("{:?}", size),
        None => println!("Invalid input. Please use format: <amount> <unit>"),
    }
}