#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# deploy.sh — Deploy the batch_registry Soroban smart contract
# ---------------------------------------------------------------------------
#
# Prerequisites:
#   1. Install the Stellar CLI:
#      curl -fsSL https://github.com/stellar/stellar-cli/install.sh | sh
#      or download from: https://github.com/stellar/stellar-cli/releases
#   2. A Stellar account with testnet XLM (using Friendbot)
#      stellar keys generate my-key --network testnet
#   3. Rust + wasm32-unknown-unknown target:
#      rustup target add wasm32-unknown-unknown
#
# Usage:
#   bash contracts/batch_registry/deploy.sh
#
# Environment variables:
#   STELLAR_KEY    — key alias (default: "vymed-testnet")
#   STELLAR_NETWORK — "testnet" (default) or "mainnet"
# ---------------------------------------------------------------------------

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STELLAR_KEY="${STELLAR_KEY:-vymed-testnet}"
NETWORK="${STELLAR_NETWORK:-testnet}"

echo "=========================================="
echo "  batch_registry — Soroban Deploy"
echo "=========================================="
echo "  Network    : $NETWORK"
echo "  Key Alias  : $STELLAR_KEY"
echo "  Source     : $SCRIPT_DIR"
echo "=========================================="

# Step 1: Build the contract
echo ""
echo ">>> Building contract..."
cd "$SCRIPT_DIR"
cargo build --release --target wasm32-unknown-unknown

WASM_PATH="$SCRIPT_DIR/target/wasm32-unknown-unknown/release/batch_registry.wasm"
if [ ! -f "$WASM_PATH" ]; then
    echo "ERROR: compiled WASM not found at $WASM_PATH"
    exit 1
fi
echo "    ✅ Compiled: $WASM_PATH"

# Step 2: Optimize (strips reference-types and reduces size)
echo ""
echo ">>> Optimizing WASM..."
stellar contract optimize --wasm "$WASM_PATH" 2>/dev/null || \
    echo "    ⚠️  Optimize skipped (stellar CLI may need --wasm flag)"
OPT_WASM="${WASM_PATH%.wasm}.optimized.wasm"
if [ -f "$OPT_WASM" ]; then
    echo "    ✅ Optimized: $OPT_WASM"
    DEPLOY_WASM="$OPT_WASM"
else
    DEPLOY_WASM="$WASM_PATH"
fi

# Step 3: Deploy to the network
echo ""
echo ">>> Deploying to $NETWORK..."
echo "    WASM: $DEPLOY_WASM"

stellar contract deploy \
    --wasm "$DEPLOY_WASM" \
    --source "$STELLAR_KEY" \
    --network "$NETWORK"

echo ""
echo "    ✅ Deployed successfully!"
echo ""
echo "Store the returned contract ID — you will need it in the"
echo "backend configuration (CONTRACT_ID env var)."
echo ""
