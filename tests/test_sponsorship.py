"""
Tests for the Fee Bump sponsorship setup.
"""

import pytest
from stellar_sdk import Keypair


def test_sponsor_keypair_validation():
    """Test that sponsor keypairs are valid."""
    keypair = Keypair.random()
    assert keypair.public_key.startswith("G")
    assert len(keypair.public_key) == 56
    assert keypair.secret.startswith("S")
    assert len(keypair.secret) == 56


def test_sponsored_key_validation():
    """Test that sponsored public keys are valid."""
    keypair = Keypair.random()
    assert keypair.public_key.startswith("G")
    assert len(keypair.public_key) == 56
