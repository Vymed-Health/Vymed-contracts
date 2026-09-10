# Vymed-contracts — Minor Issues Backlog (9 Issues)

Sized strictly as **100 pts (Trivial / Good First Issue)** in Drips Wave criteria.

---

## #1: Add docstrings explaining custody transfer verification in batch_registry

- **Labels**: `complexity:trivial, contract, documentation, good first issue`

- **Complexity**: `100 pts` (Trivial)


### Summary
Add Rust docstrings and inline comments detailing two-phase custody transfer logic, hash notarization, and verification in `batch_registry/src/lib.rs`.

### Requirements
- Document preconditions for `transfer_custody` and signature checks.
- Document event emissions on batch status transitions.
- Ensure `cargo doc --no-deps` completes without errors.

---

## #2: Add build status, Soroban SDK version, and Apache-2.0 badges to README.md

- **Labels**: `complexity:trivial, contract, documentation`

- **Complexity**: `100 pts` (Trivial)


### Summary
Update smart contract repository `README.md` with official Shields.io status badges.

### Requirements
- Add Shields.io badges for Rust edition 2021, Soroban SDK v22, and Apache-2.0.
- Link badges to live GitHub Actions test workflow.
- Verify clean markdown rendering.

---

## #3: Add unit test verifying rejection of batch registration with empty medication ID

- **Labels**: `complexity:trivial, contract, testing, good first issue`

- **Complexity**: `100 pts` (Trivial)


### Summary
Ensure that the `batch_registry` contract returns an error if a manufacturer attempts to register a batch with an empty string or zero-length Symbol.

### Requirements
- Write test in `tests/batch_tests.rs` submitting an empty medication identifier.
- Verify contract call fails with `Error::InvalidMedicationId`.
- Confirm full test suite passes with `cargo test`.

---

## #4: Add unit test validating recall status flag prevents subsequent custody transfers

- **Labels**: `complexity:trivial, contract, testing, security`

- **Complexity**: `100 pts` (Trivial)


### Summary
Ensure that once a batch is flagged as recalled, any subsequent `transfer_custody` calls are strictly rejected.

### Requirements
- Write unit test registering a batch, flagging it as recalled, then attempting a transfer.
- Assert contract call fails with `Error::BatchRecalled`.
- Confirm test runs deterministically.

---

## #5: Extract custody state enum and epoch timestamp helpers into types.rs

- **Labels**: `complexity:trivial, contract, code-hygiene`

- **Complexity**: `100 pts` (Trivial)


### Summary
Extract custody state representations into strongly-typed enums with docstrings in `types.rs`.

### Requirements
- Define `pub enum CustodyStatus { Manufactured, InTransit, Received, Dispensed, Recalled }`.
- Replace raw integers or Symbols with strongly-typed `CustodyStatus` enum.
- Ensure 100% test pass rate.

---

## #6: Add error code reference documentation in errors.rs with troubleshooting notes

- **Labels**: `complexity:trivial, contract, documentation, good first issue`

- **Complexity**: `100 pts` (Trivial)


### Summary
Provide informative docstrings on every variant of `ContractError` in `errors.rs` to help supply chain integrators.

### Requirements
- Document `BatchAlreadyExists`, `BatchNotFound`, `UnauthorizedDistributor`, and `InvalidChecksum`.
- Add remediation hints for each error variant.
- Verify documentation renders cleanly in generated docs.

---

## #7: Add cargo clippy and cargo check --workspace verification script

- **Labels**: `complexity:trivial, contract, ci, tooling`

- **Complexity**: `100 pts` (Trivial)


### Summary
Standardize code style checks across all Vymed smart contract crates.

### Requirements
- Add `scripts/check_lint.sh` script running `cargo fmt --check` and `cargo clippy`.
- Add target in root `Makefile`.
- Confirm zero warnings are emitted.

---

## #8: Add gas benchmarks report for batch registration and status verification calls

- **Labels**: `complexity:trivial, contract, documentation`

- **Complexity**: `100 pts` (Trivial)


### Summary
Benchmark and record CPU instructions and memory consumption for batch registration and lookup functions.

### Requirements
- Run budget meter tests for single and batched verification calls.
- Create `BENCHMARKS.md` tabulating CPU instructions and RAM usage.
- Include instructions on how to reproduce benchmark results.

---

## #9: Add supply chain batch lifecycle state transition diagram to README.md

- **Labels**: `complexity:trivial, contract, documentation`

- **Complexity**: `100 pts` (Trivial)


### Summary
Provide an architectural diagram documenting medication batch lifecycle in `README.md`.

### Requirements
- Add Mermaid state diagram: Registered -> Distributor Escrow -> Pharmacy Verification -> Patient Dispense.
- Add summary table of public entrypoints for `batch_registry` and `verifier`.
- Ensure proper rendering on GitHub.

---
