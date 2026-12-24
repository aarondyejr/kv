use std::collections::HashMap;
use std::sync::mpsc;
use std::{io, thread};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};

enum AppEvent {
    UserInput(String),
    OsShutdown,
}

fn main() {
    let (tx, rx) = mpsc::channel::<AppEvent>();
    let mut store: HashMap<String, String> = HashMap::new();

    let mut new_entries: HashMap<String, String> = HashMap::new();

    let signal_tx = tx.clone();
    ctrlc::set_handler(move || {
        let _ = signal_tx.send(AppEvent::OsShutdown);
    }).expect("Error setting Ctrl-C handler");

    let input_tx = tx.clone();
    thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines().flatten() {
            if input_tx.send(AppEvent::UserInput(line)).is_err() {
                break;
            }
        }
    });

    let Ok(data_file) = OpenOptions::new().read(true).append(true).create(true).open("data.txt") else {
        panic!("Failed to open and read data.txt");
    };

    let reader = BufReader::new(&data_file);

    let lines = reader.lines();

    for line in lines {
        let Ok(line) = line else {
            panic!("Failed to line in data.txt");
        };

        let mut parts = line.split_whitespace();

        if let (Some(key), Some(val)) = (parts.next(), parts.next()) {
            store.insert(key.to_string(), val.to_string());
        }
    }

    print!("> ");
    io::stdout().flush().unwrap();

    while let Ok(event) = rx.recv() {
        match event {
            AppEvent::OsShutdown => {
                println!("\nReceived Os close signal...");
                break;
            }
            AppEvent::UserInput(line) => {
                let parts: Vec<&str> = line.trim().splitn(3, ' ').collect();

                match *parts.as_slice() {
                    ["quit"] | ["exit"] => {
                        println!("Quitting...");
                        break;
                    },
                    ["set", key, value] => {
                        store.insert(key.to_string(), value.to_string());
                        new_entries.insert(key.to_string(), value.to_string());
                        println!("Set {} to '{}'", key, value);
                    },
                    ["get", key] => {
                        let Some(found) = store.get(key) else {
                            println!("Keyword not found");
                            print!("> ");
                            io::stdout().flush().unwrap();
                            continue;
                        };

                        println!("{}", found);
                    }
                    _ => println!("Unknown command. Use: set <k> <v> | get <k> | quit | exit"),
                }

                print!("> ");
                io::stdout().flush().unwrap();
            }
        }
    }

    save_data(&new_entries, &data_file);
}

fn save_data(store: &HashMap<String, String>, mut file: &File) {
    for (key, value) in store {
        writeln!(file, "{key} {value}").expect("Failed to write to data.txt");
    }
}
