# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed directional references use the actual normalized native mapper geometry."""
import math
import unittest

import merlin
from merlin import downstream, merlin as legacy, upstream
from merlin.types import ConstellationOrder


class DecisionGridTests(unittest.TestCase):
    """Check plotted reference regions against each direction's canonical constellation."""
    def test_all_imports_preserve_list_shape_and_iq_order(self) -> None:
        """Verify that every public route supplies pairs of two-component list endpoints."""
        order = ConstellationOrder(16)
        for owner in (merlin, legacy, downstream, upstream):
            with self.subTest(namespace=owner.__name__):
                segments = owner.qam_display_segments(order)
                self.assertIsInstance(segments, list)
                assert segments is not None
                self.assertTrue(segments)
                for segment in segments:
                    self.assertIsInstance(segment, list)
                    start, end = segment
                    for point in (start, end):
                        self.assertIsInstance(point, list)
                        in_phase, quadrature = point
                        self.assertIsInstance(in_phase, float)
                        self.assertIsInstance(quadrature, float)
                self.assertEqual(segments, owner.qam_display_segments(16))
                for lookup in (owner.qam_display_segments, owner.qam_decision_boundaries):
                    self.assertIsNone(lookup(ConstellationOrder(3)))

    def test_upstream_eight_qam_preserves_i_before_q(self) -> None:
        """The bottom row's two symbol sites have a vertical decision edge between them."""
        segments = upstream.qam_display_segments(ConstellationOrder(8))
        assert segments is not None
        # PHY I20 Fig. 101 has bottom-row sites (-3, -3) and (1, -3).
        # Probe their bisector halfway from the bottom row to the clipped plot edge.
        unit = 1 / math.sqrt(10)
        bisector_i, probe_q = -unit, -3.5 * unit
        self.assertTrue(any(math.isclose(a[0], bisector_i) and math.isclose(b[0], bisector_i)
                            and min(a[1], b[1]) < probe_q < max(a[1], b[1])
                            for a, b in segments))
        self.assertIsNone(downstream.qam_display_segments(ConstellationOrder(8)))

    def test_directional_references(self) -> None:
        """Compare each direction's constellation boundaries against its reference geometry."""
        for direction in (upstream, downstream):
            finite = direction.qam_display_segments(16)
            self.assertEqual(len(finite), 6)
            extent = max(abs(v) for edge in finite for xy in edge for v in xy)
            self.assertAlmostEqual(extent, 4 / math.sqrt(10))
            edges = direction.qam_decision_boundaries(16)
            self.assertEqual(len(edges), 6)
            positions = sorted(edge["origin"][0] for edge in edges if edge["direction"][0] == 0)
            for threshold, expected in zip(positions, [-2 / math.sqrt(10), 0, 2 / math.sqrt(10)]):
                self.assertAlmostEqual(threshold, expected)
            for edge in edges:
                self.assertIsNone(edge["minimum"])
                self.assertIsNone(edge["maximum"])
        self.assertIsNone(downstream.qam_decision_boundaries(8))
        self.assertTrue(upstream.qam_decision_boundaries(8))
        self.assertIsNone(upstream.qam_decision_boundaries(16384))
        self.assertEqual(len(downstream.qam_decision_boundaries(16384)), 254)
