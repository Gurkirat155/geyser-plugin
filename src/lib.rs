use agave_geyser_plugin_interface::geyser_plugin_interface::{GeyserPlugin,Result as PluginResult, ReplicaAccountInfoVersions, ReplicaTransactionInfoVersions};

use solana_transaction_status::{ TransactionStatusMeta};
use solana_transaction::{containers::HashMap, sanitized::SanitizedTransaction as SanitizedTransaction_Transaction, versioned::VersionedTransaction};
use {solana_clock::{Slot, BankId}, solana_signature::Signature};
use solana_address::Address;
use solana_message::{
        legacy,
        v0::{self, LoadedAddresses},
        v1::{self, CachedMessage},
        AddressLoader, LegacyMessage, SanitizedMessage, SanitizedVersionedMessage,
        VersionedMessage,
};

#[derive(Debug)]
pub struct GeyserStreamPlugin;


/*
 Slot	2286
Bank ID	59
Signature	53SFxy...
Index	1
Is vote	No
Message type	Legacy


Account information
Index	Account
0	CDu6x7...
1	7FDFKc...
2	System Program


Instruction information
Field	Value
Instruction count	1
Program ID	System Program
Program address	11111111111111111111111111111111


Execution information
Field	Value
Execution status	Successful
Fee	5,000 lamports
Compute units	150
 */

 #[derive(Debug)]
pub struct TransactionSummary {
    SLOT: u64,
    BANK_ID: u64,
    SIGNATURE: Signature,
    INDEX: usize,
    IS_VOTE: bool,
    MESSAGE_TYPE: String,
    // ACCOUNT_INVOLVED: HashMap<u64 ,Address>,
    INSTRUCTION_COUNT: usize,
    PROGRAM_ADDRESS: Address,
    ACCOUNTS_INVOLVED: Vec<Address>,

    EXECUTION_STATUS: bool,
    FEE_IN_LAMPORTS: u64,
    COMPUTE_UNITS: u64
}

impl GeyserPlugin for GeyserStreamPlugin {
    
    fn name(&self) -> &'static str {
        // println!("geyser-stream-plugin");
        "geyser-stream-plugin"
    }

    fn on_load(&mut self, _config_file: &str, _is_reload: bool) -> PluginResult<()>{
        println!("On load function called by the agave validator and this is the config file {} and is_reload {}", _config_file, _is_reload );
        Ok(())
    }

    fn transaction_notifications_enabled(&self) -> bool {
        true
    }

    fn update_account_for_bank(
        &self,
        account: ReplicaAccountInfoVersions,
        slot: Slot,
        bank_id: BankId,
    ) -> PluginResult<()>
    {
        // println!("This is the data inside the slot {} and bankId {}", slot, bank_id);
        println!("UPDATE ACCOUNT FOR BANK");
        match account {
            ReplicaAccountInfoVersions::V0_0_1(val) => {
                // val
                // println!("ACCOUNT version 1 : lmaport {} , pubkey {:#?} , write_version {}", val.lamports, bs58::encode(val.pubkey).into_string(), val.write_version);
                println!(
                    "ACCOUNT VERSION 1 
                    slot: {}, bank_id: {}, pubkey: {}, lamports: {}, write_version: {}, data_len: {}",
                    slot,
                    bank_id,
                    bs58::encode(val.pubkey).into_string(),
                    val.lamports,
                    val.write_version,
                    val.data.len()
                );
            },
            ReplicaAccountInfoVersions::V0_0_2(val) => {
                // println!("ACCOUNT version 2 : lmaport {} , pubkey {:#?} , write_version {}", val.lamports, bs58::encode(val.pubkey).into_string(), val.write_version);
                println!(
                    "ACCOUNT VERSION 2 
                    slot: {}, bank_id: {}, pubkey: {}, lamports: {}, write_version: {}, data_len: {}",
                    slot,
                    bank_id,
                    bs58::encode(val.pubkey).into_string(),
                    val.lamports,
                    val.write_version,
                    val.data.len()
                );
            },
            ReplicaAccountInfoVersions::V0_0_3(val) => {
                // println!("ACCOUNT version 3 : lmaport {} , pubkey {:#?} , write_version {}", val.lamports, bs58::encode(val.pubkey).into_string(), val.write_version);
                println!("ACCOUNT VERSION 3");
                if val.txn.is_some() {
                    println!("This is the TXN INFO {:#?}" , val.txn);
                }
                // let txn_info = if let Some(txn)  = &val.txn {
                //     // println!(val1.)
                //     format!("This is the TXN INFO{:#?}", txn);
                // } else {
                //     "None".to_string();
                // };
                // println!("This is the txn info {:#?}", txn_info);
                println!(
                    "
                    slot: {}, bank_id: {}, pubkey: {}, lamports: {}, write_version: {}, data_len: {}", 
                    slot,
                    bank_id,
                    bs58::encode(val.pubkey).into_string(),
                    val.lamports,
                    val.write_version,
                    val.data.len(),
                    // val.txn.is_some(),
                    // val.txn,
                    // txn_info,

                );
            }
        }
        Ok(())
    }

    fn notify_transaction_for_bank(
        &self,
        transaction: ReplicaTransactionInfoVersions,
        slot: Slot,
        bank_id: BankId,
    ) -> PluginResult<()>
    {
        // We'll use if let and understand how it works 
        println!("NOTIFY TXN FOR BANK");
        let log_details = | version: &str, signature: &Signature , is_vote: bool, transaction:    Option<&SanitizedTransaction_Transaction>, transaction_v3 : Option<&VersionedTransaction> ,transaction_status_meta: &TransactionStatusMeta  , index: Option<usize>| {
            println!("TRANSACTION VERSION {version}, SIGNATURE : {signature}, IS VOTE : {is_vote}, TRANSACTION : {transaction:#?}, TRANSACTION_V3 : {transaction_v3:#?}, TRANSACTION STATUS META: {transaction_status_meta:#?}, INDEX : {index:?}");
        };

        match transaction {
            ReplicaTransactionInfoVersions::V0_0_1(val) => {
                // log_details( "1", val.signature, val.is_vote, Some(val.transaction), None, val.transaction_status_meta,  None);
                // if let Some(val.)
            },
            ReplicaTransactionInfoVersions::V0_0_2(val) => { 
                // log_details("2", val.signature, val.is_vote, Some(val.transaction), None, val.transaction_status_meta, Some(val.index));
            },
            ReplicaTransactionInfoVersions::V0_0_3(val) => { 
                // log_details("3", val.signature, val.is_vote, None, Some(val.transaction), val.transaction_status_meta, Some(val.index));
                // let copy_of_val = val.clone();
                set_transaction_summary(slot, bank_id, ReplicaTransactionInfoVersions::V0_0_3(val));
            },

        }
        Ok(())
    }

    
}


