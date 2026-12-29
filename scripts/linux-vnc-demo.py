#!/usr/bin/env python3
"""Interactive Linux desktop test harness for yangi-klaviyatura-linux inside noVNC.

Runs the real `crates/daemon-linux/src/panel.py` paired with the real Linux
`yangi-klaviyatura-linux --desktop-frames` binary over a UnixDatagram socketpair,
plus a GTK3 test-control window with a live-autocomplete text box and one-click
triggers for Settings, Welcome, Mode OSD, and Suggestion Popup.
"""

from __future__ import annotations

import json
import os
import re
import signal
import socket
import subprocess
import sys
import threading
import time

import gi

gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GLib, Gtk  # noqa: E402


REPO_ROOT = os.environ.get("YK_REPO", "/workspace")
BIN_PATH = os.environ.get(
    "YK_BIN", os.path.join(REPO_ROOT, "target/linux-docker/debug/yangi-klaviyatura-linux")
)
PANEL_PY = os.path.join(REPO_ROOT, "crates/daemon-linux/src/panel.py")

# Demo Uzbek dictionary (new script) so typing in the Test Bench box shows
# live autocomplete even without an evdev kernel hook inside Docker.
DEMO_WORDS = [
    "özbek", "özbekiston", "özbekça", "özbeklar", "özbekona", "özgarish", "özga", "öqiuvçi", "öqiş", "öqituvçi",
    "öylamoq", "öy", "öyin", "örtasida", "örganiş", "örnatiş", "öçiriş", "öçirilgan",
    "şahar", "şaharlar", "şart", "şartnoma", "şaxsiy", "şirin", "şunday", "şuning", "şöba",
    "çiroyli", "çiqiş", "çiqariş", "çunmoq", "çunki", "çöy", "çöl",
    "ğoyat", "ğoya", "ğişt", "ğalaba", "ğam", "ğarb", "ğarbiy",
    "salom", "salomat", "salomatlik", "samarqand", "sana", "saqlaş", "savol", "söz", "sözlar", "sözlaşiş",
    "kitob", "kitoblar", "kitobxona", "klaviatura", "kompyuter", "kördık", "köriş", "körsatiş", "kun", "kuz",
    "toşkent", "töğri", "töğrilaş", "taniştiruv", "taklif", "takliflar", "tanlaş", "tizim", "til", "tillar",
    "yangi", "yangilaş", "yaxşi", "yozuv", "yoziş", "yozmoq", "yoqiş", "yordam", "yurak", "yurt",
    "ilova", "ilovalar", "indikator", "iş", "işlaş", "işga", "istisno", "inson", "ilm", "imzo",
    "buxoro", "xiva", "farg'ona", "andijon", "namangan", "qarşi", "termiz", "nukus", "jizzax", "navoiy",
    "assalomu", "alaykum", "rahmat", "marhamat", "xayr", "xayrli", "ertaga", "bugun", "keça", "hozir",
    "maxfiylik", "model", "ma'lumot", "matn", "maydon", "menyu", "muammo", "muvaffaqiyatli",
    "dastur", "dasturçi", "doim", "döst", "döstlar", "dunyo",
    "qanday", "qayerda", "qaysi", "qabul", "qayta", "qiliş", "qisqa", "qiziq",
    "vatan", "vaqt", "vazifa", "versiya",
    "bilan", "barça", "birinçi", "boshqa", "böladi", "bölim", "bölmoq",
]

DIGRAPH_MAP = [
    ("o'", "ö"), ("O'", "Ö"), ("o`", "ö"), ("O`", "Ö"),
    ("g'", "ğ"), ("G'", "Ğ"), ("g`", "ğ"), ("G`", "Ğ"),
    ("sh", "ş"), ("Sh", "Ş"), ("SH", "Ş"),
    ("ch", "ç"), ("Ch", "Ç"), ("CH", "Ç"),
]


def convert_new_script(text: str) -> str:
    out = text
    for src, dst in DIGRAPH_MAP:
        out = out.replace(src, dst)
    return out


def match_demo_words(prefix: str) -> list[str]:
    p = convert_new_script(prefix).lower()
    if not p:
        return []
    # Also allow typing plain o/g/s/c to match ö/ğ/ş/ç for quick testing
    norm = p.replace("o", "[oö]").replace("g", "[gğ]").replace("s", "[sş]").replace("c", "[cç]")
    try:
        rx = re.compile("^" + norm)
    except re.error:
        return []
    exact = [w for w in DEMO_WORDS if w.startswith(p)]
    fuzzy = [w for w in DEMO_WORDS if w not in exact and rx.match(w)]
    return (exact + fuzzy)[:8]


