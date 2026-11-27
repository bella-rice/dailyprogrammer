use chrono::Local;
use std::any::type_name;
use std::fs;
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

fn main() -> std::io::Result<()> {
    println!("Please, write your information.");

    let name: String = input("Name: ", None);

    let age: i32 = loop {
        let v: i32 = input("Age: ", Some("Sorry, age must be a number."));
        if v > 0 && v < 125 {
            break v;
        }
        println!("Sorry, the entered age is invalid.");
    };

    let username: String = input("Username: ", None);

    println!("\nYour name is {name}, you're {age} yrs old and your username is {username}.");

    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
    fs::create_dir_all(format!("{}/logs", env!("CARGO_MANIFEST_DIR")))?;
    std::fs::write(
        format!("{}/logs/{timestamp}.log", env!("CARGO_MANIFEST_DIR")),
        format!("name : {name}\nage : {age}\nusername : {username}\n"),
    )?;

    Ok(())
}