/*
    SLOT: u64,
    BANK_ID: u64,
    INDEX: u64,
    IS_VOTE: bool,
    MESSAGE_TYPE: String,
    // ACCOUNT_INVOLVED: HashMap<u64 ,Address>,
    INSTRUCTION_COUNT: u64,
    PROGRAM_ADDRESS: Address,
    ACCOUNTS_INVOLVED: Vec<Address>,

    EXECUTION_STATUS: bool,
    FEE_IN_LAMPORTS: u64,
    COMPUTE_UNITS: u64
*/
fn set_transaction_summary(slot: u64, bank_id: u64, txn_meta_data: ReplicaTransactionInfoVersions )  {
    // let copy_of_txn__meta_data = txn_meta_data.clone(); //c
    match txn_meta_data {
        ReplicaTransactionInfoVersions::V0_0_1(val) => {
            let clone_of_val = val.clone(); // ASK AI -  i have cloned it because i think i remember that we have to return the value to the validator we need to just copy/clone it and return the value to the validator.
            let val_txn_data = val.transaction;
            let val_meta_data = val.transaction_status_meta;
            let instructions = val.transaction.message().instructions();
            // ASK AI - for now i have only made ttxn summary for instructions length == 1 and also i am unware that if the length of the instrcutions are even more than two
            let program_index_in_instrucitons = instructions[0].program_id_index;
            let message_type = match val.transaction.message() {
                SanitizedMessage::Legacy(_) => "Legacy".to_string(),
                SanitizedMessage::V0(_) => "V0".to_string(),
                SanitizedMessage::V1(_) => "V1".to_string(),
            };

            // let status = val.transaction_status_meta.status.is_err();

            let txn_summary = TransactionSummary{
                SLOT: slot,
                BANK_ID: bank_id,
                INDEX: 0,
                SIGNATURE: *val.signature,
                IS_VOTE: val.is_vote,
                MESSAGE_TYPE: message_type,
                INSTRUCTION_COUNT: instructions.len(),
                PROGRAM_ADDRESS: val.transaction.message().account_keys()[program_index_in_instrucitons as usize],
                ACCOUNTS_INVOLVED: val.transaction.message().account_keys().iter().copied().collect(),
                EXECUTION_STATUS: val_meta_data.status.is_err(),
                FEE_IN_LAMPORTS: val_meta_data.fee,
                COMPUTE_UNITS: val_meta_data.compute_units_consumed.unwrap_or_default(),
            };

            println!("TXN SUMMARY V1 {:#?}" , txn_summary);
        },
        ReplicaTransactionInfoVersions::V0_0_2(val) => {
            let clone_of_val = val.clone(); // ASK AI -  i have cloned it because i think i remember that we have to return the value to the validator we need to just copy/clone it and return the value to the validator.
            let val_txn_data = val.transaction;
            let val_meta_data = val.transaction_status_meta;
            let instructions = val.transaction.message().instructions();
            // ASK AI - for now i have only made ttxn summary for instructions length == 1 and also i am unware that if the length of the instrcutions are even more than two
            let program_index_in_instrucitons = instructions[0].program_id_index;
            let message_type = match val.transaction.message() {
                SanitizedMessage::Legacy(_) => "Legacy".to_string(),
                SanitizedMessage::V0(_) => "V0".to_string(),
                SanitizedMessage::V1(_) => "V1".to_string(),
            };

            // let status = val.transaction_status_meta.status.is_err();

            let txn_summary = TransactionSummary{
                SLOT: slot,
                BANK_ID: bank_id,
                INDEX: val.index,
                SIGNATURE: *val.signature,
                IS_VOTE: val.is_vote,
                MESSAGE_TYPE: message_type,
                INSTRUCTION_COUNT: instructions.len(),
                PROGRAM_ADDRESS: val.transaction.message().account_keys()[program_index_in_instrucitons as usize],
                ACCOUNTS_INVOLVED: val.transaction.message().account_keys().iter().copied().collect(),
                EXECUTION_STATUS: val_meta_data.status.is_err(),
                FEE_IN_LAMPORTS: val_meta_data.fee,
                COMPUTE_UNITS: val_meta_data.compute_units_consumed.unwrap_or_default(),
            };
            println!("TXN SUMMARY V2 {:#?}" , txn_summary);
        },
        ReplicaTransactionInfoVersions::V0_0_3(val) => {
            let clone_of_val = val.clone(); // ASK AI -  i have cloned it because i think i remember that we have to return the value to the validator we need to just copy/clone it and return the value to the validator.
            let val_txn_data = &val.transaction.message;
            let val_meta_data = val.transaction_status_meta;
            let instructions = val.transaction.message.instructions();
            // ASK AI - for now i have only made ttxn summary for instructions length == 1 and also i am unware that if the length of the instrcutions are even more than two
            let program_index_in_instrucitons = instructions[0].program_id_index;
            let message_type = match val.transaction.message {
                VersionedMessage::Legacy(_) => "Legacy".to_string(),
                VersionedMessage::V0(_) => "V0".to_string(),
                VersionedMessage::V1(_) => "V1".to_string(),
            };

            let accounts_involved_in_txn = match val_txn_data {
                VersionedMessage::Legacy(val) => &val.account_keys ,
                VersionedMessage::V0(val) => &val.account_keys,
                VersionedMessage::V1(val) => &val.account_keys
            };

            let txn_summary = TransactionSummary{
                SLOT: slot,
                BANK_ID: bank_id,
                INDEX: val.index,
                SIGNATURE: *val.signature,
                IS_VOTE: val.is_vote,
                MESSAGE_TYPE: message_type,
                INSTRUCTION_COUNT: instructions.len(),
                PROGRAM_ADDRESS: accounts_involved_in_txn[program_index_in_instrucitons as usize],
                ACCOUNTS_INVOLVED: accounts_involved_in_txn.to_vec(),
                EXECUTION_STATUS: val_meta_data.status.is_err(),
                FEE_IN_LAMPORTS: val_meta_data.fee,
                COMPUTE_UNITS: val_meta_data.compute_units_consumed.unwrap_or_default(),
            };
            println!("TXN SUMMARY V3 {:#?}" , txn_summary);
        },
        // ReplicaTransactionInfoVersions::V0_0_2()
    }
}
   

#[unsafe(no_mangle)]
pub unsafe fn _create_plugin() -> *mut dyn GeyserPlugin  {
    let plugin  = Box::new(GeyserStreamPlugin);

    let raw_plugin = Box::into_raw(plugin);
    raw_plugin
}
