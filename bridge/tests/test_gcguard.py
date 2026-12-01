# SPDX-License-Identifier: GPL-3.0-or-later
"""Python's collection only on 3ds Max's main thread: what the timer collects, without 3ds Max or Qt."""

import gc
import os
import sys
import types
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

if "PySide6" not in sys.modules:  # stand-ins: Qt only exists inside 3ds Max
    qtcore = types.ModuleType("PySide6.QtCore")
    pyside = types.ModuleType("PySide6")
    pyside.QtCore = qtcore
    sys.modules.update({"PySide6": pyside, "PySide6.QtCore": qtcore})

from olib_bridge import gcguard  # noqa: E402 - after the stand-ins


class DueTests(unittest.TestCase):
    def test_the_generation_python_would_collect(self):
        threshold = (700, 10, 10)
        self.assertIsNone(gcguard.due((700, 10, 10), threshold))
        self.assertEqual(gcguard.due((701, 0, 0), threshold), 0)
        self.assertEqual(gcguard.due((5, 11, 0), threshold), 1)
        self.assertEqual(gcguard.due((900, 11, 11), threshold), 2)  # the oldest first: it takes the younger too
        self.assertIsNone(gcguard.due((10**6, 0, 0), (0, 10, 10)))  # a threshold of 0 is "never"


class TickTests(unittest.TestCase):
    def setUp(self):
        self.was = gc.isenabled()

    def tearDown(self):
        if self.was:
            gc.enable()

    def test_a_tick_turns_the_collector_off_and_collects_what_is_due(self):
        gc.enable()
        gc.collect()

        class Node:
            pass

        for _ in range(gc.get_threshold()[0] + 50):  # cycles, as a script leaves them
            a, b = Node(), Node()
            a.other, b.other = b, a
        del a, b
        gcguard.tick()
        self.assertFalse(gc.isenabled())  # something had turned it on: off again
        self.assertLessEqual(gc.get_count()[0], gc.get_threshold()[0])


if __name__ == "__main__":
    unittest.main()
