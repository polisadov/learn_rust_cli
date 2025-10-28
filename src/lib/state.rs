use crate::wallet::Wallet;
use std::fs;

#[derive(serde::Deserialize, Debug)]
pub struct State {
    wallets: Vec<Wallet>,
}

impl State {
    pub fn load() -> serde_json::Result<State> {
        let mut state = State {
            wallets: Vec::new(),
        };

        let contents = fs::read_to_string("data/wallet.json").expect("Не удалось прочитать файл");

        let wallets: Vec<Wallet> = serde_json::from_str(&contents)?;

        state.wallets = wallets;
        Ok(state)
    }

    pub fn persist(&self) -> serde_json::Result<()> {
        let wallets = &self.wallets;
        let wallets_json = serde_json::to_string(&wallets)?;

        println!("{:?}", wallets_json);

        fs::write("data/wallet.json", wallets_json).expect("Не удалось записать файл");

        Ok(())
    }

    //todo: to trait
    pub fn find(&self, address: &str) -> std::result::Result<&Wallet, String> {
        for wallet in &self.wallets {
            if wallet.address == address {
                return Ok(wallet);
            }
        }

        Err("Wallet non found".to_owned())
    }
}

pub trait WalletFunctions {
    fn new(&mut self, address: &str, amount: u64) -> std::result::Result<&Wallet, String>;
    fn add(&mut self, address: &str, delta: u64) -> std::result::Result<&Wallet, String>;
}

impl WalletFunctions for State {
    fn new(&mut self, address: &str, amount: u64) -> std::result::Result<&Wallet, String> {
        for wallet in &mut self.wallets {
            if wallet.address == address {
                return Err("Wallet already exists".to_owned());
            }
        }

        let wallet = Wallet::new(address, amount);

        self.wallets.push(wallet);

        Ok(self.wallets.last().unwrap())
    }

    fn add(&mut self, address: &str, delta: u64) -> std::result::Result<&Wallet, String> {
        for wallet in &mut self.wallets {
            if wallet.address == address {
                wallet.balance += delta;

                return Ok(wallet);
            }
        }

        Err("Wallet non found".to_owned())
    }
}
