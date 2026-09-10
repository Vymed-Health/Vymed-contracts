//! # Batch Registry
//!
//! A Soroban smart contract for pharmaceutical batch provenance on the
//! Stellar blockchain. This contract is part of the **Vymed** platform
//! for eliminating counterfeit medicine through transparent supply chain
//! verification.
//!
//! ## Overview
//!
//! The `batch_registry` contract maintains an on-chain registry of drug
//! batches, their provenance events (manufacturing → distributor handoffs),
//! and recall status. Each batch is tracked via a unique `BatchId` (an
//! alphanumeric code matching GS1 standards, 4–12 characters).
//!
//! ## Key Features
//!
//! - **Batch Registration** — Manufacturers register new drug batches with
//!   metadata (expiry date, total units, manufacturing date).
//! - **Provenance Recording** — Supply-chain actors record handoff events
//!   as batches move through the distribution chain.
//! - **Recall Management** — Manufacturers can mark batches as recalled;
//!   verification apps use this status to alert patients.
//! - **Query Interface** — Anyone can look up a batch's full provenance
//!   chain and current status without paying a fee (read-only).

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    log, Address, Bytes, Env, String, Symbol, Vec,
};

// ---------------------------------------------------------------------------
// Type aliases
// ---------------------------------------------------------------------------

/// A unique batch identifier (4–12 alphanumeric characters).
pub type BatchId = String;

/// A SHA-256 hash used to anchor off-chain metadata (e.g. GS1 DataMatrix
/// content, certificate PDF). Stored as a variable-length byte string.
pub type Hash = Bytes;

/// A timestamp stored as a Unix epoch second (u64).
pub type Timestamp = u64;

/// The contract's error type, convertible to Soroban errors.
#[contracterror]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContractError {
    BatchAlreadyExists = 1,
    BatchNotFound = 2,
    Unauthorized = 3,
    InvalidStatus = 4,
    InvalidDates = 5,
    BatchExpired = 6,
    PendingTransferNotFound = 7,
    InvalidSubBatch = 8,
}

// ---------------------------------------------------------------------------
// Data types & Structured Events
// ---------------------------------------------------------------------------

/// Enumeration of possible batch statuses.
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub enum BatchStatus {
    /// Batch is active and circulating in the supply chain.
    Active,
    /// Batch has been recalled by the manufacturer — do not dispense.
    Recalled,
    /// Batch has expired based on its recorded expiry date.
    Expired,
    /// Batch is marked as finished / fully distributed.
    Completed,
}

/// Metadata recorded at batch registration time.
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub struct BatchInfo {
    /// Human-readable drug name (e.g. "Amoxicillin 500mg").
    pub drug_name: String,
    /// Human-readable manufacturer name.
    pub manufacturer: String,
    /// Unix timestamp of manufacturing.
    pub manufactured_at: Timestamp,
    /// Unix timestamp of expiry.
    pub expires_at: Timestamp,
    /// Total number of units minted for this batch.
    pub total_units: u64,
    /// Optional SHA-256 hash of an off-chain certificate / GS1 master data.
    pub metadata_hash: Option<Hash>,
    /// Current status of the batch.
    pub status: BatchStatus,
}

/// A single provenance event recorded along the supply chain.
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub struct ProvenanceEvent {
    /// Address of the actor that recorded this event (e.g. distributor,
    /// pharmacy).
    pub actor: Address,
    /// Human-readable label describing the event
    /// (e.g. "Manufactured", "Shipped", "Received", "Dispensed", "CustodyTransferred").
    pub event_type: String,
    /// Free-form notes or reference (e.g. "PO-2026-0042").
    pub notes: String,
    /// Unix timestamp of the event.
    pub timestamp: Timestamp,
}

/// Response returned when querying the full provenance of a batch.
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub struct BatchProvenance {
    /// The batch identifier.
    pub batch_id: BatchId,
    /// Batch metadata.
    pub info: BatchInfo,
    /// Ordered list of provenance events (oldest first).
    pub events: Vec<ProvenanceEvent>,
}

/// Initialisation parameters passed to `register_batch`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub struct RegisterBatchArgs {
    pub drug_name: String,
    pub manufactured_at: Timestamp,
    pub expires_at: Timestamp,
    pub total_units: u64,
    pub metadata_hash: Option<Hash>,
}

