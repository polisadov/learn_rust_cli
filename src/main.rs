use std::env;
use wallet::state::State;
use wallet::state::WalletFunctions;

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
        "new" => {
            let Some(value) = args.get(3) else {
                println!("Usage: 2 elements should be for add command — address and amount of money");
                return;
            };

            let amount: u64 = match value.parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Нужно ввести число, а не строку!");
                    return;
                }
            };

            match state.new(argument, amount){
                Ok(wallet) => {
                    println!("{:?}", wallet)
                }
                Err(error) => {
                    println!("{:?}", error)
                }
            }
        },
        "add" => {
            let Some(value) = args.get(3) else {
                println!("Usage: 2 elements should be for add command — address and amount of money");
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

    state.persist().unwrap();
}


struct FileSystem {}

impl FileSystem {}

