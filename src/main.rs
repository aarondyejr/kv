use std::{collections::HashMap, fs::{File, OpenOptions}, io::{self, BufRead, BufReader, Write}, sync::mpsc, thread};

enum AppEvent {
    UserInput(String),
    OsShutdown,
}

fn main() {
    let (tx, rx) = mpsc::channel::<AppEvent>();

    let signal_tx = tx.clone();
    ctrlc::set_handler(move || {
        let _ = signal_tx.send(AppEvent::OsShutdown);
    }).expect("Unable to set Ctrl-C handler");

    let input_tx = tx.clone();
    thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines().flatten() {
            if input_tx.send(AppEvent::UserInput(line)).is_err() {
                break;
            }
        }
    });

    let data_file = OpenOptions::new().read(true).append(true).create(true).open("data.txt").expect("Unable to open and read data.txt");

    let mut store = HashMap::<String, String>::from_iter(BufReader::new(&data_file).lines().filter_map(|line| {
        let lines = line.expect("Unable to read data.txt lines");
        let mut parts = lines.split_whitespace();

        if let (Some(key), Some(val)) = (parts.next(), parts.next()) {
            Some((key.to_string(), val.to_string()))
        } else {
            None
        }
    }));

    let mut new_entries = HashMap::new();

    print!("> ");
    io::stdout().flush().unwrap();

    while let Ok(event) = rx.recv() {
        match event {
            AppEvent::OsShutdown => {
                println!("\nReceived OS close signal...");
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
                            eprintln!("Keyword not found");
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
        writeln!(file, "{key} {value}").expect("Unable to write to data.txt");
    }
}
