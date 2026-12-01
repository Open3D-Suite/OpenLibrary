# SPDX-License-Identifier: GPL-3.0-or-later
"""Python's garbage collection only on 3ds Max's main thread, for every plug-in of this 3ds Max.

Python collects cycles on whichever thread happens to allocate. Other plug-ins run Python on threads of their own
(a listener that waits for messages, download pools), so a collection there can free values of MAXScript that some
script of the main thread left in a cycle. MAXScript's own collection then finds them broken: "An unknown error
occurred while MAXScript was performing garbage collection", and every macro failing after it until 3ds Max
restarts.

So the automatic collector is turned off, and a timer of the main thread collects at the same pace Python would
(its thresholds). When something turns the automatic collector on again, it is turned off at the next tick.
Nothing here starts a thread.
"""

import gc

from PySide6 import QtCore

TICK_MS = 250

_timer = None


def due(count, threshold):
    """The generation Python would collect now, from gc.get_count() and gc.get_threshold(); None for none."""
    for generation in (2, 1, 0):
        if threshold[generation] and count[generation] > threshold[generation]:
            return generation
    return None


def tick():
    if gc.isenabled():
        gc.disable()
    generation = due(gc.get_count(), gc.get_threshold())
    if generation is not None:
        gc.collect(generation)


def start():
    """Call it on 3ds Max's main thread."""
    global _timer
    if _timer is not None:
        return
    gc.disable()
    _timer = QtCore.QTimer()
    _timer.timeout.connect(tick)
    _timer.start(TICK_MS)


def stop():
    global _timer
    if _timer is not None:
        _timer.stop()
        _timer = None
    gc.enable()
