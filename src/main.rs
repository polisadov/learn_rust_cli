use serde::{Deserialize, Serialize};
use serde_json::{Result, Value, from_str};
use std::env;
use std::fs;
use std::fs::OpenOptions;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: cargo run -- <command>");
        return;
    }

    let command = &args[1];
    let argument = &args[2];

    let Ok(mut state) = State::load() else { return };

    match command.as_ref() {
        "new" => (),
        "add" => {
            let Some(value) = args.get(3) else {
                println!("Usage: cargo run -- <command>");
                return;
            };

            let amount: u64 = match value.parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Нужно ввести число, а не строку!");
                    return;
                }
            };

            match state.add(argument, amount) {
                Ok(wallet) => {
                    println!("{:?}", wallet)
                }
                Err(error) => {
                    println!("{:?}", error)
                }
            }
        }
        "transfer" => (),
        "balance" => match state.find(argument) {
            Ok(wallet) => {
                println!("{:?}", wallet)
            }
            Err(error) => {
                println!("{:?}", error)
            }
        },
        _ => println!("Something Off"),
    }
}

#[derive(serde::Deserialize, Debug)]
struct State {
    wallets: Vec<Wallet>,
}

impl State {
    pub fn load() -> Result<State> {
        let mut state = State {
            wallets: Vec::new(),
        };

        let contents = fs::read_to_string("data/wallet.json").expect("Не удалось прочитать файл");

        let wallets: Vec<Wallet> = serde_json::from_str(&contents)?;
        // let data = "Hello, file!";
        // fs::write("output.txt", data).expect("Не удалось записать файл");

        state.wallets = wallets;
        Ok(state)
    }

    pub fn find(&self, address: &str) -> std::result::Result<&Wallet, String> {
        for wallet in &self.wallets {
            if wallet.address == address {
                return Ok(wallet);
            }
        }

        Err("Wallet non found".to_owned())
    }

    pub fn add(&mut self, address: &str, delta: u64) -> std::result::Result<&Wallet, String> {
        for wallet in &mut self.wallets {
            if wallet.address == address {
                wallet.balance += delta;

                return Ok(wallet);
            }
        }

        Err("Wallet non found".to_owned())
    }
}

struct FileSystem {}

impl FileSystem {}

#[derive(serde::Deserialize, Debug)]
struct Wallet {
    address: String,
    balance: u64,
}

impl Wallet {
    fn new(address: &str, balance: u64) -> Wallet {
        Wallet {
            address: address.to_owned(),
            balance,
        }
    }

    fn balance(name: &str) {}
}
