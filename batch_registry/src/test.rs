//! Unit tests for the `batch_registry` Soroban contract.
//!
//! Run with:
//! ```bash
//! cargo test
//! ```

#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, BytesN, Env, String, Vec,
};

/// Helper to create a test environment with a default manufacturer address.
fn setup_test() -> (Env, Address) {
    let env = Env::default();
    let manufacturer = Address::generate(&env);
    env.mock_all_auths();
    (env, manufacturer)
}

/// Helper for valid `RegisterBatchArgs`.
fn valid_args(env: &Env) -> RegisterBatchArgs {
    RegisterBatchArgs {
        drug_name: String::from_str(env, "Amoxicillin 500mg"),
        manufactured_at: 1_700_000_000,
        expires_at: 1_800_000_000,
        total_units: 10_000,
        metadata_hash: None,
    }
}

// ---------------------------------------------------------------------------
// Registration tests
// ---------------------------------------------------------------------------

#[test]
fn test_register_batch_success() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "BATCH001");

    let args = valid_args(&env);
    let result = BatchRegistry::register_batch(
        env.clone(),
        manufacturer.clone(),
        batch_id.clone(),
        args,
    );
    assert!(result.is_ok());

    let info = BatchRegistry::get_batch_info(env.clone(), batch_id.clone()).unwrap();
    assert_eq!(info.drug_name, String::from_str(&env, "Amoxicillin 500mg"));
    assert_eq!(info.total_units, 10_000);
    assert_eq!(info.status, BatchStatus::Active);

    // Check provenance contains initial registration event
    let provenance = BatchRegistry::get_provenance(env.clone(), batch_id.clone()).unwrap();
    assert_eq!(provenance.events.len(), 1);
    assert_eq!(
        provenance.events.get(0).unwrap().event_type,
        String::from_str(&env, "Registered")
    );
}


#[test]
fn test_register_batch_duplicate() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "DUP001");

    let args = valid_args(&env);
    assert!(BatchRegistry::register_batch(
        env.clone(),
        manufacturer.clone(),
        batch_id.clone(),
        args.clone(),
    )
    .is_ok());

    let result = BatchRegistry::register_batch(
        env.clone(),
        manufacturer.clone(),
        batch_id.clone(),
        args,
    );
    assert_eq!(result, Err(ContractError::BatchAlreadyExists));
}

#[test]
fn test_register_batch_invalid_dates() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "BAD001");

    let args = RegisterBatchArgs {
        drug_name: String::from_str(&env, "Test Drug"),
        manufactured_at: 1_800_000_000,
        expires_at: 1_700_000_000,
        total_units: 100,
        metadata_hash: None,
    };

    let result = BatchRegistry::register_batch(
        env.clone(),
        manufacturer.clone(),
        batch_id,
        args,
    );
    assert_eq!(result, Err(ContractError::InvalidDates));
}

#[test]
fn test_batch_exists() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "EXISTS01");

    assert!(!BatchRegistry::batch_exists(env.clone(), batch_id.clone()));

    let args = valid_args(&env);
    BatchRegistry::register_batch(env.clone(), manufacturer, batch_id.clone(), args).unwrap();

    assert!(BatchRegistry::batch_exists(env.clone(), batch_id));
}

#[test]
fn test_get_nonexistent_batch_info() {
    let env = Env::default();
    let batch_id = String::from_str(&env, "GHOST999");
    let result = BatchRegistry::get_batch_info(env.clone(), batch_id);
    assert_eq!(result, Err(ContractError::BatchNotFound));
}

// ---------------------------------------------------------------------------
// Provenance event tests
// ---------------------------------------------------------------------------

#[test]
fn test_record_event_success() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "EVT001");

    let args = valid_args(&env);
    BatchRegistry::register_batch(env.clone(), manufacturer.clone(), batch_id.clone(), args)
        .unwrap();

    let distributor = Address::generate(&env);
    let result = BatchRegistry::record_event(
        env.clone(),
        distributor.clone(),
        batch_id.clone(),
        String::from_str(&env, "Shipped"),
        String::from_str(&env, "To Distributor A"),
    );
    assert!(result.is_ok());

    let provenance = BatchRegistry::get_provenance(env.clone(), batch_id.clone()).unwrap();
    assert_eq!(provenance.events.len(), 2);
    assert_eq!(
        provenance.events.get(1).unwrap().event_type,
        String::from_str(&env, "Shipped")
    );
}

