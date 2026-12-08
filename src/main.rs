// main.rs

mod wallet;
mod transaction;
mod account_state;

use wallet::Wallet;
use transaction::Transaction;
use crate::account_state::AccountState;

fn main () {
    let new_wallet1 = Wallet::load_or_create("wallet1.txt");
    let new_address1 = new_wallet1.get_address();
    let public_key1 = new_wallet1.get_public_key_ref();
    let new_wallet2 = Wallet::load_or_create("wallet2.txt");
    let new_address2 = new_wallet2.get_address();

    let mut account_state = AccountState::load_or_create("account_state.json").unwrap();

    account_state.update_balance(&new_address1, 100).unwrap();

    let mut new_transaction = Transaction::new(
        new_address1.clone(),
        new_address2.clone(),
        99,
        "happy birthday".to_string(),
        account_state.get_next_nonce(&new_address1).unwrap()
    ).unwrap();

    new_transaction.sign_transaction(&new_wallet1).unwrap();

    account_state.apply_transaction(&new_transaction, public_key1).unwrap();

    account_state.save_to_file("account_state.json").unwrap();

    let balance1 = account_state.get_balance(&new_address1);
    let balance2 = account_state.get_balance(&new_address2);

    println!("1st user's balance: {}", balance1);
    print!("2nd user's balance: {}", balance2);

    println!("{:?}", account_state)
}