class MockDaemon:
    def __init__(self, on_log, on_accept):
        self.on_log = on_log
        self.on_accept = on_accept
        self.sock, child_sock = socket.socketpair(socket.AF_UNIX, socket.SOCK_DGRAM)
        self.sock.settimeout(0.2)
        self.running = True
        self.rev = 1
        self.state = {
            "t": "state",
            "active": True,
            "old": False,
            "suggest": True,
            "model": True,
            "indicator": True,
            "sound": True,
            "still": False,
            "autostart": False,
            "auto_capitalize": True,
            "excluded": False,
            "has_model": True,
            "has_dict": True,
            "error": False,
            "version": "0.6.0",
            "fallback": "Shift+O→ö · Shift+G→ğ · Shift+S→ş · Shift+C→ç",
            "exceptions": ["xterm"],
        }
        env = os.environ.copy()
        env["YANGI_KLAVIYATURA_ASSETS"] = os.path.join(
            REPO_ROOT, "crates/daemon-linux/assets"
        )
        layout = subprocess.check_output([BIN_PATH, "--settings-layout"], text=True).strip()
        self.proc = subprocess.Popen(
            [sys.executable, PANEL_PY, BIN_PATH, layout],
            stdin=child_sock,
            env=env,
        )
        child_sock.close()
        self.thread = threading.Thread(target=self._recv_loop, daemon=True)
        self.thread.start()

    def wait_ready(self) -> bool:
        time.sleep(0.4)
        self.send_state()
        return True

    def send(self, payload: dict) -> None:
        try:
            raw = json.dumps(payload, ensure_ascii=False).encode("utf-8")
            self.sock.send(raw)
            self.on_log(f"→ panel: {payload.get('t')}")
        except OSError as exc:
            self.on_log(f"send err: {exc}")

    def send_state(self) -> None:
        self.send(self.state)

    def _recv_loop(self) -> None:
        while self.running:
            try:
                data, _ = self.sock.recvfrom(4096)
            except socket.timeout:
                continue
            except OSError:
                break
            msg = data.decode("utf-8", errors="replace").strip()
            if not msg:
                continue
            self.on_log(f"← panel: {msg}")
            parts = msg.split(" ", 2)
            cmd = parts[0]
            if cmd == "toggle" and len(parts) >= 2:
                key = parts[1]
                mapping = {
                    "power": "active",
                    "alphabet": "old",
                    "suggest": "suggest",
                    "model": "model",
                    "indicator": "indicator",
                    "sound": "sound",
                    "still": "still",
                    "autostart": "autostart",
                    "auto_capitalize": "auto_capitalize",
                }
                field = mapping.get(key)
                if field:
                    self.state[field] = not self.state[field]
                    self.send_state()
                    if key == "power":
                        kind = (
                            ("active_old" if self.state["old"] else "active_new")
                            if self.state["active"]
                            else "off"
                        )
                        self.send({"t": "osd", "kind": kind})
                    elif key == "alphabet" and self.state["active"]:
                        kind = "active_old" if self.state["old"] else "active_new"
                        self.send({"t": "osd", "kind": kind})
            elif cmd == "exception" and len(parts) >= 2:
                app_id = parts[1]
                ex = list(self.state["exceptions"])
                if app_id in ex:
                    ex.remove(app_id)
                else:
                    ex.append(app_id)
                self.state["exceptions"] = ex
                self.send_state()
            elif cmd == "accept" and len(parts) == 3:
                try:
                    rev, idx = int(parts[1]), int(parts[2])
                except ValueError:
                    continue
                GLib.idle_add(self.on_accept, rev, idx)
            elif cmd == "quit":
                self.on_log("Quit requested from tray popover (kept alive for demo).")

    def stop(self) -> None:
        self.running = False
        try:
            self.send({"t": "quit"})
        except Exception:
            pass
        try:
            self.proc.terminate()
            self.proc.wait(timeout=2)
        except Exception:
            self.proc.kill()
        try:
            self.sock.close()
        except Exception:
            pass