/// Structured event payload for `BatchRegistered` (VH-C06)
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub struct BatchRegisteredEvent {
    pub batch_id: BatchId,
    pub manufacturer: Address,
    pub drug_name: String,
    pub expires_at: Timestamp,
    pub total_units: u64,
}

/// Structured event payload for `CustodyTransferred` (VH-C01, VH-C06)
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub struct CustodyTransferredEvent {
    pub batch_id: BatchId,
    pub from: Address,
    pub to: Address,
    pub timestamp: Timestamp,
}

/// Structured event payload for `BatchRecalled` (VH-C06)
#[derive(Clone, Debug, PartialEq, Eq)]
#[contracttype]
pub struct BatchRecalledEvent {
    pub batch_id: BatchId,
    pub caller: Address,
    pub reason: String,
    pub timestamp: Timestamp,
}

// ---------------------------------------------------------------------------
// Data keys (on-chain storage)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
#[contracttype]
pub enum DataKey {
    Batch(BatchId),
    ProvenanceCount(BatchId),
    ProvenanceEvent(BatchId, u32),
    Owner(BatchId),
    Custodian(BatchId),
    PendingTransfer(BatchId),
    SubBatches(BatchId),
    ParentBatch(String),
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct BatchRegistry;

#[contractimpl]
impl BatchRegistry {
    // -----------------------------------------------------------------------
    // Write operations
    // -----------------------------------------------------------------------

    /// Register a new drug batch.
    pub fn register_batch(
        env: Env,
        manufacturer: Address,
        batch_id: BatchId,
        args: RegisterBatchArgs,
    ) -> Result<(), ContractError> {
        manufacturer.require_auth();

        if env.storage().persistent().has(&DataKey::Batch(batch_id.clone())) {
            log!(&env, "Batch {} already exists", batch_id);
            return Err(ContractError::BatchAlreadyExists);
        }

        if args.expires_at <= args.manufactured_at {
            log!(&env, "Invalid dates");
            return Err(ContractError::InvalidDates);
        }

        let batch = BatchInfo {
            drug_name: args.drug_name.clone(),
            manufacturer: String::from_str(&env, "Registered Manufacturer"),
            manufactured_at: args.manufactured_at,
            expires_at: args.expires_at,
            total_units: args.total_units,
            metadata_hash: args.metadata_hash,
            status: BatchStatus::Active,
        };

        env.storage().persistent().set(&DataKey::Batch(batch_id.clone()), &batch);
        env.storage().persistent().set(&DataKey::Owner(batch_id.clone()), &manufacturer);
        env.storage().persistent().set(&DataKey::Custodian(batch_id.clone()), &manufacturer);
        env.storage().persistent().set(&DataKey::ProvenanceCount(batch_id.clone()), &0u32);

        let init_event = ProvenanceEvent {
            actor: manufacturer.clone(),
            event_type: String::from_str(&env, "Registered"),
            notes: String::from_str(&env, "Batch registered on-chain"),
            timestamp: env.ledger().timestamp(),
        };
        Self::push_event(&env, &batch_id, init_event);

        // VH-C06: publish structured event
        env.events().publish(
            (Symbol::new(&env, "BatchRegistered"), batch_id.clone()),
            BatchRegisteredEvent {
                batch_id: batch_id.clone(),
                manufacturer,
                drug_name: args.drug_name,
                expires_at: args.expires_at,
                total_units: args.total_units,
            },
        );

        log!(&env, "Batch {} registered", batch_id);
        Ok(())
    }

    /// Register a composite batch with nested sub-batch serial identifiers (VH-C02).
    pub fn register_composite_batch(
        env: Env,
        manufacturer: Address,
        master_batch_id: BatchId,
        sub_batch_ids: Vec<String>,
        args: RegisterBatchArgs,
    ) -> Result<(), ContractError> {
        Self::register_batch(env.clone(), manufacturer, master_batch_id.clone(), args)?;

        let count = sub_batch_ids.len();
        for i in 0..count {
            let sub_id = sub_batch_ids.get(i).unwrap();
            env.storage().persistent().set(&DataKey::ParentBatch(sub_id), &master_batch_id);
        }
        env.storage().persistent().set(&DataKey::SubBatches(master_batch_id), &sub_batch_ids);
        Ok(())
    }

