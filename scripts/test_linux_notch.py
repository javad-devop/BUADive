# not Bend: exercise the upstream Python GTK worker using its frame protocol.
"""Headless positioning checks; no GTK installation or display required."""
import os
import runpy
import sys
import unittest
from io import BytesIO
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import MagicMock, patch

PANEL = Path(__file__).resolve().parents[1] / "crates/buadive-cursor/src/panel/panel.py"


class NotchPlacement(unittest.TestCase):
    def start(self, position="", *, wayland=False, over_bar=False, mode="notch"):
        env = {}
        if position:
            env["BUADIVE_NOTCH_POSITION"] = position
        if over_bar:
            env["BUADIVE_NOTCH_OVER_BAR"] = "1"
        if wayland:
            env["WAYLAND_DISPLAY"] = "test"
        gi = MagicMock()
        repo = gi.repository
        self.layer = repo.GtkLayerShell
        self.layer.Edge = SimpleNamespace(TOP="top", BOTTOM="bottom", LEFT="left", RIGHT="right")
        self.win = repo.Gtk.Window.return_value
        self.win.get_scale_factor.return_value = 1
        display = self.win.get_display.return_value
        mon = display.get_primary_monitor.return_value
        display.get_monitor_at_point.return_value = mon
        mon.get_scale_factor.return_value = 1
        self.rect = SimpleNamespace(x=-1440, y=20, width=1440, height=900)
        mon.get_geometry.return_value = self.rect
        mon.get_workarea.return_value = SimpleNamespace(y=70, height=820)
        self.stream = BytesIO()
        with (
            patch.dict(os.environ, env, clear=True),
            patch.dict(sys.modules, {"gi": gi, "gi.repository": repo, "cairo": MagicMock()}),
            patch.object(sys, "argv", [str(PANEL), "Test", mode]),
            patch.object(sys, "stdin") as stdin,
        ):
            stdin.buffer.raw = self.stream
            runpy.run_path(str(PANEL))
        self.frame = repo.GLib.io_add_watch.call_args.args[-1]

    def send(self, width=60, x=0, y=0):
        self.stream.seek(0)
        self.stream.write(f"{x} {y} {width} 30 1\n".encode() + bytes(width * 30 * 4))
        self.stream.seek(0)
        self.assertTrue(self.frame())

    def test_default_and_invalid_positions_stay_centered(self):
        for value in ("", "top:8", "left:-1", "right", "right:abc", "left:2.5"):
            with self.subTest(position=value):
                self.start(value)
                self.send(y=10)
                self.win.move.assert_called_once_with(-750, 30)
        self.start(wayland=True)
        self.send()
        self.assertFalse(any(call.args[1:] == ("left", True)
                             for call in self.layer.set_anchor.call_args_list))
        self.layer.set_exclusive_zone.assert_not_called()

    def test_popup_expands_outward_and_bottom_stays_centered(self):
        for side, inner_edge in (("left", -800), ("right", -640)):
            self.start(f"{side}:80", over_bar=True)
            for width in (60, 342, 492):
                self.send(width)
                left, top = self.win.move.call_args.args
                self.assertEqual(left + width if side == "left" else left, inner_edge)
                self.assertEqual(top, 20)
            self.send(x=1, y=10)
            self.win.move.assert_called_with(-750, 850)

    def test_narrow_monitor_and_excessive_clearance(self):
        for side, offset in (("left", 0), ("right", 8)):
            self.start(f"{side}:9999999999")
            self.rect.width = 500
            self.send(492)
            self.win.move.assert_called_with(self.rect.x + offset, 20)
            self.rect.width = 400
            self.send(492)
            self.win.move.assert_called_with(self.rect.x, 20)

    def test_layer_switches_edges_without_leaving_a_margin_or_reservation(self):
        self.start("left:80", wayland=True, over_bar=True)
        for width, margin in ((60, 580), (492, 148)):
            self.send(width, y=10)
            self.layer.set_anchor.assert_any_call(self.win, "left", True)
            self.layer.set_margin.assert_any_call(self.win, "left", margin)
            self.layer.set_margin.assert_any_call(self.win, "top", 10)
            self.layer.set_exclusive_zone.assert_called_with(self.win, -1)
        self.layer.reset_mock()
        self.send(x=1, y=10)
        self.layer.set_anchor.assert_any_call(self.win, "left", False)
        self.layer.set_margin.assert_any_call(self.win, "left", 0)
        self.layer.set_margin.assert_any_call(self.win, "bottom", 10)
        self.layer.set_exclusive_zone.assert_called_with(self.win, 0)
        self.layer.reset_mock()
        self.send()
        self.layer.set_anchor.assert_any_call(self.win, "left", True)
        self.layer.set_exclusive_zone.assert_called_with(self.win, -1)

    def test_layer_respects_bar_by_default(self):
        self.start("right:80", wayland=True)
        self.send()
        self.layer.set_margin.assert_any_call(self.win, "left", 800)
        self.rect.width = 901
        self.send(492)
        self.layer.set_margin.assert_any_call(self.win, "left", 409)
        self.layer.set_exclusive_zone.assert_not_called()

    def test_overlay_keeps_output_coordinates(self):
        self.start("left:80", wayland=True, over_bar=True, mode="overlay")
        self.send(x=-1300, y=40)
        self.layer.set_margin.assert_any_call(self.win, "left", 140)
        self.layer.set_margin.assert_any_call(self.win, "top", 20)
        self.layer.set_exclusive_zone.assert_called_once_with(self.win, -1)
        self.win.input_shape_combine_region.assert_called_once()


if __name__ == "__main__":
    unittest.main()