class ControlWindow(Gtk.Window):
    def __init__(self):
        super().__init__(title="Yangi Klaviyatura — Linux UI Test Bench")
        self.set_default_size(460, 480)
        self.move(40, 60)

        self.candidates: list[str] = []
        self.selected: int = 0
        self.navigated: bool = False
        self._updating_entry: bool = False

        vbox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        vbox.set_border_width(12)
        self.add(vbox)

        intro = Gtk.Label()
        intro.set_markup(
            "<b>Linux UI · Demo dictionary</b>\n"
            "<small>Type below (e.g. <i>ozb</i>, <i>shahar</i>, <i>salom</i>, <i>toshk</i>) for live autocomplete\n"
            "with ↑/↓/Tab/Enter/Esc + click-to-select, or use the buttons below.</small>"
        )
        intro.set_xalign(0.0)
        vbox.pack_start(intro, False, False, 0)

        self.entry = Gtk.Entry()
        self.entry.set_placeholder_text("Type here: ozb, shahar, salom, kitob, toshk...")
        self.entry.connect("changed", self._on_entry_changed)
        self.entry.connect("key-press-event", self._on_entry_key)
        vbox.pack_start(self.entry, False, False, 4)

        data_dir = os.path.join(REPO_ROOT, "target/linux-docker/data")
        if any(os.path.isfile(os.path.join(data_dir, name)) for name in ("model.bin", "model.ykmm")):
            controls = Gtk.Box(spacing=6)
            keys = Gtk.Entry()
            keys.set_text("s a l Down Enter")
            run = Gtk.Button(label="Run real engine")
            result = Gtk.Label(xalign=0)
            result.set_line_wrap(True)
            result.set_max_width_chars(58)
            controls.pack_start(keys, True, True, 0)
            controls.pack_start(run, False, False, 0)
            vbox.pack_start(controls, False, False, 0)
            vbox.pack_start(result, False, False, 0)

            def simulate(_widget):
                sequence = keys.get_text().split()
                if not run.get_sensitive() or not sequence or any(k.startswith("--") for k in sequence):
                    return
                run.set_sensitive(False)
                result.set_text("Running…")

                def worker():
                    try:
                        output = subprocess.check_output(
                            [BIN_PATH, "--data", data_dir, "--simulate", *sequence],
                            text=True, timeout=30,
                        )
                        lines = output.splitlines()
                        message = "\n".join(lines[:1] + lines[2:3])
                    except (OSError, subprocess.SubprocessError) as exc:
                        message = str(exc)
                    GLib.idle_add(result.set_text, message)
                    GLib.idle_add(run.set_sensitive, True)

                threading.Thread(target=worker, daemon=True).start()

            run.connect("clicked", simulate)
            keys.connect("activate", simulate)
            result.set_text("Try  s a l  ·  s a l Tab  ·  s a l Down Enter")

        self.log_buf = Gtk.TextBuffer()
        self.daemon = MockDaemon(self._append_log, self._accept_visible)
        self.daemon.wait_ready()

        grid = Gtk.Grid(column_spacing=8, row_spacing=6)
        grid.set_column_homogeneous(True)
        vbox.pack_start(grid, False, False, 4)

        buttons = [
            ("Open Settings (5 tabs)", lambda: self.daemon.send({"t": "settings"})),
            ("Open Welcome", lambda: self.daemon.send({"t": "welcome"})),
            ("OSD: Faol (yangi)", lambda: self.daemon.send({"t": "osd", "kind": "active_new"})),
            ("OSD: Eski yozuv", lambda: self.daemon.send({"t": "osd", "kind": "active_old"})),
            ("OSD: Öçirildi", lambda: self.daemon.send({"t": "osd", "kind": "off"})),
            ("OSD: Istisno", lambda: self.daemon.send({"t": "osd", "kind": "excluded"})),
            ("Popup (Tab badge)", lambda: self._show_demo_popup(False)),
            ("Popup (Enter badge)", lambda: self._show_demo_popup(True)),
            ("Hide Popup", lambda: self._hide_popup()),
            ("Toggle Active/Off", lambda: self._toggle("active")),
            ("Toggle Old Script", lambda: self._toggle("old")),
            ("Toggle Excluded", lambda: self._toggle("excluded")),
        ]
        for idx, (label, fn) in enumerate(buttons):
            btn = Gtk.Button(label=label)
            # Keep focus on the Gtk.Entry so AT-SPI caret stays active!
            btn.set_can_focus(False)
            btn.connect("clicked", lambda _b, f=fn: f())
            grid.attach(btn, idx % 2, idx // 2, 1, 1)

        scrolled = Gtk.ScrolledWindow()
        scrolled.set_vexpand(True)
        tv = Gtk.TextView(buffer=self.log_buf)
        tv.set_editable(False)
        tv.set_monospace(True)
        tv.set_can_focus(False)
        scrolled.add(tv)
        vbox.pack_start(scrolled, True, True, 0)

        self.connect("destroy", self._on_destroy)

    def _current_word_bounds(self) -> tuple[int, int, str]:
        text = self.entry.get_text()
        pos = self.entry.get_position()
        start = pos
        while start > 0 and not text[start - 1].isspace():
            start -= 1
        return start, pos, text[start:pos]

    def _visible_slice(self) -> tuple[list[str], int]:
        count = min(5, len(self.candidates))
        if count == 0:
            return [], -1
        start = max(0, (self.selected + 1) - count)
        page = self.candidates[start : start + count]
        sel = (self.selected - start) if self.navigated else -1
        return page, sel

    def _push_popup(self) -> None:
        page, sel = self._visible_slice()
        self.daemon.rev += 1
        self.daemon.send(
            {"t": "popup", "rev": self.daemon.rev, "selected": sel, "words": page}
        )

    def _on_entry_changed(self, _entry: Gtk.Entry) -> None:
        if self._updating_entry:
            return
        if not self.daemon.state["active"] or self.daemon.state["excluded"]:
            self._hide_popup()
            return
        text = self.entry.get_text()
        pos = self.entry.get_position()
        if not self.daemon.state["old"]:
            before = text[:pos]
            converted = convert_new_script(before)
            if converted != before:
                self._updating_entry = True
                self.entry.set_text(converted + text[pos:])
                self.entry.set_position(len(converted))
                self._updating_entry = False
        if not self.daemon.state["suggest"]:
            self._hide_popup()
            return
        _, _, word = self._current_word_bounds()
        matches = match_demo_words(word)
        if matches:
            self.candidates = matches
            self.selected = 0
            self.navigated = False
            self._push_popup()
        else:
            self._hide_popup()

    def _on_entry_key(self, _entry: Gtk.Entry, event: Gdk.EventKey) -> bool:
        if not self.candidates:
            return False
        kv = event.keyval
        if kv == Gdk.KEY_Down:
            if not self.navigated:
                self.navigated = True
                if len(self.candidates) > 1:
                    self.selected = 1
            else:
                self.selected = (self.selected + 1) % len(self.candidates)
            self._push_popup()
            return True
        if kv == Gdk.KEY_Up:
            if not self.navigated:
                self.navigated = True
                self.selected = len(self.candidates) - 1
            else:
                self.selected = (self.selected - 1) % len(self.candidates)
            self._push_popup()
            return True
        if kv == Gdk.KEY_Tab:
            self._accept_index(self.selected)
            return True
        if kv in (Gdk.KEY_Return, Gdk.KEY_KP_Enter) and self.navigated:
            self._accept_index(self.selected)
            return True
        if kv == Gdk.KEY_Escape:
            self._hide_popup()
            return True
        return False

    def _accept_visible(self, rev: int, visible_idx: int) -> bool:
        if rev != self.daemon.rev:
            return False
        count = min(5, len(self.candidates))
        if count == 0:
            return False
        start = max(0, (self.selected + 1) - count)
        abs_idx = start + visible_idx
        if 0 <= abs_idx < len(self.candidates):
            self._accept_index(abs_idx)
        return False

    def _accept_index(self, abs_idx: int) -> None:
        if not (0 <= abs_idx < len(self.candidates)):
            return
        chosen = self.candidates[abs_idx]
        start, pos, _ = self._current_word_bounds()
        text = self.entry.get_text()
        new_text = text[:start] + chosen + " " + text[pos:]
        self._updating_entry = True
        self.entry.set_text(new_text)
        self.entry.set_position(start + len(chosen) + 1)
        self._updating_entry = False
        self._hide_popup()

    def _toggle(self, key: str) -> None:
        self.daemon.state[key] = not self.daemon.state[key]
        self.daemon.send_state()

    def _show_demo_popup(self, navigated: bool) -> None:
        self.candidates = ["özbek", "özbekiston", "özbekça", "özbeklar", "özbekona", "özgarish"]
        self.selected = 1 if navigated else 0
        self.navigated = navigated
        self._push_popup()

    def _hide_popup(self) -> None:
        self.candidates = []
        self.selected = 0
        self.navigated = False
        self.daemon.rev += 1
        self.daemon.send({"t": "popup", "rev": self.daemon.rev, "selected": -1, "words": []})

    def _append_log(self, line: str) -> None:
        def _do():
            end = self.log_buf.get_end_iter()
            self.log_buf.insert(end, line + "\n")
            return False

        GLib.idle_add(_do)

    def _on_destroy(self, *_args) -> None:
        self.daemon.stop()
        Gtk.main_quit()


if __name__ == "__main__":
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    win = ControlWindow()
    win.show_all()
    win.entry.grab_focus()
    Gtk.main()
