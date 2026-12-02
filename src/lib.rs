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
        compiled_instruction::CompiledInstruction
};
// solana_message::compiled_instruction::CompiledInstruction
#[derive(Debug)]
pub struct GeyserStreamPlugin;

#[derive(Debug)]
pub struct InstructionSummary {
    instruction_index: usize,
    instructions: CompiledInstruction,
    program_id: Address,
    accounts_involved_in_instruction: Vec<Address>,
}

 #[derive(Debug)]
pub struct TransactionSummary {
    SLOT: u64,
    BANK_ID: u64,
    SIGNATURE: Signature,
    INDEX: Option<usize>,
    IS_VOTE: bool,
    MESSAGE_TYPE: String,
    ACCOUNT_KEYS: Vec<Address>,
    INSTRUCTIONS: Vec<InstructionSummary>,
    // INSTRUCTIONS: Vec<CompiledInstruction>,
    // PROGRAM_ADDRESS: Vec<Address>,
    // ACCOUNTS_INVOLVED_IN_INSTRUCTIONS: Vec<Vec<Address>>,
    EXECUTION_STATUS: bool,
    FEE_IN_LAMPORTS: u64,
    COMPUTE_UNITS: Option<u64>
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
            ReplicaAccountInfoVersions::V0_0_3(_) => {
                // println!("ACCOUNT version 3 : lmaport {} , pubkey {:#?} , write_version {}", val.lamports, bs58::encode(val.pubkey).into_string(), val.write_version);
                println!("ACCOUNT VERSION 3");
                // if val.txn.is_some() {
                //     println!("This is the TXN INFO {:#?}" , val.txn);
                // }
                // println!(
                //     "
                //     slot: {}, bank_id: {}, pubkey: {}, lamports: {}, write_version: {}, data_len: {}", 
                //     slot,
                //     bank_id,
                //     bs58::encode(val.pubkey).into_string(),
                //     val.lamports,
                //     val.write_version,
                //     val.data.len(),
                // );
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
                set_transaction_summary(slot, bank_id, ReplicaTransactionInfoVersions::V0_0_1(val));
            },
            ReplicaTransactionInfoVersions::V0_0_2(val) => { 
                set_transaction_summary(slot, bank_id, ReplicaTransactionInfoVersions::V0_0_2(val));
            },
            ReplicaTransactionInfoVersions::V0_0_3(val) => {
                set_transaction_summary(slot, bank_id, ReplicaTransactionInfoVersions::V0_0_3(val));
            },

        }
        Ok(())
    }

    
}



