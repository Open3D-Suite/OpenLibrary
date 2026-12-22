# SPDX-License-Identifier: GPL-3.0-or-later
"""The bridge's local server: the OpenLibrary app talks to this 3ds Max through it.

- It listens only on 127.0.0.1, on the first free port of 47820-47829 (one for each 3ds Max that is open).
- One JSON line per request, {"cmd": ..., "args": {...}, "token": ...}, and one JSON line per answer,
  {"ok": true, "result": ...} or {"ok": false, "error": ...}.
- Every request carries the token that the app wrote into app.json when it installed the bridge; a request
  without it, or with another, is refused and the connection closed. So is a line that is not a JSON object,
  which is what a web page calling the port would send.
- Only the commands of COMMANDS run: there is no way to run code of one's own.
- Everything runs on 3ds Max's main thread, the server too (Qt's QTcpServer): no Python runs on a thread of its
  own here. Python's garbage collector runs on whichever thread allocates; run on another thread, it would free
  values of MAXScript there, and MAXScript's own collection would then find them broken ("unknown error ...
  garbage collection", and every macro failing after it). Other plug-ins do run Python on threads of their own,
  so the automatic collector is moved to this thread too (gcguard.py). While 3ds Max is busy it does not answer:
  the app keeps it in its list while its process is alive.
- The same error came, in long sessions, from merges inside pymxs.undo (see ops._undo): never put one there.
"""

import gc
import hmac
import json
import os

from PySide6 import QtCore, QtNetwork

from . import config, gcguard, ops

PROTOCOL = 6  # 4: set_environment; 5: several mappings at once, randomize and multimap; 6: uvw_map
PORTS = range(47820, 47830)
MAX_LINE = 1 << 20  # a request longer than 1 MB is not one of the app's
IDLE_MS = 60000  # a connection that says nothing does not stay

_server = None
_state = {"engine": "other", "file": "", "folder": "", "selection": 0, "busy": False}
_token = {"value": ""}
_max_version = {"year": 0}


def _run(fn, args):
    """Runs a command: its result, and its error as text."""
    _state["busy"] = True
    result = error = None
    try:
        result = fn(**args)
    except Exception as failure:  # noqa: BLE001 - every failure of a command goes back to the app
        error = str(failure)
        failure.__traceback__ = None
        del failure
    finally:
        fn = args = None
        _state["busy"] = False
        refresh_state()
        gc.collect()  # what is left of the command and touches MAXScript values is let go now
    return result, error


def refresh_state():
    try:
        state = ops.scene_state()
    except Exception as error:  # noqa: BLE001 - a callback of 3ds Max: it must never stop
        print("OpenLibrary: the scene's state could not be read: %s" % error)
        return
    _state.update(state)


def _check_update():
    from . import check_update

    try:
        check_update()
    except Exception as error:  # noqa: BLE001 - a timer of 3ds Max: it must never stop
        print("OpenLibrary: the app could not be opened after its update: %s" % error)


def _info():
    state = dict(_state)
    state.update(
        {
            "pid": os.getpid(),
            "protocol": PROTOCOL,
            "max_version": _max_version["year"],
            "port": int(_server.serverPort()) if _server else 0,
        }
    )
    return state


COMMANDS = {
    "merge": ops.merge,
    "merge_proxy": ops.merge_as_proxy,
    "check_asset": ops.check_asset,
    "instance_asset": ops.instance_asset,
    "make_preview": ops.make_preview,
    "relink_scene": ops.relink_scene,
    "relink_file": ops.relink_max_file,
    "check_drop": ops.check_drop,
    "apply_material": ops.apply_material,
    "apply_materials": ops.apply_materials,
    "apply_library": ops.apply_library,
    "add_textures": ops.add_textures,
    "apply_interior": ops.apply_interior,
    "set_environment": ops.set_environment,
    "open_file": ops.open_max_file,
    "focus": ops.focus_max,
}


def token_ok(given):
    """Whether a request's token is the app's. The file is read again once when it does not match: the app may
    have written a new one since 3ds Max started."""
    if not isinstance(given, str) or not given:
        return False
    if _token["value"] and hmac.compare_digest(given, _token["value"]):
        return True
    _token["value"] = config.token()
    return bool(_token["value"]) and hmac.compare_digest(given, _token["value"])


NOT_A_REQUEST = {"ok": False, "error": "Not a request of OpenLibrary."}


def answer(raw):
    """The answer to one request line, and whether the connection may go on."""
    try:
        request = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        return dict(NOT_A_REQUEST), False
    if not isinstance(request, dict):
        return dict(NOT_A_REQUEST), False
    if not token_ok(request.get("token")):
        print("OpenLibrary: a request without the app's token was refused.")
        return {"ok": False, "error": "Refused: the request does not carry OpenLibrary's token."}, False
    cmd = request.get("cmd")
    args = request.get("args") or {}
    if cmd == "ping":
        return {"ok": True, "result": _info()}, True
    if cmd not in COMMANDS:
        return {"ok": False, "error": "Unknown command: %s" % cmd}, True
    if not isinstance(args, dict):
        return {"ok": False, "error": "The arguments of %s are not valid." % cmd}, True
    if _state.get("busy"):
        # still placing the model before (its dialog lets Qt answer meanwhile): it is not interrupted
        return {"ok": False, "error": "3ds Max is busy with the command before.", "busy": True}, True
    result, error = _run(COMMANDS[cmd], args)
    return {"ok": error is None, "result": result, "error": error}, True


