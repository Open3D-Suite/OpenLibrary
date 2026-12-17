# SPDX-License-Identifier: GPL-3.0-or-later
"""When the bridge opens an app that was updated, without 3ds Max."""

import os
import sys
import tempfile
import types
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from olib_bridge import update  # noqa: E402 - after the path

OLD, NEW, NEWER = (0, 1, 9), (0, 1, 10), (0, 2, 0)


class UpdateTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.environ = {"OPEN3D_DATA_DIR": folder.name}
        self.restart()

    def restart(self):
        """As a 3ds Max that starts."""
        update._seen["version"] = None

    def looks(self, app, bridge=OLD, times=3, quiet=False):
        """How many times the app is opened in so many looks of the timer."""
        runtime = types.SimpleNamespace(GetQuietMode=lambda: quiet, IsNetServer=lambda: False)
        launch = mock.Mock()
        with (
            mock.patch.dict(sys.modules, {"pymxs": types.SimpleNamespace(runtime=runtime)}),
            mock.patch.object(update, "exe_version", lambda _exe: app),
            mock.patch.object(update, "bridge_version", lambda: bridge),
        ):
            for _ in range(times):
                update.check("OpenLibrary.exe", launch, self.environ)
        return launch.call_count

    def test_an_updated_app_is_opened_once_for_each_version(self):
        self.assertEqual(self.looks(NEW, times=1), 0)  # its installer may still be at it
        self.assertEqual(self.looks(NEW), 1)
        self.restart()  # and the person left the bridge as it was
        self.assertEqual(self.looks(NEW), 0)
        self.assertEqual(self.looks(NEWER), 1)

    def test_nothing_is_opened_without_an_update(self):
        for app, bridge in ((OLD, OLD), (OLD, NEW), (None, OLD), (NEW, None)):
            self.assertEqual(self.looks(app, bridge), 0, (app, bridge))

    def test_a_3ds_max_without_a_person_opens_nothing_and_leaves_it_to_the_others(self):
        self.assertEqual(self.looks(NEW, quiet=True), 0)
        self.assertEqual(self.looks(NEW), 1)

    def test_versions_are_compared_as_numbers(self):
        self.assertEqual(update.numbers("0.1.10\n"), NEW)
        self.assertGreater(update.numbers("0.1.10"), update.numbers("0.1.9"))
        for bad in ("", "0.1", "0.1.x", "0.1.9-beta"):
            self.assertIsNone(update.numbers(bad))

    def test_the_versions_are_read_from_the_files(self):
        self.assertIsNotNone(update.bridge_version())
        self.assertEqual(update.exe_version(sys.executable)[:2], sys.version_info[:2])
        self.assertIsNone(update.exe_version(os.path.abspath(__file__)))
        self.assertIsNone(update.exe_version("no such file.exe"))


if __name__ == "__main__":
    unittest.main()
