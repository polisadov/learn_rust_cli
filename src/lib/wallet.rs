use serde::Serialize;

#[derive(serde::Deserialize, Serialize, Debug)]
pub struct Wallet {
    pub address: String,
    pub balance: u64,
}

impl Wallet {
    pub fn new(address: &str, balance: u64) -> Wallet {
        Wallet {
            address: address.to_owned(),
            balance,
        }
    }

}