#[test]
fn test_record_event_on_nonexistent_batch() {
    let (env, _) = setup_test();
    let batch_id = String::from_str(&env, "NONEXIST");

    let result = BatchRegistry::record_event(
        env.clone(),
        Address::generate(&env),
        batch_id,
        String::from_str(&env, "Test"),
        String::from_str(&env, "Should fail"),
    );
    assert_eq!(result, Err(ContractError::BatchNotFound));
}


// ---------------------------------------------------------------------------
// Recall tests
// ---------------------------------------------------------------------------

#[test]
fn test_recall_batch_success() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "REC001");

    let args = valid_args(&env);
    BatchRegistry::register_batch(env.clone(), manufacturer.clone(), batch_id.clone(), args)
        .unwrap();

    let reason = String::from_str(&env, "Quality control failure");
    let result = BatchRegistry::recall_batch(
        env.clone(),
        manufacturer.clone(),
        batch_id.clone(),
        reason,
    );
    assert!(result.is_ok());

    let info = BatchRegistry::get_batch_info(env.clone(), batch_id.clone()).unwrap();
    assert_eq!(info.status, BatchStatus::Recalled);
}

#[test]
fn test_recall_batch_unauthorized() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "REC002");

    let args = valid_args(&env);
    BatchRegistry::register_batch(env.clone(), manufacturer, batch_id.clone(), args).unwrap();

    let random = Address::generate(&env);
    let result = BatchRegistry::recall_batch(
        env.clone(),
        random,
        batch_id,
        String::from_str(&env, "Testing"),
    );
    assert_eq!(result, Err(ContractError::Unauthorized));
}

#[test]
fn test_recall_nonexistent_batch() {
    let (env, _) = setup_test();
    let result = BatchRegistry::recall_batch(
        env.clone(),
        Address::generate(&env),
        String::from_str(&env, "FAKE001"),
        String::from_str(&env, "N/A"),
    );
    assert_eq!(result, Err(ContractError::BatchNotFound));
}

// ---------------------------------------------------------------------------
// Complete batch tests
// ---------------------------------------------------------------------------

#[test]
fn test_complete_batch_success() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "COMP001");

    let args = valid_args(&env);
    BatchRegistry::register_batch(env.clone(), manufacturer.clone(), batch_id.clone(), args)
        .unwrap();

    let result = BatchRegistry::complete_batch(env.clone(), manufacturer.clone(), batch_id.clone());
    assert!(result.is_ok());

    let info = BatchRegistry::get_batch_info(env.clone(), batch_id).unwrap();
    assert_eq!(info.status, BatchStatus::Completed);
}

#[test]
fn test_complete_recalled_batch_fails() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "COMP002");

    let args = valid_args(&env);
    BatchRegistry::register_batch(env.clone(), manufacturer.clone(), batch_id.clone(), args)
        .unwrap();

    BatchRegistry::recall_batch(
        env.clone(),
        manufacturer.clone(),
        batch_id.clone(),
        String::from_str(&env, "Reason"),
    )
    .unwrap();

    let result = BatchRegistry::complete_batch(env.clone(), manufacturer, batch_id);
    assert_eq!(result, Err(ContractError::InvalidStatus));
}

// ---------------------------------------------------------------------------
// Full provenance query tests
// ---------------------------------------------------------------------------

#[test]
fn test_full_provenance_flow() {
    let (env, manufacturer) = setup_test();
    let batch_id = String::from_str(&env, "FLOW001");

    let args = valid_args(&env);
    BatchRegistry::register_batch(env.clone(), manufacturer.clone(), batch_id.clone(), args)
        .unwrap();

    let dist_a = Address::generate(&env);
    let dist_b = Address::generate(&env);

    BatchRegistry::record_event(
        env.clone(),
        dist_a.clone(),
        batch_id.clone(),
        String::from_str(&env, "Received"),
        String::from_str(&env, "Distributor A warehouse"),
    )
    .unwrap();

    BatchRegistry::record_event(
        env.clone(),
        dist_b.clone(),
        batch_id.clone(),
        String::from_str(&env, "Received"),
        String::from_str(&env, "Distributor B warehouse"),
    )
    .unwrap();

    let provenance = BatchRegistry::get_provenance(env.clone(), batch_id).unwrap();
    assert_eq!(provenance.events.len(), 3);
    assert_eq!(
        provenance.events.get(0).unwrap().event_type,
        String::from_str(&env, "Registered")
    );
    assert_eq!(
        provenance.events.get(1).unwrap().notes,
        String::from_str(&env, "Distributor A warehouse")
    );
}
