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

fn calc_ohm_law(value_x: &str, calculation_type: char, value_y: &str) -> f64 {
    let x: f64 = input(
        format!("Enter {value_x}: ").as_str(),
        Some("The entered value is invalid. Please enter a number."),
    );

    let y: f64 = input(
        format!("Enter {value_y}: ").as_str(),
        Some("The entered value is invalid. Please enter a number."),
    );

    match calculation_type {
        '*' => x * y,
        '/' => x / y,
        _ => {
            panic!("Error: The calculation type '{calculation_type}' is not a valid type!")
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
                println!(
                    "Calculated voltage: {}",
                    calc_ohm_law("resistance", '*', "intensity")
                );
            }
            "r" | "resistance" => {
                println!(
                    "Calculated resistance: {}",
                    calc_ohm_law("voltage", '/', "intensity")
                );
            }
            "i" | "intensity" => {
                println!(
                    "Calculated intensity: {}",
                    calc_ohm_law("voltage", '/', "resistance")
                );
            }
            "e" | "exit" => break,
            _ => {
                println!("The selected option is invalid. Please try again.");
            }
        }

        println!();
    }
}