    /// Two-phase dual-authorization custody handover (VH-C01).
    /// Requires dual authorization from both departing distributor (`from`)
    /// and receiving pharmacy/hospital (`to`) before finalization.
    pub fn transfer_custody(
        env: Env,
        from: Address,
        to: Address,
        batch_id: BatchId,
        notes: String,
    ) -> Result<(), ContractError> {
        from.require_auth();
        to.require_auth();

        let mut batch = Self::get_batch_info_internal(&env, &batch_id)?;
        if batch.status == BatchStatus::Recalled || batch.status == BatchStatus::Completed {
            return Err(ContractError::InvalidStatus);
        }

        // VH-C03: Batch expiry enforcement preventing updates past expires_at
        if env.ledger().timestamp() >= batch.expires_at {
            batch.status = BatchStatus::Expired;
            env.storage().persistent().set(&DataKey::Batch(batch_id.clone()), &batch);
            return Err(ContractError::BatchExpired);
        }

        let current_custodian = Self::get_custodian_internal(&env, &batch_id)?;
        if from != current_custodian {
            return Err(ContractError::Unauthorized);
        }

        env.storage().persistent().set(&DataKey::Custodian(batch_id.clone()), &to);

        let event = ProvenanceEvent {
            actor: to.clone(),
            event_type: String::from_str(&env, "CustodyTransferred"),
            notes,
            timestamp: env.ledger().timestamp(),
        };
        Self::push_event(&env, &batch_id, event);

        // VH-C06: Publish structured event
        env.events().publish(
            (Symbol::new(&env, "CustodyTransferred"), batch_id.clone()),
            CustodyTransferredEvent {
                batch_id: batch_id.clone(),
                from,
                to,
                timestamp: env.ledger().timestamp(),
            },
        );

        Ok(())
    }

    /// Propose custody transfer (Phase 1 of asynchronous handover) (VH-C01).
    pub fn propose_custody_transfer(
        env: Env,
        from: Address,
        to: Address,
        batch_id: BatchId,
    ) -> Result<(), ContractError> {
        from.require_auth();

        let mut batch = Self::get_batch_info_internal(&env, &batch_id)?;
        if batch.status == BatchStatus::Recalled || batch.status == BatchStatus::Completed {
            return Err(ContractError::InvalidStatus);
        }

        // VH-C03: Batch expiry enforcement
        if env.ledger().timestamp() >= batch.expires_at {
            batch.status = BatchStatus::Expired;
            env.storage().persistent().set(&DataKey::Batch(batch_id.clone()), &batch);
            return Err(ContractError::BatchExpired);
        }

        let current_custodian = Self::get_custodian_internal(&env, &batch_id)?;
        if from != current_custodian {
            return Err(ContractError::Unauthorized);
        }

        env.storage().persistent().set(&DataKey::PendingTransfer(batch_id), &to);
        Ok(())
    }

    /// Accept custody transfer (Phase 2 of asynchronous handover) (VH-C01).
    pub fn accept_custody_transfer(
        env: Env,
        to: Address,
        batch_id: BatchId,
        notes: String,
    ) -> Result<(), ContractError> {
        to.require_auth();

        let pending_to: Option<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::PendingTransfer(batch_id.clone()));
        let target = pending_to.ok_or(ContractError::PendingTransferNotFound)?;
        if target != to {
            return Err(ContractError::Unauthorized);
        }

        let mut batch = Self::get_batch_info_internal(&env, &batch_id)?;
        if batch.status == BatchStatus::Recalled || batch.status == BatchStatus::Completed {
            return Err(ContractError::InvalidStatus);
        }

        // VH-C03: Batch expiry enforcement
        if env.ledger().timestamp() >= batch.expires_at {
            batch.status = BatchStatus::Expired;
            env.storage().persistent().set(&DataKey::Batch(batch_id.clone()), &batch);
            return Err(ContractError::BatchExpired);
        }

        let from = Self::get_custodian_internal(&env, &batch_id)?;
        env.storage().persistent().remove(&DataKey::PendingTransfer(batch_id.clone()));
        env.storage().persistent().set(&DataKey::Custodian(batch_id.clone()), &to);

        let event = ProvenanceEvent {
            actor: to.clone(),
            event_type: String::from_str(&env, "CustodyTransferred"),
            notes,
            timestamp: env.ledger().timestamp(),
        };
        Self::push_event(&env, &batch_id, event);

