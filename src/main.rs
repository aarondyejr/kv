use std::{collections::HashMap, fs::File, io::{self, BufRead, BufReader, BufWriter, Write}, sync::mpsc, thread};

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
        for line in stdin.lock().lines().map_while(Result::ok) {
            if input_tx.send(AppEvent::UserInput(line)).is_err() {
                break;
            }
        }
    });

    let mut store = BufReader::new(File::open("data.txt").expect("Unable to open data.txt for reading")).lines().filter_map(|line| {
        let lines = line.expect("Unable to read data.txt lines");
        let mut parts = lines.split_whitespace();

        if let (Some(key), Some(val)) = (parts.next(), parts.next()) {
            Some((key.to_string(), val.to_string()))
        } else {
            None
        }
    }).collect::<HashMap<_, _>>();
    let mut data_file = BufWriter::new(File::open("data.txt").expect("Unable to open data.txt for writing"));

    print!("> ");
    io::stdout().flush().unwrap();

    while let Ok(event) = rx.recv() {
        match event {
            AppEvent::OsShutdown => {
                println!("\nReceived OS close signal...");
                break;
            }
            AppEvent::UserInput(line) => {
                let parts = line.trim().splitn(3, char::is_whitespace).collect::<Vec<_>>();

                match *parts.as_slice() {
                    ["quit"] | ["exit"] => {
                        println!("Quitting...");
                        break;
                    },
                    ["set", key, value] => {
                        store.insert(key.to_string(), value.to_string());
                        println!("Set {key} => {value}");
                    },
                    ["get", key] => {
                        let Some(found) = store.get(key) else {
                            eprintln!("Keyword not found");
                            print!("> ");
                            io::stdout().flush().unwrap();
                            continue;
                        };

                        println!("{found}");
                    },
                    ["list"] => {
                        for (key, value) in &store {
                            println!("{key} => {value}");
                        }
                    },
                    ["help"] => {
                        println!("help                    Displays this help message");
                        println!("get <keyword>           Retrieves a value from a keyword");
                        println!("set <keyword> <value>   Stores a key-value pair");
                        println!("list                    Lists every key-value pair");
                        println!("exit                    Exits the program");
                        println!("quit                    Exits the program");
                    },
                    _ => eprintln!("Unknown command. For more information, enter the 'help' command."),
                }

                print!("> ");
                io::stdout().flush().unwrap();
            }
        }
    }

    for (key, value) in store {
        writeln!(data_file, "{key} {value}").expect("Unable to write to data.txt");
    }
}