class Lines:
    """What one connection sends, cut into lines. Without Qt, so that it is tested."""

    def __init__(self):
        self.buffer = bytearray()

    def add(self, data):
        self.buffer += data

    def take(self):
        """The next whole line, or None."""
        at = self.buffer.find(b"\n")
        if at < 0:
            return None
        line = bytes(self.buffer[: at + 1])
        del self.buffer[: at + 1]
        return line

    def overflowing(self):
        """Whether what has come without an end of line is already longer than a request may be."""
        return len(self.buffer) > MAX_LINE


def answers(lines):
    """The answers to the whole lines that have come, until one closes the connection; and whether it may go on."""
    out = []
    while True:
        line = lines.take()
        if line is None:
            return out, not lines.overflowing()
        response, go_on = (dict(NOT_A_REQUEST), False) if len(line) > MAX_LINE else answer(line)
        out.append(response)
        if not go_on:
            return out, False


class _Connection(QtCore.QObject):
    def __init__(self, socket, owner):
        super().__init__(owner)
        self.socket = socket
        self.owner = owner
        self.lines = Lines()
        self.working = False
        self.closed = False
        self.idle = QtCore.QTimer(self)
        self.idle.setSingleShot(True)
        self.idle.setInterval(IDLE_MS)
        self.idle.timeout.connect(self.close)
        socket.readyRead.connect(self._read)
        socket.disconnected.connect(self._gone)
        self.idle.start()

    def _read(self):
        if self.closed:
            return
        self.idle.start()
        self.lines.add(bytes(self.socket.readAll()))
        if self.working:
            return  # a command of this connection is running (its dialog lets Qt in): the rest comes after it
        self.working = True
        try:
            # what comes while a command runs is added to the same lines, and answered in this same call
            out, go_on = answers(self.lines)
            if self.closed:
                return
            for response in out:
                self.socket.write((json.dumps(response) + "\n").encode("utf-8"))
            self.socket.flush()
            if not go_on:
                self.close()
                return
        finally:
            self.working = False
        if not self.closed:
            self.idle.start()

    def close(self):
        if self.closed:
            return
        self.closed = True
        self.idle.stop()
        self.socket.disconnectFromHost()  # after what is written; then "disconnected"
        if self.socket.state() == QtNetwork.QAbstractSocket.SocketState.UnconnectedState:
            self._gone()

    def _gone(self):
        self.closed = True
        self.idle.stop()
        if self in self.owner.connections:
            self.owner.connections.discard(self)
            self.socket.deleteLater()
            self.deleteLater()


class _Server(QtNetwork.QTcpServer):
    """Lives on 3ds Max's main thread, like everything of the bridge."""

    def __init__(self):
        super().__init__()
        self.connections = set()
        self.newConnection.connect(self._accept)
        # Callbacks of 3ds Max (olib_watchState) keep the state up to date; this is only a rare check.
        self.timer = QtCore.QTimer(self)
        self.timer.timeout.connect(refresh_state)
        self.timer.timeout.connect(_check_update)

    def _accept(self):
        while self.hasPendingConnections():
            socket = self.nextPendingConnection()
            if socket is not None:
                self.connections.add(_Connection(socket, self))


def start():
    """Starts the bridge, once. Call it on 3ds Max's main thread."""
    global _server
    if _server is not None:
        return int(_server.serverPort())
    ops.load_core()
    _max_version["year"] = ops.max_version()
    _token["value"] = config.token()
    ops.watch_state(True)
    gcguard.start()  # Python's collection only here: other plug-ins run Python on threads of their own
    refresh_state()
    local = QtNetwork.QHostAddress(QtNetwork.QHostAddress.SpecialAddress.LocalHost)
    for port in PORTS:
        server = _Server()
        if server.listen(local, port):
            _server = server
            break
        server.deleteLater()
    if _server is None:
        print("OpenLibrary: no free port (47820-47829)")
        return 0
    _server.timer.start(10000)
    print("OpenLibrary: bridge listening on port %d" % _server.serverPort())
    return int(_server.serverPort())


def stop():
    global _server
    try:
        ops.watch_state(False)
    except Exception as error:  # noqa: BLE001 - stopping goes on whatever 3ds Max says
        print("OpenLibrary: %s" % error)
    gcguard.stop()
    if _server is not None:
        for connection in list(_server.connections):
            connection.close()
        _server.timer.stop()
        _server.close()
        _server.deleteLater()
    _server = None
