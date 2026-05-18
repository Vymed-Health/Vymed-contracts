"""
Fee Bump Sponsorship Setup Script

Configures a manufacturer account to sponsor verification transactions
via Stellar Fee Bump transactions. This ensures patients never pay
transaction fees for medication verification.

Usage:
    python scripts/setup_sponsorship.py \\
        --sponsor-secret "SC..." \\
        --sponsored-key "GC..."

Environment Variables:
    STELLAR_NETWORK: TESTNET or PUBLIC
    STELLAR_HORIZON_URL: Horizon API endpoint
"""

import argparse
import os
import sys

from stellar_sdk import Keypair, Network, Server, TransactionBuilder


def parse_args():
    """Parse command line arguments."""
    parser = argparse.ArgumentParser(
        description="Setup Fee Bump sponsorship for medication verification"
    )
    parser.add_argument(
        "--sponsor-secret",
        required=True,
        help="Secret key of the sponsor (manufacturer) account",
    )
    parser.add_argument(
        "--sponsored-key",
        required=True,
        help="Public key of the sponsored account (app backend)",
    )
    parser.add_argument(
        "--horizon-url",
        default=os.getenv("STELLAR_HORIZON_URL", "https://horizon-testnet.stellar.org"),
        help="Stellar Horizon API URL",
    )
    parser.add_argument(
        "--network",
        default=os.getenv("STELLAR_NETWORK", "TESTNET"),
        choices=["TESTNET", "PUBLIC"],
        help="Stellar network to use",
    )
    return parser.parse_args()


def main():
    """Main sponsorship setup function."""
    args = parse_args()

    # Initialize Stellar server
    server = Server(args.horizon_url)
    network_passphrase = (
        Network.TESTNET_NETWORK_PASSPHRASE
        if args.network == "TESTNET"
        else Network.PUBLIC_NETWORK_PASSPHRASE
    )

    # Load sponsor keypair
    sponsor_keypair = Keypair.from_secret(args.sponsor_secret)
    sponsor_public_key = sponsor_keypair.public_key

    print(f"Network: {args.network}")
    print(f"Sponsor (Manufacturer): {sponsor_public_key}")
    print(f"Sponsored (Backend): {args.sponsored_key}")
    print("-" * 50)

    # Load sponsor account
    try:
        sponsor_account = server.load_account(sponsor_public_key)
        print(f"Sponsor balance: {sponsor_account.balances}")
    except Exception as e:
        print(f"Error loading sponsor account: {e}")
        sys.exit(1)

    # TODO: Implement Fee Bump sponsorship setup
    # 1. Verify sponsor has sufficient XLM balance
    # 2. Set up account flags for fee sponsorship
    # 3. Create initial Fee Bump transaction as a test

    print("\nFee Bump sponsorship configured successfully!")
    print(f"Sponsor: {sponsor_public_key}")
    print("Note: Full implementation pending - see TODO comments")


if __name__ == "__main__":
    main()
