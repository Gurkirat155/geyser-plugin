use std::{fmt::Display, fs::{self, File}, io::{BufWriter, Write}, str::FromStr, sync::mpsc::{self, Receiver, SyncSender, TrySendError}, thread::{self, JoinHandle}};

use agave_geyser_plugin_interface::geyser_plugin_interface::{GeyserPlugin,Result as PluginResult, ReplicaAccountInfoVersions, ReplicaTransactionInfoVersions};

use solana_transaction_status::{ TransactionStatusMeta};
use solana_transaction::{sanitized::SanitizedTransaction as SanitizedTransaction_Transaction, versioned::VersionedTransaction};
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
use serde::{Serialize, Serializer, ser::SerializeSeq};
use serde_json::{to_string_pretty, to_string};


#[derive(Debug)]
pub struct GeyserStreamPlugin {
    event_sender: Option<SyncSender<PluginEvent>>,
    worker_handle: Option<JoinHandle<()>>
}

#[derive(Serialize, Debug)]
pub struct AccountSummary {
    slot: u64,
    bank_id: u64,
    #[serde(serialize_with = "serialize_display")]
    pubkey: Address,
    #[serde(serialize_with = "serialize_display")]
    owner: Address,
    lamports: u64,
    data: Vec<u8>,
    executable: bool,
    rent_epoch: u64,
    write_version: u64,
    #[serde(serialize_with = "serialize_display_option")]
    transaction_signature: Option<Signature>,
}

#[derive(Serialize, Debug)]
pub struct InstructionSummary {
    instruction_index: usize,
    instructions: CompiledInstruction,
    #[serde(serialize_with = "serialize_display")]
    program_id: Address,
    #[serde(serialize_with = "serialize_display_vec")]
    accounts_involved_in_instruction: Vec<Address>,
}

 #[derive(Serialize, Debug)]
pub struct TransactionSummary {
    SLOT: u64,
    BANK_ID: u64,
    #[serde(serialize_with = "serialize_display")]
    SIGNATURE: Signature,
    INDEX: Option<usize>,
    IS_VOTE: bool,
    MESSAGE_TYPE: String,
    #[serde(serialize_with = "serialize_display_vec")]
    ACCOUNT_KEYS: Vec<Address>,
    INSTRUCTIONS: Vec<InstructionSummary>,
    EXECUTION_STATUS: bool,
    FEE_IN_LAMPORTS: u64,
    COMPUTE_UNITS: Option<u64>
}

#[derive(Debug)]
pub enum PluginEvent{
    Account(AccountSummary),
    Transaction(TransactionSummary)
}

fn serialize_display<T, S>(value: &T, serializer: S) -> Result<S::Ok, S::Error> 
where T:Display, S: Serializer {
    serializer.collect_str(value)
}

fn serialize_display_vec<T, S>(values: &Vec<T>, serializer: S) -> Result<S::Ok, S::Error> 
where T:Display, S:Serializer {
    let mut seq = serializer.serialize_seq(Some(values.len()))?;

    for value in values {
        seq.serialize_element(&value.to_string())?;
    }

    seq.end()
}

fn serialize_display_option<T, S>(value: &Option<T>, serializer: S) -> Result<S::Ok, S::Error> 
where T:Display, S:Serializer {
    match value {
        Some(val) => serializer.collect_str(val),
        None => serializer.serialize_none()
    }
}


impl GeyserStreamPlugin {
    fn new() -> Self {
        Self {
            event_sender: None,
            worker_handle: None
        }
    }
}

impl GeyserPlugin for GeyserStreamPlugin {
    