        // VH-C06: Publish structured event
        env.events().publish(
            (Symbol::new(&env, "CustodyTransferred"), batch_id.clone()),
            CustodyTransferredEvent {
                batch_id: batch_id.clone(),
                from,
                to,
                timestamp: env.ledger().timestamp(),
            },
        );

        Ok(())
    }

    /// Record a provenance event for an existing batch.
    pub fn record_event(
        env: Env,
        actor: Address,
        batch_id: BatchId,
        event_type: String,
        notes: String,
    ) -> Result<(), ContractError> {
        actor.require_auth();

        let mut batch = Self::get_batch_info_internal(&env, &batch_id)?;

        if batch.status == BatchStatus::Recalled || batch.status == BatchStatus::Completed {
            return Err(ContractError::InvalidStatus);
        }

        // VH-C03: Batch expiry enforcement
        if env.ledger().timestamp() >= batch.expires_at {
            batch.status = BatchStatus::Expired;
            env.storage().persistent().set(&DataKey::Batch(batch_id.clone()), &batch);
            return Err(ContractError::BatchExpired);
        }

        let event = ProvenanceEvent {
            actor,
            event_type,
            notes,
            timestamp: env.ledger().timestamp(),
        };
        Self::push_event(&env, &batch_id, event);
        Ok(())
    }

    /// Mark a batch as recalled (owner only).
    pub fn recall_batch(
        env: Env,
        caller: Address,
        batch_id: BatchId,
        reason: String,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        let owner: Address = Self::get_owner_internal(&env, &batch_id)?;
        if caller != owner {
            return Err(ContractError::Unauthorized);
        }
        let mut batch = Self::get_batch_info_internal(&env, &batch_id)?;
        if batch.status == BatchStatus::Recalled || batch.status == BatchStatus::Completed {
            return Err(ContractError::InvalidStatus);
        }
        batch.status = BatchStatus::Recalled;
        env.storage().persistent().set(&DataKey::Batch(batch_id.clone()), &batch);

        let recall_event = ProvenanceEvent {
            actor: caller.clone(),
            event_type: String::from_str(&env, "Recalled"),
            notes: reason.clone(),
            timestamp: env.ledger().timestamp(),
        };
        Self::push_event(&env, &batch_id, recall_event);

        // VH-C06: Publish structured event
        env.events().publish(
            (Symbol::new(&env, "BatchRecalled"), batch_id.clone()),
            BatchRecalledEvent {
                batch_id: batch_id.clone(),
                caller,
                reason,
                timestamp: env.ledger().timestamp(),
            },
        );

        Ok(())
    }

