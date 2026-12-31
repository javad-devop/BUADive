# not Bend: upstream GTK integration test for the Linux panel worker.
"""Run under a disposable nested Hyprland with no other bars."""
import json
from pathlib import Path
import subprocess
import sys
import time

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gtk, GtkLayerShell as layer


def query(name):
    return json.loads(subprocess.check_output(["hyprctl", "-j", name]))


def wait_for(read, expected):
    for _ in range(60):
        while Gtk.events_pending():
            Gtk.main_iteration()
        actual = read()
        if actual == expected:
            return
        time.sleep(0.03)
    raise AssertionError(f"expected {expected}, got {actual}")


def position():
    for monitor in query("layers").values():
        for item in monitor["levels"]["3"]:
            if item["namespace"] == "buadive":
                return item["x"], item["y"]


def notch_size():
    for monitor in query("layers").values():
        for item in monitor["levels"]["3"]:
            if item["namespace"] == "buadive":
                return item["w"], item["h"]


def check():
    bar = Gtk.Window()
    layer.init_for_window(bar)
    layer.set_namespace(bar, "test-bar")
    layer.set_layer(bar, layer.Layer.TOP)
    for edge in (layer.Edge.LEFT, layer.Edge.RIGHT, layer.Edge.TOP):
        layer.set_anchor(bar, edge, True)
    bar.set_size_request(1, 50)
    layer.set_exclusive_zone(bar, 50)
    bar.show_all()
    wait_for(lambda: query("monitors")[0]["reserved"][1], 50)
    panel = Path(__file__).resolve().parents[1] / "crates/buadive-cursor/src/panel/panel.py"
    with subprocess.Popen([sys.executable, "-I", str(panel), "Test", "overlay"],
                          stdin=subprocess.PIPE) as worker:
        try:
            for x, y in [(120, 150), (300, 30), (80, 320)]:
                worker.stdin.write(f"{x} {y} 32 32 1\n".encode() + b"\xff" * 4096)
                worker.stdin.flush()
                wait_for(position, (x, y))
                print("PASS", x, y)
        finally:
            worker.terminate()
    # Frames from the previous monitor can arrive after a scale change. Use the
    # scale attached to each frame, including odd pixel sizes during animation.
    with subprocess.Popen([sys.executable, "-I", "-u", str(panel), "Test", "notch"],
                          stdin=subprocess.PIPE, stdout=subprocess.DEVNULL) as worker:
        try:
            for w, h, scale, expected in [(332, 52, 2, (166, 26)), (180, 28, 1, (180, 28)),
                                          (331, 51, 2, (166, 26))]:
                worker.stdin.write(f"0 0 {w} {h} 1 {scale}\n".encode() + b"\xff" * (w * h * 4))
                worker.stdin.flush()
                wait_for(notch_size, expected)
        finally:
            worker.terminate()


if __name__ == "__main__":
    check()
