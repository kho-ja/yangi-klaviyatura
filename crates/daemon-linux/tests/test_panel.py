"""GTK/X11 siz ishlaydigan `panel.py` birlik testlari (macOS va headless Linux)."""
from __future__ import annotations

import json
import os
import sys
import unittest

SRC_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "src"))
ASSETS_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "assets"))
if SRC_DIR not in sys.path:
    sys.path.insert(0, SRC_DIR)

import panel  # noqa: E402


class TestAssets(unittest.TestCase):
    def test_bundled_assets_exist(self) -> None:
        expected = [
            "tray-active.png",
            "tray-off.png",
            "tray-old.png",
            "tray-exception.png",
            "tray-unavailable.png",
            "tray-error.png",
            "intro.wav",
            "tap.wav",
        ]
        for filename in expected:
            full = os.path.join(ASSETS_DIR, filename)
            self.assertTrue(os.path.isfile(full), f"Asset topilmadi: {full}")
            self.assertGreater(os.path.getsize(full), 0, f"Asset bo'sh: {full}")

    def test_resolve_asset_priority_order(self) -> None:
        env_path = "/custom/env/assets/tray-active.png"
        exe_path = "/opt/yk/bin/assets/tray-active.png"
        home_path = "/home/tester/.local/share/yangi-klaviyatura/assets/tray-active.png"
        usr_path = "/usr/share/yangi-klaviyatura/assets/tray-active.png"

        # 1. YANGI_KLAVIYATURA_ASSETS env ustuvor
        found = panel.resolve_asset_path(
            "tray-active.png",
            exe_path="/opt/yk/bin/yangi-klaviyatura-linux",
            env={"YANGI_KLAVIYATURA_ASSETS": "/custom/env/assets"},
            home="/home/tester",
            exists=lambda p: p in {env_path, exe_path, home_path, usr_path},
        )
        self.assertEqual(found, env_path)

        # 2. <exe_dir>/assets ikkinchi
        found = panel.resolve_asset_path(
            "tray-active.png",
            exe_path="/opt/yk/bin/yangi-klaviyatura-linux",
            env={},
            home="/home/tester",
            exists=lambda p: p in {exe_path, home_path, usr_path},
        )
        self.assertEqual(found, exe_path)

        # 3. ~/.local/share/yangi-klaviyatura/assets
        found = panel.resolve_asset_path(
            "tray-active.png",
            exe_path="/opt/yk/bin/yangi-klaviyatura-linux",
            env={},
            home="/home/tester",
            exists=lambda p: p in {home_path, usr_path},
        )
        self.assertEqual(found, home_path)

        # 4. /usr/share/yangi-klaviyatura/assets
        found = panel.resolve_asset_path(
            "tray-active.png",
            exe_path="/opt/yk/bin/yangi-klaviyatura-linux",
            env={},
            home="/home/tester",
            exists=lambda p: p == usr_path,
        )
        self.assertEqual(found, usr_path)

        # 5. Repo assets real fayl tizimidan topiladi
        repo_found = panel.resolve_asset_path("intro.wav", env={}, home="/nonexistent")
        self.assertIsNotNone(repo_found)
        assert repo_found is not None
        self.assertTrue(repo_found.endswith(os.path.join("assets", "intro.wav")))


