use std::any::type_name;
use std::io::{self, Write};

fn input<T: std::str::FromStr>(request: &str, invalid_msg: Option<&str>) -> T {
    loop {
        print!("{}", request);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input = input.trim().to_string();

        match input.parse::<T>() {
            Ok(v) => break v,
            Err(_) => match invalid_msg {
                Some(msg) => println!("{msg}"),
                None => println!("Error: invalid input for {}: '{}'", type_name::<T>(), input),
            },
        }
    }
}

fn main() {
    loop {
        let calc: String = input(
            "What do you want to calculate? (v:voltage/r:resistance/i:intensity/e:exit): ",
            None,
        );
        match calc.to_lowercase().as_str() {
            "v" | "voltage" => {
                let resistance: f64 = input("Resistance: ", Some("The value must be numeric."));
                let intensity: f64 = input("Intensity: ", Some("The value must be numeric."));
                println!("Calculated voltage: {}", resistance * intensity);
            }
            "r" | "resistance" => {
                let voltage: f64 = input("Voltage: ", Some("The value must be numeric."));
                let intensity: f64 = input("Intensity: ", Some("The value must be numeric."));
                println!("Calculated resistance: {}", voltage / intensity);
            }
            "i" | "intensity" => {
                let voltage: f64 = input("Voltage: ", Some("The value must be numeric."));
                let resistance: f64 = input("Resistance: ", Some("The value must be numeric."));
                println!("Calculated intensity: {}", voltage / resistance);
            }
            "e" | "exit" => break,
            _ => {
                println!("The selected option is not valid. Please, try again.");
            }
        }
        println!();
    }
}
