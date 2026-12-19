use crate::{AccountSummary, set_account_summary, tests::account_summary};

use std::str::FromStr;
use solana_address::Address;


#[test]
fn account_summary_builder_preserves_fields() {

    let slot = 23;
    let bank_id = 12;
    let pubkey = bs58::encode([1u8; 32]).into_string();
    let owner = bs58::encode([3u8; 32]).into_string();
    let lamports = 14;
    let data = vec![10,20, 34, 35];
    let executable = false;
    let rent_epoch = 67;
    let write_version = 90;
    let transaction_signature =  None;

    println!("this is PUBKEY {pubkey}");
    println!("this is OWNER {owner}");

    let account_summary = set_account_summary(slot, bank_id, pubkey.clone(), owner.clone(), lamports, data.clone(), executable, rent_epoch, write_version, transaction_signature);
    
    assert_eq!(slot, account_summary.slot);
    assert_eq!(bank_id, account_summary.bank_id);
    assert_eq!(Address::from_str(&pubkey).unwrap(), account_summary.pubkey);
    assert_eq!(owner, account_summary.owner.to_string());
    assert_eq!(lamports, account_summary.lamports);
    assert_eq!(data, account_summary.data);
    assert_eq!(executable, account_summary.executable);
    assert_eq!(rent_epoch, account_summary.rent_epoch);
    assert_eq!(write_version, account_summary.write_version);
    assert_eq!(transaction_signature, account_summary.transaction_signature);
}