use std::sync::atomic::{AtomicU64, Ordering};


#[derive(Debug)]
pub struct IngestionMetrics {
    pub account_events_sent: AtomicU64,
    pub txn_events_sent: AtomicU64,
    pub account_events_received_in_thread: AtomicU64,
    pub txn_events_received_in_thread: AtomicU64,
    pub account_events_serialized: AtomicU64,
    pub txn_events_serialized: AtomicU64,
    pub account_events_serialization_failures: AtomicU64,
    pub txn_events_serialization_failures: AtomicU64,
    pub account_events_accepted_by_writer: AtomicU64,
    pub txn_events_accepted_by_writer: AtomicU64,
    pub account_events_write_failures: AtomicU64,
    pub txn_events_write_failures: AtomicU64,
    pub account_events_flush_failures: AtomicU64,
    pub txn_events_flush_failures: AtomicU64,
    pub channel_disconnected: AtomicU64,
    pub queue_full_account_drops: AtomicU64,
    pub queue_full_txn_drops: AtomicU64,
}

impl IngestionMetrics {
    pub fn print_report(&self) {
        println!("========== INGESTION METRICS ==========");

        println!(
            "Account events enqueued: {}",
            self.account_events_sent.load(Ordering::Relaxed)
        );

        println!(
            "Transaction events enqueued: {}",
            self.txn_events_sent.load(Ordering::Relaxed)
        );

        println!(
            "Account events received: {}",
            self.account_events_received_in_thread.load(Ordering::Relaxed)
        );

        println!(
            "Transaction events received: {}",
            self.txn_events_received_in_thread.load(Ordering::Relaxed)
        );

        println!(
            "Account events serialized: {}",
            self.account_events_serialized.load(Ordering::Relaxed)
        );

        println!(
            "Transaction events serialized: {}",
            self.txn_events_serialized.load(Ordering::Relaxed)
        );

        println!(
            "Account serialization failures: {}",
            self.account_events_serialization_failures.load(Ordering::Relaxed)
        );

        println!(
            "Transaction serialization failures: {}",
            self.txn_events_serialization_failures.load(Ordering::Relaxed)
        );

        println!(
            "Account events written: {}",
            self.account_events_accepted_by_writer.load(Ordering::Relaxed)
        );

        println!(
            "Transaction events written: {}",
            self.txn_events_accepted_by_writer.load(Ordering::Relaxed)
        );

        println!(
            "Account write failures: {}",
            self.account_events_write_failures.load(Ordering::Relaxed)
        );

        println!(
            "Transaction write failures: {}",
            self.txn_events_write_failures.load(Ordering::Relaxed)
        );

        println!(
            "Account flush failures: {}",
            self.account_events_flush_failures.load(Ordering::Relaxed)
        );

        println!(
            "Transaction flush failures: {}",
            self.txn_events_flush_failures.load(Ordering::Relaxed)
        );

        println!(
            "Account queue drops: {}",
            self.queue_full_account_drops.load(Ordering::Relaxed)
        );

        println!(
            "Transaction queue drops: {}",
            self.queue_full_txn_drops.load(Ordering::Relaxed)
        );

        println!("=======================================");
    }
}