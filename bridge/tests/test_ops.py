# SPDX-License-Identifier: GPL-3.0-or-later
"""What the bridge's commands ask of 3ds Max, with pymxs stood in for."""

import os
import sys
import tempfile
import types
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

if "pymxs" not in sys.modules:  # stand-in: pymxs only exists inside 3ds Max
    pymxs = types.ModuleType("pymxs")
    pymxs.runtime = types.SimpleNamespace()
    pymxs.undo = None
    sys.modules["pymxs"] = pymxs

from olib_bridge import ops  # noqa: E402 - after the stand-in


class MergeTests(unittest.TestCase):
    """A merge inside pymxs.undo leaves a broken record in 3ds Max's undo list: Ctrl+Z on it crashes 3ds Max, and
    when the list drops it MAXScript's memory breaks ("unknown error ... garbage collection")."""

    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.max_file = os.path.join(self.dir, "chair.max")
        with open(self.max_file, "wb") as fh:
            fh.write(b"x")
        self.calls = []
        self.holding = False
        self.old_undo, self.old_focus = ops.pymxs.undo, ops.focus_max
        ops.pymxs.undo = self.undo
        ops.focus_max = lambda: None
        nodes = ["box", "group"]
        for name, result in (
            ("olib_merge", nodes),
            ("olib_mergeProxy", nodes),
            ("olib_tag", None),
            ("olib_place", nodes),
            ("olib_findAsset", nodes),
            ("olib_instanceOf", nodes),
            ("redrawViews", None),
        ):
            setattr(ops.rt, name, self.call(name, result))

    def tearDown(self):
        ops.pymxs.undo, ops.focus_max = self.old_undo, self.old_focus

    def undo(self, on, label=""):
        test = self

        class Block:
            def __enter__(self):
                test.holding = True

            def __exit__(self, *_exc):
                test.holding = False
                return True  # as pymxs.undo: the error inside is swallowed

        return Block()

    def call(self, name, result):
        def fn(*_args):
            self.calls.append((name, self.holding))
            return result

        return fn

    def held(self, name):
        return [holding for called, holding in self.calls if called == name]

    def test_merge_is_not_in_an_undo_block(self):
        self.assertEqual(ops.merge(self.max_file, "chair", {}, place=True, asset_id="a1"), 2)
        self.assertEqual(self.held("olib_merge"), [False])
        self.assertEqual(self.held("olib_tag"), [False])
        self.assertEqual(self.held("olib_place"), [False])

    def test_merge_as_proxy_is_not_in_an_undo_block(self):
        placed = ops.merge_as_proxy(self.max_file, "chair", "corona", {}, self.dir, place=True, asset_id="a1")
        self.assertEqual(placed, 2)
        self.assertEqual(self.held("olib_mergeProxy"), [False])
        self.assertEqual(self.held("olib_place"), [False])

    def test_an_instance_can_be_undone_and_is_placed_after(self):
        self.assertEqual(ops.instance_asset("a1", "chair", "model", {}), 2)
        self.assertEqual(self.held("olib_instanceOf"), [True])
        self.assertEqual(self.held("olib_place"), [False])

    def test_an_error_in_an_undo_block_reaches_the_app(self):
        def broken(*_args):
            raise RuntimeError("no material")

        ops.rt.olib_instanceOf = broken
        with self.assertRaises(RuntimeError):
            ops.instance_asset("a1", "chair", "model", {})


if __name__ == "__main__":
    unittest.main()
