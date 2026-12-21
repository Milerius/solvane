"""Regression cases for the runtime mesh gate. Run with python3 -B -m unittest discover -s tooling."""

import unittest

from check_coplanar import scan_triangles


def face(depth, x=0.0, size=1.0):
    return ("stone", (x, depth, 0), (x + size, depth, 0), (x, depth, size))


class CoplanarTests(unittest.TestCase):
    def test_springers_sharing_a_capital(self):
        hits = scan_triangles([face(0.27), face(0.27, x=0.8)])
        pairs = hits["stone", "stone"]
        self.assertEqual(len(pairs), 1)
        self.assertAlmostEqual(pairs[0][0], 0.02)

    def test_opposite_winding_across_rounding_boundary(self):
        name, a, b, c = face(0.274)
        hits = scan_triangles([face(0.272), (name, c, b, a)])
        self.assertEqual(len(hits["stone", "stone"]), 1)

    def test_joint_clearance_and_minimum_area(self):
        self.assertFalse(scan_triangles([face(0.27), face(0.2625)]))
        self.assertFalse(scan_triangles([face(0.27), face(0.27, x=1.0)]))
        self.assertFalse(scan_triangles([face(0.27), face(0.27, size=0.01)]))