class TestParsePacket(unittest.TestCase):
    def test_state_packet(self) -> None:
        raw = json.dumps(
            {
                "t": "state",
                "active": True,
                "old": True,
                "suggest": False,
                "model": True,
                "indicator": False,
                "sound": False,
                "still": True,
                "autostart": True,
                "auto_capitalize": True,
                "excluded": False,
                "has_model": True,
                "has_dict": False,
                "error": False,
                "version": "0.2.0",
                "fallback": "X -> O'",
                "exceptions": ["kitty", "alacritty"],
            }
        ).encode("utf-8")
        pkt = panel.parse_packet(raw)
        self.assertIsNotNone(pkt)
        assert pkt is not None
        self.assertEqual(pkt["t"], "state")
        self.assertTrue(pkt["active"])
        self.assertTrue(pkt["old"])
        self.assertFalse(pkt["suggest"])
        self.assertFalse(pkt["indicator"])
        self.assertFalse(pkt["sound"])
        self.assertTrue(pkt["still"])
        self.assertTrue(pkt["autostart"])
        self.assertTrue(pkt["auto_capitalize"])
        self.assertFalse(pkt["has_dict"])
        self.assertEqual(pkt["version"], "0.2.0")
        self.assertEqual(pkt["fallback"], "X -> O'")
        self.assertEqual(pkt["exceptions"], ["kitty", "alacritty"])

    def test_popup_packet(self) -> None:
        pkt = panel.parse_packet('{"t":"popup","rev":42,"selected":-1,"words":["özbek","özbekiston"]}')
        self.assertEqual(
            pkt,
            {"t": "popup", "rev": 42, "selected": -1, "words": ["özbek", "özbekiston"]},
        )
        # 5 tadan ortiq so'z kesiladi
        pkt_many = panel.parse_packet(
            json.dumps({"t": "popup", "rev": 7, "selected": 2, "words": ["a", "b", "c", "d", "e", "f"]})
        )
        assert pkt_many is not None
        self.assertEqual(len(pkt_many["words"]), 5)
        self.assertEqual(pkt_many["selected"], 2)

    def test_osd_and_control_packets(self) -> None:
        for kind in ("active_new", "active_old", "off", "excluded", "error"):
            self.assertEqual(panel.parse_packet(json.dumps({"t": "osd", "kind": kind})), {"t": "osd", "kind": kind})
        self.assertIsNone(panel.parse_packet('{"t":"osd","kind":"invalid"}'))

        for kind in ("welcome", "settings", "quit"):
            self.assertEqual(panel.parse_packet(json.dumps({"t": kind})), {"t": kind})

    def test_invalid_packets_return_none(self) -> None:
        for bad in (b"", b"\xff\xfe", "not-json", "[]", "{}", '{"t":"unknown"}', '{"t":"popup","rev":"x"}'):
            self.assertIsNone(panel.parse_packet(bad))


class TestTrayStateAndFlags(unittest.TestCase):
    def test_resolve_tray_state_all_6_icons_and_tooltips(self) -> None:
        cases = [
            ({"active": False}, "tray-off", "Öçirilgan"),
            ({"active": True, "error": True}, "tray-error", "Matnni kiritişda xato"),
            ({"active": True, "excluded": True}, "tray-exception", "Bu ilovada öçirilgan"),
            ({"active": True, "has_model": False}, "tray-unavailable", "Model yuklanmadi"),
            ({"active": True, "has_dict": False}, "tray-unavailable", "Söz takliflari işlamayapti"),
            ({"active": True, "old": True}, "tray-old", "Faol · eski yozuv"),
            ({"active": True, "old": False}, "tray-active", "Faol · yangi alifbo"),
        ]
        for overrides, expected_icon, expected_label in cases:
            st = panel.default_state()
            st.update(overrides)
            icon, label, tip = panel.resolve_tray_state(st)
            self.assertEqual(icon, expected_icon)
            self.assertEqual(label, expected_label)
            self.assertEqual(tip, f"Yangi Klaviyatura · {expected_label} · Ctrl+Alt+Y")
            self.assertNotIn("eski alifbo", tip.lower())

    def test_build_tray_flags(self) -> None:
        st = {
            "active": True,
            "old": True,
            "suggest": True,
            "excluded": True,
            "has_model": False,
            "has_dict": False,
            "error": True,
        }
        self.assertEqual(panel.build_tray_flags(st), 0b1111111)
        st_clean = {
            "active": False,
            "old": False,
            "suggest": False,
            "excluded": False,
            "has_model": True,
            "has_dict": True,
            "error": False,
        }
        self.assertEqual(panel.build_tray_flags(st_clean), 0)

    def test_build_settings_flags(self) -> None:
        st = {
            "active": True,
            "old": True,
            "suggest": True,
            "model": True,
            "indicator": True,
            "autostart": True,
            "auto_capitalize": True,
            "has_model": False,
            "has_dict": False,
            "excluded": True,
        }
        self.assertEqual(panel.build_settings_flags(st, has_prev=True, has_next=True), (1 << 12) - 1)
        st_min = {
            "active": False,
            "old": False,
            "suggest": False,
            "model": False,
            "indicator": False,
            "autostart": False,
            "auto_capitalize": False,
            "has_model": True,
            "has_dict": True,
            "excluded": False,
        }
        self.assertEqual(panel.build_settings_flags(st_min, has_prev=False, has_next=False), 0)

    def test_build_journey_flags(self) -> None:
        st = {
            "active": True,
            "old": True,
            "suggest": True,
            "model": True,
            "sound": False,  # bit 4: sound_muted
            "still": True,  # bit 5
            "indicator": True,  # bit 6
            "has_model": False,  # bit 7: no_model
            "autostart": True,  # bit 8
            "has_dict": False,  # bit 9: no_dictionary
        }
        self.assertEqual(panel.build_journey_flags(st), (1 << 10) - 1)
        # still_override overrides state["still"]
        self.assertEqual(panel.build_journey_flags(st, still_override=False) & (1 << 5), 0)

    def test_page3_toggles_mapping(self) -> None:
        self.assertEqual(panel.PAGE3_TOGGLES, ("suggest", "indicator", "autostart"))


