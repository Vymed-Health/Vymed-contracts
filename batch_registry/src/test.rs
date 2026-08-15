//! Unit tests for the `batch_registry` Soroban contract.
//!
//! Run with:
//! ```bash
//! cargo test --features testutils
//! ```

#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env, String,
};

/// Helper to create a test environment, contract id, and default
/// manufacturer address. The client is created per-test so it can borrow
/// the env.
fn setup_test() -> (Env, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, BatchRegistry);
    let manufacturer = Address::generate(&env);
    (env, manufacturer, contract_id)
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
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "BATCH001");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    let info = client.get_batch_info(&batch_id);
    assert_eq!(info.drug_name, String::from_str(&env, "Amoxicillin 500mg"));
    assert_eq!(info.total_units, 10_000);
    assert_eq!(info.status, BatchStatus::Active);

    // Check provenance contains initial registration event
    let provenance = client.get_provenance(&batch_id);
    assert_eq!(provenance.events.len(), 1);
    assert_eq!(
        provenance.events.get(0).unwrap().event_type,
        String::from_str(&env, "Registered")
    );
}

#[test]
fn test_register_batch_duplicate() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "DUP001");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    let result = env.as_contract(&contract_id, || {
        BatchRegistry::register_batch(
            env.clone(),
            manufacturer.clone(),
            batch_id.clone(),
            args.clone(),
        )
    });
    assert_eq!(result, Err(ContractError::BatchAlreadyExists));
}

#[test]
fn test_register_batch_invalid_dates() {
    let (env, manufacturer, contract_id) = setup_test();
    let batch_id = String::from_str(&env, "BAD001");

    let args = RegisterBatchArgs {
        drug_name: String::from_str(&env, "Test Drug"),
        manufactured_at: 1_800_000_000,
        expires_at: 1_700_000_000,
        total_units: 100,
        metadata_hash: None,
    };

    let result = env.as_contract(&contract_id, || {
        BatchRegistry::register_batch(env.clone(), manufacturer.clone(), batch_id.clone(), args)
    });
    assert_eq!(result, Err(ContractError::InvalidDates));
}

#[test]
fn test_batch_exists() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "EXISTS01");

    assert!(!client.batch_exists(&batch_id));

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    assert!(client.batch_exists(&batch_id));
}

#[test]
fn test_get_nonexistent_batch_info() {
    let (env, _manufacturer, contract_id) = setup_test();
    let batch_id = String::from_str(&env, "GHOST999");
    let result = env.as_contract(&contract_id, || BatchRegistry::get_batch_info(env.clone(), batch_id));
    assert_eq!(result, Err(ContractError::BatchNotFound));
}

// ---------------------------------------------------------------------------
// Provenance event tests
// ---------------------------------------------------------------------------

#[test]
fn test_record_event_success() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "EVT001");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    let distributor = Address::generate(&env);
    client.record_event(
        &distributor,
        &batch_id,
        &String::from_str(&env, "Shipped"),
        &String::from_str(&env, "To Distributor A"),
    );

    let provenance = client.get_provenance(&batch_id);
    assert_eq!(provenance.events.len(), 2);
    assert_eq!(
        provenance.events.get(1).unwrap().event_type,
        String::from_str(&env, "Shipped")
    );
}

#[test]
fn test_record_event_on_nonexistent_batch() {
    let (env, _manufacturer, contract_id) = setup_test();
    let batch_id = String::from_str(&env, "NONEXIST");

    let actor = Address::generate(&env);
    let result = env.as_contract(&contract_id, || {
        BatchRegistry::record_event(
            env.clone(),
            actor.clone(),
            batch_id.clone(),
            String::from_str(&env, "Test"),
            String::from_str(&env, "Should fail"),
        )
    });
    assert_eq!(result, Err(ContractError::BatchNotFound));
}

// ---------------------------------------------------------------------------
// Recall tests
// ---------------------------------------------------------------------------

#[test]
fn test_recall_batch_success() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "REC001");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    let reason = String::from_str(&env, "Quality control failure");
    client.recall_batch(&manufacturer, &batch_id, &reason);

    let info = client.get_batch_info(&batch_id);
    assert_eq!(info.status, BatchStatus::Recalled);
}

#[test]
fn test_recall_batch_unauthorized() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "REC002");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    let random = Address::generate(&env);
    let result = env.as_contract(&contract_id, || {
        BatchRegistry::recall_batch(
            env.clone(),
            random.clone(),
            batch_id.clone(),
            String::from_str(&env, "Testing"),
        )
    });
    assert_eq!(result, Err(ContractError::Unauthorized));
}

#[test]
fn test_recall_nonexistent_batch() {
    let (env, _manufacturer, contract_id) = setup_test();
    let random = Address::generate(&env);
    let batch_id = String::from_str(&env, "FAKE001");
    let result = env.as_contract(&contract_id, || {
        BatchRegistry::recall_batch(
            env.clone(),
            random.clone(),
            batch_id.clone(),
            String::from_str(&env, "N/A"),
        )
    });
    assert_eq!(result, Err(ContractError::BatchNotFound));
}

// ---------------------------------------------------------------------------
// Complete batch tests
// ---------------------------------------------------------------------------

#[test]
fn test_complete_batch_success() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "COMP001");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    client.complete_batch(&manufacturer, &batch_id);

    let info = client.get_batch_info(&batch_id);
    assert_eq!(info.status, BatchStatus::Completed);
}

#[test]
fn test_complete_recalled_batch_fails() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "COMP002");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);
    client.recall_batch(&manufacturer, &batch_id, &String::from_str(&env, "Reason"));

    let result = env.as_contract(&contract_id, || {
        BatchRegistry::complete_batch(env.clone(), manufacturer.clone(), batch_id.clone())
    });
    assert_eq!(result, Err(ContractError::InvalidStatus));
}

// ---------------------------------------------------------------------------
// Full provenance query tests
// ---------------------------------------------------------------------------

#[test]
fn test_full_provenance_flow() {
    let (env, manufacturer, contract_id) = setup_test();
    let client = BatchRegistryClient::new(&env, &contract_id);
    let batch_id = String::from_str(&env, "FLOW001");

    let args = valid_args(&env);
    client.register_batch(&manufacturer, &batch_id, &args);

    let dist_a = Address::generate(&env);
    let dist_b = Address::generate(&env);

    client.record_event(
        &dist_a,
        &batch_id,
        &String::from_str(&env, "Received"),
        &String::from_str(&env, "Distributor A warehouse"),
    );
    client.record_event(
        &dist_b,
        &batch_id,
        &String::from_str(&env, "Received"),
        &String::from_str(&env, "Distributor B warehouse"),
    );

    let provenance = client.get_provenance(&batch_id);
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
