use std::collections::HashMap;
use std::io::{self, Write};

fn main() {

    let mut database: HashMap<String, String> = HashMap::new();

    loop {
        print!("\nType 'quit' to exit: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        if io::stdin().read_line(&mut input).unwrap_or(0) == 0 {
            break;
        }

        let mut args = input.split_whitespace();

        let command = args.next().unwrap_or_default();
        let keyword = args.next();
        let value = args.next();

        match command.to_lowercase().as_str() {
            "quit" | "exit" => break,
            "set" => {
                if args.next().is_some() {
                    println!("Too many arguments");
                    continue;
                }

                let Some(keyword) = keyword else {
                    println!("Must specify a keyword");
                    continue;
                };

                let Some(value) = value else {
                    println!("Must specify a value");
                    continue;
                };

                database.insert(keyword.to_string(), value.to_string());

                println!("Set {} to '{}'", keyword, value);
            },
            "get" => {
                if args.next().is_some() {
                    println!("Too many arguments");
                    continue;
                }

                let Some(keyword) = keyword else {
                    println!("Must specify a keyword");
                    continue;
                };

                let Some(found) = database.get(keyword) else {
                    println!("Keyword not found");
                    continue;
                };

                println!("Value: {}", found);
            },
            _ => println!("Unknown command: {}", command),
        }
    }
}
