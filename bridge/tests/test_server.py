# SPDX-License-Identifier: GPL-3.0-or-later
"""The bridge's server without 3ds Max: pymxs and Qt are stood in for, and only the answers are checked."""

import json
import os
import re
import sys
import tempfile
import types
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))


def _stand_ins():
    """Small stand-ins for pymxs and PySide6, which only exist inside 3ds Max."""
    pymxs = types.ModuleType("pymxs")
    pymxs.runtime = types.SimpleNamespace()
    pymxs.undo = None
    qtcore = types.ModuleType("PySide6.QtCore")
    qtcore.QObject = object
    qtcore.Signal = lambda *_a: None
    qtnetwork = types.ModuleType("PySide6.QtNetwork")
    qtnetwork.QTcpServer = object
    pyside = types.ModuleType("PySide6")
    pyside.QtCore, pyside.QtNetwork = qtcore, qtnetwork
    sys.modules.update({"pymxs": pymxs, "PySide6": pyside, "PySide6.QtCore": qtcore, "PySide6.QtNetwork": qtnetwork})


_stand_ins()

from olib_bridge import config, ops, server  # noqa: E402 - after the stand-ins


def sealed(token):
    """A token as app.json has it, with the stand-in of DPAPI below."""
    return token.encode("ascii")[::-1].hex()


