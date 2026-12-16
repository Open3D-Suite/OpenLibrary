# SPDX-License-Identifier: GPL-3.0-or-later
"""Opens OpenLibrary when it has been updated, so that it offers its new bridge.

An installer may not open the program it installs, and the bridge is what is already running. The server's timer calls
check() every few seconds: when the app's exe is newer than the bridge installed here, the app is opened, once for each
version however many 3ds Max there are. The bridge's version is read from its file, not from memory: once the app has
put the new one, this 3ds Max goes on with the old one until it is closed.
"""

import ctypes
import os
import re

from . import toolbar

HERE = os.path.dirname(os.path.abspath(__file__))
OPENED = "opened_for.txt"

# The version seen at the last look: the app is opened at the second one, when its installer is done with it.
_seen = {"version": None}


def numbers(text):
    """ "0.1.10" as (0, 1, 10); None when it is not a version."""
    found = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", text.strip())
    return tuple(int(n) for n in found.groups()) if found else None


def exe_version(exe):
    """The file version of an exe, as (0, 1, 10); None when it has none or it cannot be read."""
    api = ctypes.WinDLL("version")
    size = api.GetFileVersionInfoSizeW(exe, None)
    if not size:
        return None
    data = ctypes.create_string_buffer(size)
    if not api.GetFileVersionInfoW(exe, 0, size, data):
        return None
    value, length = ctypes.c_void_p(), ctypes.c_uint()
    if not api.VerQueryValueW(data, "\\", ctypes.byref(value), ctypes.byref(length)) or length.value < 16:
        return None
    high, low = (ctypes.c_uint32 * 4).from_address(value.value)[2:4]  # VS_FIXEDFILEINFO: dwFileVersionMS and LS
    return high >> 16, high & 0xFFFF, low >> 16


def bridge_version():
    """The version of the bridge installed here, from its file."""
    try:
        with open(os.path.join(HERE, "__init__.py"), encoding="utf-8") as f:
            found = re.search(r'^VERSION = "([^"]+)"', f.read(), re.MULTILINE)
    except OSError:
        return None
    return numbers(found.group(1)) if found else None


def _opened_for(folder):
    try:
        with open(os.path.join(folder, OPENED), encoding="utf-8") as f:
            return numbers(f.read())
    except (OSError, ValueError):
        return None


def due(app, bridge, folder):
    """Whether the app has to be opened now: it is newer than the bridge, it was so at the last look too, and it was
    not opened for this version yet. Saying yes is written down first, so that nothing can open it again and again."""
    settled = app is not None and app == _seen["version"]
    _seen["version"] = app
    if not settled or bridge is None or app <= bridge or folder is None or _opened_for(folder) == app:
        return False
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, OPENED), "w", encoding="utf-8") as f:
        f.write("%d.%d.%d\n" % app)
    return True


def check(exe, launch, environ=None):
    """Calls launch() when the app at `exe` has been updated; never in a 3ds Max without a person."""
    if exe is None:
        return False
    from pymxs import runtime as rt

    if rt.GetQuietMode() or rt.IsNetServer():
        return False  # 3dsmaxbatch, a render node: nothing is written down either, a person's 3ds Max does it
    try:
        if not due(exe_version(exe), bridge_version(), toolbar.data_folder(environ)):
            return False
    except OSError as error:
        print("OpenLibrary: the app's version could not be looked at: %s" % error)
        return False
    launch()
    return True
