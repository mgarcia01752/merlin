# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed directional references use the actual normalized native mapper geometry."""
import math
import unittest

from merlin import downstream, upstream


class DecisionGridTests(unittest.TestCase):
    """Check plotted reference regions against each direction's canonical constellation."""
    def test_directional_references(self) -> None:
        """Compare each direction's constellation boundaries against its reference geometry."""
        for direction in (upstream, downstream):
            finite = direction.qam_display_segments(16)
            self.assertEqual(len(finite), 6)
            self.assertAlmostEqual(max(abs(v) for edge in finite for xy in edge for v in xy), 4 / math.sqrt(10))
            edges = direction.qam_decision_boundaries(16)
            self.assertEqual(len(edges), 6)
            positions = sorted(edge["origin"][0] for edge in edges if edge["direction"][0] == 0)
            for threshold, expected in zip(positions, [-2 / math.sqrt(10), 0, 2 / math.sqrt(10)]):
                self.assertAlmostEqual(threshold, expected)
            self.assertTrue(all(edge["minimum"] is None and edge["maximum"] is None for edge in edges))
        self.assertIsNone(downstream.qam_decision_boundaries(8))
        self.assertTrue(upstream.qam_decision_boundaries(8))
        self.assertIsNone(upstream.qam_decision_boundaries(16384))
        self.assertEqual(len(downstream.qam_decision_boundaries(16384)), 254)