    fn name(&self) -> &'static str {
        "geyser-stream-plugin"
    }

    fn on_load(&mut self, _config_file: &str, _is_reload: bool) -> PluginResult<()>{
        println!("On load function called by the agave validator and this is the config file {} and is_reload {}", _config_file, _is_reload );
        let (event_sender, event_receiver) = mpsc::sync_channel::<PluginEvent>(1000);
        self.event_sender = Some(event_sender);
        let handle = thread::spawn(move || {
            event_receiver_function(event_receiver);
        });
        self.worker_handle = Some(handle);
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
        println!("UPDATE ACCOUNT FOR BANK");
        // let log_account_details = |slot: u64, bankid: u64, pubkey: Address, owner: Address, lamports: u64, data: Vec<u8>, executable: bool, rent_epoch: u64, write_version:u64, transaction_signature: Option<Signature>| {
        //     println!("ACCOUNT VERSION slot:{}, bank id: {}, pubkey:{} owner: {}, lamports: {}, data: {:#?}, executable: {}, rent_epoch: {}, write_version: {}, transaction_signature: {:#?}", slot, bankid, pubkey, owner, lamports, data, executable, rent_epoch, write_version, transaction_signature);
        // };
        let event = match account {
            ReplicaAccountInfoVersions::V0_0_1(val) => {
                let account_summary = set_account_summary(slot, bank_id, bs58::encode(val.pubkey).into_string(), bs58::encode(val.owner).into_string(), val.lamports, val.data.to_vec(), val.executable, val.rent_epoch, val.write_version, None);
                PluginEvent::Account(account_summary)
            },
            ReplicaAccountInfoVersions::V0_0_2(val) => {
                let account_summary = set_account_summary(slot, bank_id, bs58::encode(val.pubkey).into_string(), bs58::encode(val.owner).into_string(), val.lamports, val.data.to_vec(), val.executable, val.rent_epoch, val.write_version, val.txn_signature.copied());
                PluginEvent::Account(account_summary)
            },
            ReplicaAccountInfoVersions::V0_0_3(val) => {
                let account_summary = set_account_summary(slot, bank_id, bs58::encode(val.pubkey).into_string(), bs58::encode(val.owner).into_string(), val.lamports, val.data.to_vec(), val.executable, val.rent_epoch, val.write_version, None);
                PluginEvent::Account(account_summary)
            }
        };

        match &self.event_sender {
            Some(event_sender) => {
                match event_sender.try_send(event){
                    Ok(_) => println!("ACCOUNT EVENT sent to worker thread"),
                    Err(TrySendError::Full(_)) => eprintln!("ACCOUNT EVENT NOT sent to worker thread because buffer is full"),
                    Err(TrySendError::Disconnected(_)) => eprintln!("ACCOUNT EVENT NOT sent to worker thread because receiver disconneted")
                }
            },
            None => {eprintln!("ACCOUNT event sender is not initialized");}
        };
        
        Ok(())
    }

    fn notify_transaction_for_bank(
        &self,
        transaction: ReplicaTransactionInfoVersions,
        slot: Slot,
        bank_id: BankId,
    ) -> PluginResult<()>
    {
        println!("NOTIFY TXN FOR BANK");

        // let log_details = | version: &str, signature: &Signature , is_vote: bool, transaction:    Option<&SanitizedTransaction_Transaction>, transaction_v3 : Option<&VersionedTransaction> ,transaction_status_meta: &TransactionStatusMeta  , index: Option<usize>| {
        //     println!("TRANSACTION VERSION {version}, SIGNATURE : {signature}, IS VOTE : {is_vote}, TRANSACTION : {transaction:#?}, TRANSACTION_V3 : {transaction_v3:#?}, TRANSACTION STATUS META: {transaction_status_meta:#?}, INDEX : {index:?}");
        // };

        let event = match transaction {
            ReplicaTransactionInfoVersions::V0_0_1(val) => {
               let transaction_summary = set_transaction_summary(slot, bank_id, ReplicaTransactionInfoVersions::V0_0_1(val));
               PluginEvent::Transaction(transaction_summary)
            },
            ReplicaTransactionInfoVersions::V0_0_2(val) => { 
                let transaction_summary = set_transaction_summary(slot, bank_id, ReplicaTransactionInfoVersions::V0_0_2(val));
                PluginEvent::Transaction(transaction_summary)
            },
            ReplicaTransactionInfoVersions::V0_0_3(val) => {
                let transaction_summary = set_transaction_summary(slot, bank_id, ReplicaTransactionInfoVersions::V0_0_3(val));
                PluginEvent::Transaction(transaction_summary)
            },
        };

        match &self.event_sender {
            Some(event_sender) => {
                match event_sender.try_send(event){
                    Ok(_) => println!("TRANSACTION EVENT sent to worker thread"),
                    Err(TrySendError::Full(_)) => eprintln!("TRANSACTION EVENT NOT sent to worker thread because buffer is full"),
                    Err(TrySendError::Disconnected(_)) => eprintln!("TRANSACTION EVENT NOT sent to worker thread because receiver disconneted")
                }
            },
            None => {eprintln!("TRANSACTION event sender is not initialized");}
        };
        Ok(())
    }

    fn on_unload(&mut self) { 
        println!("ON UNLOAD TRAIT FUNCTION CALLED");

        drop(self.event_sender.take());

        println!("Event sender dropped. Waiting for worker...");

        match self.worker_handle.take() {
            Some(worker_handle) => {
                match worker_handle.join() {
                    Ok(()) => println!("Worker thread exited successfully"),
                    Err(_) => eprintln!("Worker thread panicked"),
                }
            },
            None => println!("No worker handle found")
        }
        println!("GEYSER PLUGIN CLOSED");
    }
}



