"""Run from the repository root with uv run python -m unittest discover -s tests -v."""

import unittest
from pathlib import Path

import fountain_engine


class EngineTest(unittest.TestCase):
    def test_local_extension(self):
        """The imported fountain_engine must come from this repository root."""
        root = Path(__file__).resolve().parents[1]
        self.assertEqual(Path(fountain_engine.__file__).resolve().parent, root)

    def test_bp_stops_at_first_decoded_prefix(self):
        """BP alone stops at the first decodable prefix."""
        # y0 = x0 ^ x1, y1 = x1 ^ x2, y2 = x2. The fourth packet is redundant.
        rows = [[0, 1], [1, 2], [2], [0]]
        plan = fountain_engine.decode_plan(k=3, rows=rows, max_inactive=0)
        self.assertTrue(plan.decoded)
        self.assertEqual(plan.consumed, 3)
        self.assertEqual(plan.num_operations, len(plan.operations))

    def test_inactivation_and_payload_recovery(self):
        """Inactivation decodes a graph that BP cannot start on."""
        # No degree-one row, so BP alone cannot start.
        rows = [[0, 1], [1, 2], [0, 1, 2]]
        bp = fountain_engine.decode_plan(k=3, rows=rows, max_inactive=0)
        self.assertFalse(bp.decoded)

        plan = fountain_engine.decode_plan(k=3, rows=rows, max_inactive=1)
        self.assertTrue(plan.decoded)
        self.assertEqual(plan.consumed, 3)

        # Replay just the three operation types this example needs. The Rust
        # planner only saw the graph, so it has never seen these payload bytes.
        x0, x1, x2 = b"GPU"
        packets = [x0 ^ x1, x1 ^ x2, x0 ^ x1 ^ x2]
        slots = {}
        for step in plan.operations:
            if step["op"] == "InfoCodedVector":
                slots[step["data_id"]] = packets[step["coded_id"] - 3]
            elif step["op"] == "MoveTo":
                slots[step["target_id"]] = slots.pop(step["src_id"])
            elif step["op"] == "AddOneToVector":
                slots[step["target_id"]] ^= slots[step["src_id"]]
            else:
                self.fail(f"Unexpected operation in this example: {step}")
        self.assertEqual(bytes(slots[i] for i in range(3)), b"GPU")

    def test_rank_deficient(self):
        """Linearly dependent equations fail even after all packets are consumed."""
        # The third row is the XOR of the first two.
        plan = fountain_engine.decode_plan(3, [[0, 1], [1, 2], [0, 2]])
        self.assertFalse(plan.decoded)
        self.assertEqual(plan.consumed, 3)

    def test_invalid_inputs(self):
        """Invalid k, rows, or max_inactive raise ValueError."""
        for k, rows in [(0, []), (3, [[]]), (3, [[1, 1]]), (3, [[3]])]:
            with self.subTest(k=k, rows=rows), self.assertRaises(ValueError):
                fountain_engine.decode_plan(k, rows)
        with self.assertRaises(ValueError):
            fountain_engine.decode_plan(3, [[0]], max_inactive=4)


if __name__ == "__main__":
    unittest.main()
