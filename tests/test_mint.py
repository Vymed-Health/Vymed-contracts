"""
Tests for the batch minting script.
"""

import pytest
from stellar_sdk import Asset, Keypair


def test_asset_code_validation():
    """Test that asset codes are properly validated."""
    # Valid asset codes
    valid_codes = ["BATCH001", "MED2026", "TEST", "PHARMA123"]
    for code in valid_codes:
        assert 4 <= len(code) <= 12
        assert code.isalnum()

    # Invalid asset codes
    invalid_codes = ["AB", "TOO_LONG_CODE_123", "has space", "special!"]
    for code in invalid_codes:
        assert not (4 <= len(code) <= 12 and code.isalnum())


def test_asset_creation():
    """Test that a Stellar asset can be created."""
    issuer = Keypair.random()
    asset = Asset("BATCH001", issuer.public_key)
    assert asset.code == "BATCH001"
    assert asset.issuer == issuer.public_key


def test_keypair_generation():
    """Test that Stellar keypairs are generated correctly."""
    keypair = Keypair.random()
    assert keypair.public_key.startswith("G")
    assert keypair.secret.startswith("S")