fn set_transaction_summary(slot: u64, bank_id: u64, txn_meta_data: ReplicaTransactionInfoVersions ) -> TransactionSummary {
    let txn_summary: TransactionSummary;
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
            
            txn_summary = TransactionSummary{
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

            // println!("TXN SUMMARY V1 {:#?}" , txn_summary);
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


            txn_summary = TransactionSummary{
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
            // println!("TXN SUMMARY V2 {:#?}" , txn_summary);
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
            
            txn_summary = TransactionSummary{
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
            // println!("TXN SUMMARY V3 {:#?}" , txn_summary);

        }
    }
    txn_summary
}

fn set_account_summary(slot: u64, bank_id: u64, pubkey: String, owner: String, lamports: u64, data: Vec<u8>, executable: bool, rent_epoch: u64, write_version: u64, transaction_signature: Option<Signature>) ->  AccountSummary{
    let pubkey_address_conversion_from_string = Address::from_str(&pubkey).expect("Invalid pubkey address");
    let owner_address_conversion_from_string = Address::from_str(&owner).expect("Invalid owner address");
    
    let account_summary = AccountSummary{
        slot,
        bank_id,
        pubkey: pubkey_address_conversion_from_string,
        owner: owner_address_conversion_from_string,
        lamports,
        data,
        executable,
        rent_epoch,
        write_version,
        transaction_signature
    };
    // println!(
    //     "ACCOUNT SUMMARY:
    //     Slot: {}
    //     Bank ID: {}
    //     Pubkey: {}
    //     Owner: {}
    //     Lamports: {}
    //     Data Length: {}
    //     Data (first 16 bytes): {:02x?}
    //     Executable: {}
    //     Rent Epoch: {}
    //     Write Version: {}
    //     Transaction Signature: {:?}",
    //     account_summary.slot,
    //     account_summary.bank_id,
    //     account_summary.pubkey,
    //     account_summary.owner,
    //     account_summary.lamports,
    //     account_summary.data.len(),
    //     &account_summary.data[
    //         ..account_summary.data.len().min(16)
    //     ],
    //     account_summary.executable,
    //     account_summary.rent_epoch,
    //     account_summary.write_version,
    //     account_summary.transaction_signature,
    // );
    account_summary
}
   
fn event_receiver_function(event_receiver: Receiver<PluginEvent>) {

    let account_file = File::create("accounts_data.jsonl").expect("account data file not created");
    let txn_file = File::create("txn_data.jsonl").expect("txn data file not created");

    let mut account_writer = BufWriter::new(account_file);
    let mut txn_writer = BufWriter::new(txn_file);

    while let Ok(event_payload) = event_receiver.recv() {
        match event_payload {
            PluginEvent::Account(account_summary) => {
                // println!("ACCOUNT SUMMARY IN WORKER THREAD {:#?}", account_summary)
                println!("ACCOUNT SUMMARY IN WORKER THREAD");
                let account_data = match to_string(&account_summary) {
                    Ok(val) => val,
                    Err(e) => {
                        eprintln!("The ACCOUNT data didn't convert {:#?}", e);
                        continue;
                    }
                };
                if let Err(e) = writeln!(account_writer, "{}", account_data) {
                    eprintln!("Unable to to write account data on DISK {:#?}", e);
                }
            },
            PluginEvent::Transaction(transaction_summary) => { 
                println!("TRANSACTION SUMMARY IN WORKER THREAD {:#?}", transaction_summary);
                // println!("TRANSACTION SUMMARY IN WORKER THREAD");
                let txn_data = match to_string(&transaction_summary) {
                    Ok(val) => {
                        println!("THIS IS TXN SUMMARY AFTER CONVERSION {val}");
                        val
                    },
                    Err(e) => {
                        eprintln!("The TXN data didn't convert to json {:#?}", e);
                        continue;
                    }
                };
                if let Err(e) = writeln!(txn_writer, "{}", txn_data) {
                    eprintln!("Unable to to write txn data on DISK {:#?}", e);
                }
            }
        }
    }

    if let Err(e) = account_writer.flush() {
        eprintln!("Failed to flush JSONL writer: {e}")
    }
    if let Err(e) = txn_writer.flush() {
        eprintln!("Failed to flush JSONL writer: {e}")
    }
    println!("INGESTION WORKER SHUTTING DOWN");
}

#[unsafe(no_mangle)]
pub unsafe fn _create_plugin() -> *mut dyn GeyserPlugin  {
    let plugin  = Box::new(GeyserStreamPlugin::new());

    let raw_plugin = Box::into_raw(plugin);
    raw_plugin
}