class ServerTests(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.app_json = os.path.join(self.dir, "app.json")
        with open(self.app_json, "w", encoding="utf-8") as fh:
            json.dump({"token_dpapi": sealed("secret-token"), "command": []}, fh)
        self.old_path, self.old_unprotect = config.APP_JSON, config._unprotect
        config._unprotect = lambda data: data[::-1]  # stands in for DPAPI
        config.APP_JSON = self.app_json
        server._token["value"] = ""

    def tearDown(self):
        config.APP_JSON, config._unprotect = self.old_path, self.old_unprotect

    def ask(self, request):
        raw = request if isinstance(request, bytes) else json.dumps(request).encode("utf-8")
        return server.answer(raw)

    def test_ping_with_the_token(self):
        response, go_on = self.ask({"cmd": "ping", "token": "secret-token"})
        self.assertTrue(response["ok"])
        self.assertEqual(response["result"]["protocol"], server.PROTOCOL)
        self.assertTrue(go_on)

    def test_without_the_token_nothing_runs(self):
        for request in ({"cmd": "ping"}, {"cmd": "merge", "token": "other"}, {"cmd": "ping", "token": 7}):
            response, go_on = self.ask(request)
            self.assertFalse(response["ok"])
            self.assertFalse(go_on)  # the connection is closed

    def test_what_a_web_page_sends_closes_the_connection(self):
        for line in (b"POST / HTTP/1.1\r\n", b"\xff\xfe", b"[1, 2]"):
            response, go_on = self.ask(line)
            self.assertFalse(response["ok"])
            self.assertFalse(go_on)

    def test_unknown_commands_and_bad_arguments(self):
        response, go_on = self.ask({"cmd": "execute", "token": "secret-token"})
        self.assertIn("Unknown command", response["error"])
        self.assertTrue(go_on)
        response, _ = self.ask({"cmd": "merge", "token": "secret-token", "args": ["x"]})
        self.assertFalse(response["ok"])

    def test_a_new_token_is_read_again(self):
        self.assertTrue(self.ask({"cmd": "ping", "token": "secret-token"})[0]["ok"])
        with open(self.app_json, "w", encoding="utf-8") as fh:
            json.dump({"token_dpapi": sealed("new-token")}, fh)
        self.assertTrue(self.ask({"cmd": "ping", "token": "new-token"})[0]["ok"])
        self.assertFalse(self.ask({"cmd": "ping", "token": "secret-token"})[0]["ok"])

    def test_no_app_json_refuses_everything(self):
        os.remove(self.app_json)
        self.assertFalse(self.ask({"cmd": "ping", "token": ""})[0]["ok"])
        self.assertFalse(self.ask({"cmd": "ping", "token": "secret-token"})[0]["ok"])


class LineTests(ServerTests):
    """What comes on a connection, in pieces, and what is answered."""

    PING = json.dumps({"cmd": "ping", "token": "secret-token"}).encode("utf-8") + b"\n"

    def test_lines_in_pieces_are_answered_whole(self):
        lines = server.Lines()
        lines.add(self.PING[:10])
        self.assertEqual(server.answers(lines), ([], True))
        lines.add(self.PING[10:] + self.PING)
        out, go_on = server.answers(lines)
        self.assertEqual([r["ok"] for r in out], [True, True])
        self.assertTrue(go_on)

    def test_a_bad_line_closes_and_what_follows_is_not_answered(self):
        lines = server.Lines()
        lines.add(b"GET / HTTP/1.1\r\n" + self.PING)
        out, go_on = server.answers(lines)
        self.assertEqual((len(out), out[0]["ok"], go_on), (1, False, False))

    def test_too_long_closes(self):
        lines = server.Lines()
        lines.add(b"x" * (server.MAX_LINE + 1))
        self.assertEqual(server.answers(lines), ([], False))
        lines = server.Lines()
        lines.add(b"x" * (server.MAX_LINE + 1) + b"\n")
        out, go_on = server.answers(lines)
        self.assertEqual((out[0]["ok"], go_on), (False, False))

    def test_a_command_runs_here_and_says_busy_meanwhile(self):
        seen = []

        def command():
            seen.append(server._state["busy"])
            # a request that comes while it runs (its dialog lets Qt in) is refused, not run
            seen.append(self.ask({"cmd": "merge", "token": "secret-token"})[0].get("busy"))
            return "done"

        old, old_state = server.COMMANDS["merge"], ops.scene_state
        server.COMMANDS["merge"], ops.scene_state = command, dict
        try:
            response, go_on = self.ask({"cmd": "merge", "token": "secret-token"})
        finally:
            server.COMMANDS["merge"], ops.scene_state = old, old_state
        self.assertEqual((response["ok"], response["result"], go_on), (True, "done", True))
        self.assertEqual(seen, [True, True])
        self.assertFalse(server._state["busy"])

    def test_a_failing_command_says_why(self):
        def command():
            raise RuntimeError("no such file")

        old, old_state = server.COMMANDS["merge"], ops.scene_state
        server.COMMANDS["merge"], ops.scene_state = command, dict
        try:
            response, _ = self.ask({"cmd": "merge", "token": "secret-token"})
        finally:
            server.COMMANDS["merge"], ops.scene_state = old, old_state
        self.assertEqual((response["ok"], response["error"]), (False, "no such file"))
        self.assertFalse(server._state["busy"])


class NoThreadTests(unittest.TestCase):
    """Python runs only on 3ds Max's main thread: a thread of the bridge would let Python's garbage collector free
    values of MAXScript on it, and MAXScript's collection would crash on them later."""

    def test_no_module_of_the_bridge_starts_a_thread(self):
        word = re.compile(r"\b(threading|_thread|socketserver|concurrent\.futures|QThread|QThreadPool|asyncio)\b")
        package = os.path.join(os.path.dirname(HERE), "olib_bridge")
        for name in sorted(os.listdir(package)):
            if name.endswith(".py"):
                with open(os.path.join(package, name), encoding="utf-8") as fh:
                    for line in fh:
                        code = line.split("#")[0]
                        self.assertIsNone(word.search(code), "%s: %s" % (name, line.strip()))


class TokenTests(unittest.TestCase):
    def test_a_token_that_cannot_be_decrypted_is_none(self):
        self.assertEqual(config.token({"token_dpapi": "00ff"}), "")
        self.assertEqual(config.token({"token_dpapi": "not hex"}), "")
        self.assertEqual(config.token({}), "")
        self.assertEqual(config.token({"token": "plain"}), "")  # never in clear


class MaterialArgumentTests(unittest.TestCase):
    """What a request may ask 3ds Max to load."""

    def test_only_images_that_are_there_become_maps(self):
        with tempfile.TemporaryDirectory() as folder:
            image = os.path.join(folder, "a.png")
            script = os.path.join(folder, "a.ms")
            for path in (image, script):
                with open(path, "wb"):
                    pass
            self.assertEqual(ops._maps({"color": image, "other": script, "rough": ""}), {"color": image})
            for bad in (script, image + "x.png", 7):
                with self.assertRaises(RuntimeError):
                    ops._maps({"color": bad})
            with self.assertRaises(RuntimeError):
                ops.apply_interior("x", image, script)

    def test_sizes_and_targets(self):
        self.assertEqual(ops._xyz([30, 60]), [30.0, 60.0, 60.0])
        for bad in ([0], [-1, 2], [float("inf")]):
            with self.assertRaises(RuntimeError):
                ops._xyz(bad)
        for bad in ("a b", 'x"', 7, "a" * 50):
            with self.assertRaises(RuntimeError):
                ops._asset_id(bad)
        self.assertEqual(ops._asset_id("a0f3"), "a0f3")
        with self.assertRaises(RuntimeError):
            ops._route("anywhere")
        self.assertEqual(ops._route("slate"), "slate")


class TextIsNeverCodeTests(unittest.TestCase):
    """Every place of the bridge that could run a text or a file as code; a new one has to be added here."""

    KNOWN = {
        # the Corona Converter that comes with Corona, from Program Files
        ("olib_batch.ms", "fileIn script"),
        # the bridge's own files
        ("open3d_openlibrary.ms", 'try ( fileIn (root + "\\olib_bridge\\olib_launch.mcr") ) catch ()'),
        ("ops.py", "rt.fileIn(os.path.join(HERE, name))"),
        # the app, whose path app.json has
        (
            "__init__.py",
            "subprocess.Popen([exe], close_fds=True, cwd=os.path.dirname(exe), "
            "creationflags=subprocess.DETACHED_PROCESS)  # noqa: S603",
        ),
    }

    def test_the_places_are_the_known_ones(self):
        word = re.compile(
            r"\b(execute\s|execute\(|fileIn|eval\(|exec\(|compile\(|subprocess\.\w+\(|os\.system|pickle|DOSCommand|"
            r"ShellLaunch|HiddenDOSCommand|loadDllsFromDir|python\.execute\w*)",
            re.IGNORECASE,
        )
        found = set()
        bridge = os.path.dirname(HERE)
        for folder, dirs, files in os.walk(bridge):
            dirs[:] = [d for d in dirs if d not in ("tests", "__pycache__")]
            for name in (f for f in files if not f.endswith(".png")):  # the icons are images
                with open(os.path.join(folder, name), encoding="utf-8-sig") as fh:  # valid UTF-8, all of them
                    for line in fh:
                        code = line.strip()
                        comment = code.startswith(("--", "#"))
                        if not comment and word.search(code) and not code.startswith("on execute do"):
                            found.add((name, code))
        self.assertEqual(found, self.KNOWN)


if __name__ == "__main__":
    unittest.main()