class TestDesktopFrameCommands(unittest.TestCase):
    def test_format_all_commands(self) -> None:
        self.assertEqual(
            panel.format_desktop_frame_cmd("journey", page=1, phase=640, flags=261, last_toggle=0, scale=2),
            "journey 1 640 261 0 2\n",
        )
        self.assertEqual(
            panel.format_desktop_frame_cmd("popup", selected=-1, strip=False, scale=1, words=["özbek", "özbekiston"]),
            "popup -1 0 1 özbek\tözbekiston\n",
        )
        self.assertEqual(
            panel.format_desktop_frame_cmd("popup", selected=2, strip=True, scale=2, words=["salom"]),
            "popup 2 1 2 salom\n",
        )
        self.assertEqual(
            panel.format_desktop_frame_cmd("tray", flags=5, hover=1, scale=2, app_name="Firefox"),
            "tray 5 1 2\tFirefox\n",
        )
        self.assertEqual(
            panel.format_desktop_frame_cmd("tray", flags=5, hover=-1, scale=1),
            "tray 5 -1 1\n",
        )
        self.assertEqual(
            panel.format_desktop_frame_cmd(
                "settings", tab=2, flags=31, hover=7, page=1, scale=1, fallback="X=O'", app_payload="Kitty|kitty|0"
            ),
            "settings 2 31 7 1 1\tX=O'\tKitty|kitty|0\n",
        )
        self.assertEqual(panel.format_desktop_frame_cmd("release-intro"), "release-intro\n")