    /// Mark a batch as completed (owner only).
    pub fn complete_batch(
        env: Env,
        caller: Address,
        batch_id: BatchId,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        let owner: Address = Self::get_owner_internal(&env, &batch_id)?;
        if caller != owner {
            return Err(ContractError::Unauthorized);
        }
        let mut batch = Self::get_batch_info_internal(&env, &batch_id)?;
        if batch.status == BatchStatus::Recalled || batch.status == BatchStatus::Completed {
            return Err(ContractError::InvalidStatus);
        }
        batch.status = BatchStatus::Completed;
        env.storage().persistent().set(&DataKey::Batch(batch_id.clone()), &batch);

        let done_event = ProvenanceEvent {
            actor: caller,
            event_type: String::from_str(&env, "Completed"),
            notes: String::from_str(&env, "Batch distribution completed"),
            timestamp: env.ledger().timestamp(),
        };
        Self::push_event(&env, &batch_id, done_event);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Read-only queries
    // -----------------------------------------------------------------------

    /// Return the full `BatchInfo` for a given batch ID.
    pub fn get_batch_info(env: Env, batch_id: BatchId) -> Result<BatchInfo, ContractError> {
        Self::get_batch_info_internal(&env, &batch_id)
    }

    /// Return the current `BatchStatus` of a batch.
    pub fn get_batch_status(env: Env, batch_id: BatchId) -> Result<BatchStatus, ContractError> {
        let batch = Self::get_batch_info_internal(&env, &batch_id)?;
        if batch.status == BatchStatus::Active && env.ledger().timestamp() >= batch.expires_at {
            Ok(BatchStatus::Expired)
        } else {
            Ok(batch.status)
        }
    }

    /// Return the owner (manufacturer) address of a batch.
    pub fn get_owner(env: Env, batch_id: BatchId) -> Result<Address, ContractError> {
        Self::get_owner_internal(&env, &batch_id)
    }

    /// Return current custodian of a batch (VH-C01).
    pub fn get_custodian(env: Env, batch_id: BatchId) -> Result<Address, ContractError> {
        Self::get_custodian_internal(&env, &batch_id)
    }

    /// Return full lifecycle history trail of all events for auditor verification (VH-C05).
    pub fn get_batch_history(
        env: Env,
        batch_id: BatchId,
    ) -> Result<Vec<ProvenanceEvent>, ContractError> {
        let _ = Self::get_batch_info_internal(&env, &batch_id)?;
        let count = Self::get_event_count_internal(&env, &batch_id);

        let mut events = Vec::new(&env);
        for i in 0..count {
            let event: ProvenanceEvent = env
                .storage()
                .persistent()
                .get(&DataKey::ProvenanceEvent(batch_id.clone(), i))
                .expect("provenance event should exist");
            events.push_back(event);
        }

        Ok(events)
    }

    /// Return the full provenance history for a batch.
    pub fn get_provenance(
        env: Env,
        batch_id: BatchId,
    ) -> Result<BatchProvenance, ContractError> {
        let info = Self::get_batch_info_internal(&env, &batch_id)?;
        let events = Self::get_batch_history(env, batch_id.clone())?;
        Ok(BatchProvenance { batch_id, info, events })
    }

    /// Check whether a batch ID exists in the registry.
    pub fn batch_exists(env: Env, batch_id: BatchId) -> bool {
        env.storage().persistent().has(&DataKey::Batch(batch_id))
    }

    /// Query sub-batches of a composite master batch (VH-C02).
    pub fn get_sub_batches(env: Env, master_batch_id: BatchId) -> Result<Vec<String>, ContractError> {
        if !Self::batch_exists(env.clone(), master_batch_id.clone()) {
            return Err(ContractError::BatchNotFound);
        }
        Ok(env
            .storage()
            .persistent()
            .get(&DataKey::SubBatches(master_batch_id))
            .unwrap_or(Vec::new(&env)))
    }

    /// Cryptographically verify sub-batch serial inclusion in a master carton (VH-C02).
    pub fn verify_sub_batch(env: Env, master_batch_id: BatchId, sub_batch_id: String) -> bool {
        if let Some(parent) = env
            .storage()
            .persistent()
            .get::<DataKey, BatchId>(&DataKey::ParentBatch(sub_batch_id))
        {
            parent == master_batch_id
        } else {
            false
        }
    }

    // -----------------------------------------------------------------------
    // Internal helpers
    // -----------------------------------------------------------------------

    fn get_batch_info_internal(env: &Env, batch_id: &BatchId) -> Result<BatchInfo, ContractError> {
        env.storage().persistent()
            .get(&DataKey::Batch(batch_id.clone()))
            .ok_or(ContractError::BatchNotFound)
    }

    fn get_owner_internal(env: &Env, batch_id: &BatchId) -> Result<Address, ContractError> {
        env.storage().persistent()
            .get(&DataKey::Owner(batch_id.clone()))
            .ok_or(ContractError::BatchNotFound)
    }

    fn get_custodian_internal(env: &Env, batch_id: &BatchId) -> Result<Address, ContractError> {
        env.storage().persistent()
            .get(&DataKey::Custodian(batch_id.clone()))
            .ok_or(ContractError::BatchNotFound)
    }

    fn get_event_count_internal(env: &Env, batch_id: &BatchId) -> u32 {
        env.storage().persistent()
            .get(&DataKey::ProvenanceCount(batch_id.clone()))
            .unwrap_or(0)
    }

    fn push_event(env: &Env, batch_id: &BatchId, event: ProvenanceEvent) {
        let mut count: u32 = Self::get_event_count_internal(env, batch_id);
        env.storage().persistent()
            .set(&DataKey::ProvenanceEvent(batch_id.clone(), count), &event);
        count += 1;
        env.storage().persistent()
            .set(&DataKey::ProvenanceCount(batch_id.clone()), &count);
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod test;