fn set_transaction_summary(slot: u64, bank_id: u64, txn_meta_data: ReplicaTransactionInfoVersions )  {

    match txn_meta_data {
        ReplicaTransactionInfoVersions::V0_0_1(val) => {
            let val_meta_data = val.transaction_status_meta;
            let instructions = val.transaction.message().instructions();
            // ASK AI - for now i have only made ttxn summary for instructions length == 1 and also i am unware that if the length of the instrcutions are even more than two
            let message_type = match val.transaction.message() {
                SanitizedMessage::Legacy(_) => "Legacy".to_string(),
                SanitizedMessage::V0(_) => "V0".to_string(),
                SanitizedMessage::V1(_) => "V1".to_string(),
            };

            let accounts_involved_in_txn: Vec<Address> = val.transaction.message().account_keys().iter().copied().collect();

            let mut all_instructions_summary: Vec<InstructionSummary> = Vec::new();
            let mut instruction_index_counting = 0;

            for val in instructions.iter() {
                let mut accounts_in_single_instruction: Vec<Address> = Vec::new();
                for account_index in &val.accounts {
                    accounts_in_single_instruction.push(accounts_involved_in_txn[*account_index as usize]);
                }

                all_instructions_summary.push(InstructionSummary{
                    instruction_index: instruction_index_counting,
                    instructions: val.clone(),
                    program_id: accounts_involved_in_txn[val.program_id_index as usize],
                    accounts_involved_in_instruction: accounts_in_single_instruction
                });
                instruction_index_counting += 1;
            };
            
            let txn_summary = TransactionSummary{
                SLOT: slot,
                BANK_ID: bank_id,
                INDEX: None,
                SIGNATURE: *val.signature,
                IS_VOTE: val.is_vote,
                ACCOUNT_KEYS: accounts_involved_in_txn,
                INSTRUCTIONS: all_instructions_summary,
                MESSAGE_TYPE: message_type,
                EXECUTION_STATUS: val_meta_data.status.is_ok(),
                FEE_IN_LAMPORTS: val_meta_data.fee,
                COMPUTE_UNITS: val_meta_data.compute_units_consumed,
            };

            println!("TXN SUMMARY V1 {:#?}" , txn_summary);
        },
        ReplicaTransactionInfoVersions::V0_0_2(val) => {
            let val_meta_data = val.transaction_status_meta;
            let instructions = val.transaction.message().instructions();
            // ASK AI - for now i have only made ttxn summary for instructions length == 1 and also i am unware that if the length of the instrcutions are even more than two
            let message_type = match val.transaction.message() {
                SanitizedMessage::Legacy(_) => "Legacy".to_string(),
                SanitizedMessage::V0(_) => "V0".to_string(),
                SanitizedMessage::V1(_) => "V1".to_string(),
            };
            
            let accounts_involved_in_txn: Vec<Address> = val.transaction.message().account_keys().iter().copied().collect();

            let mut all_instructions_summary : Vec<InstructionSummary> = Vec::new();
            let mut instruction_index_counting = 0;

            for val in instructions.iter() {
                let mut accounts_in_single_instruction: Vec<Address> = Vec::new();
                for account_index in &val.accounts {
                    accounts_in_single_instruction.push(accounts_involved_in_txn[*account_index as usize]);
                }

                all_instructions_summary.push(InstructionSummary {
                    instruction_index: instruction_index_counting,
                    instructions: val.clone(), 
                    program_id: accounts_involved_in_txn[val.program_id_index as usize], 
                    accounts_involved_in_instruction:  accounts_in_single_instruction
                });
                instruction_index_counting += 1;
            };


            let txn_summary = TransactionSummary{
                SLOT: slot,
                BANK_ID: bank_id,
                INDEX: Some(val.index),
                SIGNATURE: *val.signature,
                IS_VOTE: val.is_vote,
                MESSAGE_TYPE: message_type,
                ACCOUNT_KEYS: accounts_involved_in_txn,
                INSTRUCTIONS: all_instructions_summary,
                EXECUTION_STATUS: val_meta_data.status.is_ok(),
                FEE_IN_LAMPORTS: val_meta_data.fee,
                COMPUTE_UNITS: val_meta_data.compute_units_consumed,
            };
            println!("TXN SUMMARY V2 {:#?}" , txn_summary);
        },
        ReplicaTransactionInfoVersions::V0_0_3(val) => {
            let val_txn_data = &val.transaction.message;
            let val_meta_data = val.transaction_status_meta;
            let instructions = val.transaction.message.instructions();
            // ASK AI - for now i have only made ttxn summary for instructions length == 1 and also i am unware that if the length of the instrcutions are even more than two
            let message_type = match val.transaction.message {
                VersionedMessage::Legacy(_) => "Legacy".to_string(),
                VersionedMessage::V0(_) => "V0".to_string(),
                VersionedMessage::V1(_) => "V1".to_string(),
            };

            let accounts_involved_in_txn = match val_txn_data {
                VersionedMessage::Legacy(val) => val.account_keys.clone() ,
                VersionedMessage::V0(val) => {
                    let mut alt_account_keys = val.account_keys.clone();
                    alt_account_keys.extend(
                        val_meta_data.loaded_addresses.writable.iter().copied()
                    );
                    alt_account_keys.extend(
                        val_meta_data.loaded_addresses.readonly.iter().copied()
                    );

                    alt_account_keys
                },
                VersionedMessage::V1(val) => val.account_keys.clone()
            };

            let mut all_instructions_summary: Vec<InstructionSummary> = Vec::new();
            let mut instruction_index_counting = 0;
            
            for val in instructions.iter() {
                let mut accounts_in_single_instruction: Vec<Address> = Vec::new();
                for account_index in &val.accounts {
                    accounts_in_single_instruction.push(accounts_involved_in_txn[*account_index as usize]);
                }
                all_instructions_summary.push(InstructionSummary{
                    instruction_index: instruction_index_counting,
                    instructions: val.clone(),
                    program_id: accounts_involved_in_txn[val.program_id_index as usize],
                    accounts_involved_in_instruction: accounts_in_single_instruction
                });
                instruction_index_counting += 1;
            };
            
            let txn_summary = TransactionSummary{
                SLOT: slot,
                BANK_ID: bank_id,
                INDEX: Some(val.index),
                SIGNATURE: *val.signature,
                IS_VOTE: val.is_vote,
                MESSAGE_TYPE: message_type,
                ACCOUNT_KEYS: accounts_involved_in_txn.to_vec(),
                INSTRUCTIONS: all_instructions_summary,
                EXECUTION_STATUS: val_meta_data.status.is_ok(),
                FEE_IN_LAMPORTS: val_meta_data.fee,
                COMPUTE_UNITS: val_meta_data.compute_units_consumed,
            };
            println!("TXN SUMMARY V3 {:#?}" , txn_summary);
        }
    }
}
   

#[unsafe(no_mangle)]
pub unsafe fn _create_plugin() -> *mut dyn GeyserPlugin  {
    let plugin  = Box::new(GeyserStreamPlugin);

    let raw_plugin = Box::into_raw(plugin);
    raw_plugin
}