class TestHitTesting(unittest.TestCase):
    def test_hit_tray(self) -> None:
        self.assertEqual(panel.hit_tray(150, 90), 0)
        self.assertEqual(panel.hit_tray(150, 140), 1)
        self.assertEqual(panel.hit_tray(150, 185), 2)
        self.assertEqual(panel.hit_tray(150, 230), 3)
        self.assertEqual(panel.hit_tray(150, 50), -1)
        self.assertEqual(panel.hit_tray(150, 260), -1)
        self.assertEqual(panel.hit_tray(2, 100), -1)

    def test_hit_settings(self) -> None:
        # 5 sidebar tabs -> 10..14
        for idx in range(5):
            self.assertEqual(panel.hit_settings(0, 80, 95 + idx * 46), 10 + idx)
        # Tab 0 (Umumiy): 4 rows @ 60px
        for row in range(4):
            self.assertEqual(panel.hit_settings(0, 300, 90 + row * 60), row)
        # Tab 1 (Yoziş): 3 interactive rows, 4th ("Zaxira tugmalar") non-interactive
        for row in range(3):
            self.assertEqual(panel.hit_settings(1, 300, 90 + row * 60), row)
        self.assertEqual(panel.hit_settings(1, 300, 90 + 3 * 60), -1)
        # Tab 2 (Ilovalar): app rows + footer 7, 8, 9
        self.assertEqual(panel.hit_settings(2, 300, 100, app_count=2), 0)
        self.assertEqual(panel.hit_settings(2, 300, 172, app_count=2), 1)
        self.assertEqual(panel.hit_settings(2, 300, 244, app_count=2), -1)
        self.assertEqual(panel.hit_settings(2, 300, 350, app_count=2), 7)
        self.assertEqual(panel.hit_settings(2, 470, 350, app_count=2), 8)
        self.assertEqual(panel.hit_settings(2, 580, 350, app_count=2), 9)
        # Tab 3 (Maxfiylik): info-only
        self.assertEqual(panel.hit_settings(3, 300, 100), -1)
        # Tab 4 (Haqida): only row 2 ("Taniştiruvni qayta oçiş ›")
        self.assertEqual(panel.hit_settings(4, 300, 100), -1)
        self.assertEqual(panel.hit_settings(4, 300, 172), -1)
        self.assertEqual(panel.hit_settings(4, 300, 250), 2)

    def test_hit_journey(self) -> None:
        # Sound toggle ♪
        self.assertEqual(panel.hit_journey(0, 740, 30), ("sound", None))
        # Motion toggle
        self.assertEqual(panel.hit_journey(0, 700, 30), ("still", None))
        # Next & Prev
        self.assertEqual(panel.hit_journey(0, 680, 460), ("next", None))
        self.assertEqual(panel.hit_journey(1, 80, 460), ("prev", None))
        # Page 1 clickable "Özbekiston" headline
        self.assertEqual(panel.hit_journey(1, 400, 200, old=False), ("toggle", "alphabet"))
        self.assertEqual(panel.hit_journey(1, 400, 200, old=True), ("toggle", "alphabet"))
        # Page 1 segmented pill
        self.assertEqual(panel.hit_journey(1, 480, 300, old=False), ("toggle", "alphabet"))
        self.assertIsNone(panel.hit_journey(1, 480, 300, old=True))
        self.assertEqual(panel.hit_journey(1, 300, 300, old=True), ("toggle", "alphabet"))
        self.assertIsNone(panel.hit_journey(1, 300, 300, old=False))
        # Page 3 rows
        self.assertEqual(panel.hit_journey(3, 400, 230), ("page3", 0))
        self.assertEqual(panel.hit_journey(3, 400, 280), ("page3", 1))
        self.assertEqual(panel.hit_journey(3, 400, 330), ("page3", 2))

    def test_hit_popup(self) -> None:
        # Vertical
        self.assertEqual(panel.hit_popup(50, 10, 3, strip=False), 0)
        self.assertEqual(panel.hit_popup(50, 50, 3, strip=False), 1)
        self.assertEqual(panel.hit_popup(50, 90, 3, strip=False), 2)
        self.assertEqual(panel.hit_popup(50, 140, 3, strip=False), -1)
        # Strip
        self.assertEqual(panel.hit_popup(20, 20, 3, strip=True), 0)
        self.assertEqual(panel.hit_popup(200, 20, 3, strip=True), 1)
        self.assertEqual(panel.hit_popup(380, 20, 3, strip=True), 2)
        self.assertEqual(panel.hit_popup(600, 20, 3, strip=True), -1)
        # Empty
        self.assertEqual(panel.hit_popup(20, 20, 0, strip=False), -1)


