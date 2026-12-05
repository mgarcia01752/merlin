# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exact integer policy conversions in the native shared namespace."""
import unittest

from merlin.common import payload_policy, validate_execution_policy


class ExecutionPolicyTests(unittest.TestCase):
    """Check the shared execution policy's exact integer and unit contract."""
    def test_units_and_exact_width(self) -> None:
        """Convert each supported unit to its exact unsigned payload bit count."""
        for value, unit, bits in (
            (1, "bits", 1), (1500, "bytes", 12000), (1, "KiB", 8192),
            (1, "MiB", 8388608), (2**64 - 1, "bits", 2**64 - 1),
        ):
            with self.subTest(unit=unit, value=value):
                expected = {"mode": "payload", "requested_bits": bits}
                self.assertEqual(payload_policy(value, unit), expected)
                self.assertEqual(validate_execution_policy(expected), expected)
        self.assertEqual(validate_execution_policy({"mode": "allocation"}), {"mode": "allocation"})

    def test_invalid_counts_and_policy_shape(self) -> None:
        """Reject malformed policies, nonintegral counts and conversion overflow."""
        for value in (True, False, 0, -1, "7", 1.0, 2**64):
            with self.subTest(value=value), self.assertRaises((ValueError, OverflowError)):
                validate_execution_policy({"mode": "payload", "requested_bits": value})
        for value in ({}, {"mode": "allocation", "requested_bits": 1}, {"mode": "continuous"}):
            with self.assertRaises(ValueError):
                validate_execution_policy(value)
        with self.assertRaises(ValueError):
            payload_policy(2**63, "bytes")