class TestOsdAndPlacement(unittest.TestCase):
    def test_osd_alpha_curve(self) -> None:
        self.assertEqual(panel.osd_alpha(-10), 1.0)
        self.assertEqual(panel.osd_alpha(0), 1.0)
        self.assertEqual(panel.osd_alpha(600), 1.0)
        self.assertAlmostEqual(panel.osd_alpha(700), 0.5)
        self.assertEqual(panel.osd_alpha(800), 0.0)
        self.assertEqual(panel.osd_alpha(950), 0.0)

    def test_place_popup_vertical_and_strip(self) -> None:
        workarea = (0, 0, 1920, 1080)
        # Caret available -> vertical below caret
        px, py, strip, w, h = panel.place_popup((200, 300, 2, 20), workarea, 3)
        self.assertFalse(strip)
        self.assertEqual((w, h), (282, 10 + 38 * 3))
        self.assertEqual((px, py), (200, 326))

        # Caret near bottom -> flips above caret
        px, py, strip, w, h = panel.place_popup((200, 1040, 2, 20), workarea, 3)
        self.assertFalse(strip)
        self.assertLess(py, 1040)

        # Caret unavailable -> horizontal strip bottom-center
        px, py, strip, w, h = panel.place_popup(None, workarea, 3)
        self.assertTrue(strip)
        self.assertEqual((w, h), (10 + 180 * 3, 48))
        self.assertEqual(px, (1920 - w) // 2)
        self.assertEqual(py, 1080 - 48 - 24)

    def test_place_osd_clamps_to_workarea(self) -> None:
        workarea = (0, 0, 1920, 1080)
        self.assertEqual(panel.place_osd((1900, 1070), workarea, 200, 42), (1720, 996))
        self.assertEqual(panel.place_osd((100, 100), workarea, 200, 42), (100, 108))


class TestAppsPaginationAndHelpers(unittest.TestCase):
    def test_build_apps_page_merges_and_paginates(self) -> None:
        running = [("Firefox", "firefox"), ("Kitty", "kitty"), ("Code", "code")]
        exceptions = ["kitty", "alacritty"]
        items0, p0, prev0, next0, payload0 = panel.build_apps_page(running, exceptions, 0)
        self.assertEqual(p0, 0)
        self.assertFalse(prev0)
        self.assertTrue(next0)
        self.assertEqual(items0, [("Firefox", "firefox", True), ("Kitty", "kitty", False), ("Code", "code", True)])
        self.assertEqual(payload0, "Firefox|firefox|1;Kitty|kitty|0;Code|code|1")

        items1, p1, prev1, next1, payload1 = panel.build_apps_page(running, exceptions, 1)
        self.assertEqual(p1, 1)
        self.assertTrue(prev1)
        self.assertFalse(next1)
        self.assertEqual(items1, [("alacritty", "alacritty", False)])
        self.assertEqual(payload1, "alacritty|alacritty|0")

    def test_audio_player_detection(self) -> None:
        self.assertEqual(panel.find_audio_player(lambda c: "/usr/bin/pw-play" if c == "pw-play" else None), ["pw-play"])
        self.assertEqual(panel.find_audio_player(lambda c: "/usr/bin/paplay" if c == "paplay" else None), ["paplay"])
        self.assertEqual(panel.find_audio_player(lambda c: "/usr/bin/aplay" if c == "aplay" else None), ["aplay", "-q"])
        self.assertIsNone(panel.find_audio_player(lambda _c: None))

    def test_cycle_focus(self) -> None:
        targets = [10, 11, 12, 0, 1]
        self.assertEqual(panel.cycle_focus(targets, -1, backwards=False), 10)
        self.assertEqual(panel.cycle_focus(targets, -1, backwards=True), 1)
        self.assertEqual(panel.cycle_focus(targets, 10, backwards=False), 11)
        self.assertEqual(panel.cycle_focus(targets, 10, backwards=True), 1)


if __name__ == "__main__":
    unittest.main()
