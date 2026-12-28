"""GTK3 panel yordamchisi: tray popover, 5-bo'limli sozlamalar, tanishtiruv, OSD va takliflar.

Faqat tayyor takliflar va holat bayroqlari olinadi. Matn maydonining mazmuni o'qilmaydi.
Barcha sof mantiqiy funksiyalar GTK/X11 siz import qilinadi va testlanadi.
"""
from __future__ import annotations

import json
import math
import os
import shutil
import socket
import subprocess
import sys
import threading
import time
from typing import Any, Callable, Mapping, Optional, Sequence

# ---------------------------------------------------------------------------
# Konstantalar va sof jadvallar
# ---------------------------------------------------------------------------

TRAY_WIDTH = 306
TRAY_HEIGHT = 266
SETTINGS_WIDTH = 660
SETTINGS_HEIGHT = 396
JOURNEY_WIDTH = 800
JOURNEY_HEIGHT = 520

POPUP_VERTICAL_WIDTH = 282
POPUP_ROW_HEIGHT = 38
POPUP_PAD = 5
POPUP_STRIP_COL_WIDTH = 180
POPUP_STRIP_HEIGHT = 48

OSD_HEIGHT = 42
OSD_MIN_WIDTH = 135
OSD_RADIUS = 21
OSD_SOLID_MS = 600.0
OSD_TOTAL_MS = 800.0
OSD_TICK_MS = 25

JOURNEY_FRAME_MS = 16  # 60 FPS
JOURNEY_DURATION_MS = {0: 1150, 1: 1150, 2: 0, 3: 0, 4: 1900}

# 3-sahifa (Sozlamalar) qatorlari -> daemon toggle buyruqlari
PAGE3_TOGGLES: tuple[str, str, str] = ("suggest", "indicator", "autostart")

# Tray popover qatorlari -> (kind, command)
TRAY_ACTIONS: tuple[tuple[str, str], ...] = (
    ("toggle", "power"),
    ("toggle", "suggest"),
    ("settings", ""),
    ("quit", ""),
)

# Settings Umumiy (tab 0) va Yoziş (tab 1) qatorlari -> daemon toggle buyruqlari
SETTINGS_TAB0_TOGGLES: tuple[str, ...] = ("power", "alphabet", "indicator", "autostart")
SETTINGS_TAB1_TOGGLES: tuple[str, ...] = ("suggest", "model", "auto_capitalize")

# Mode OSD / HUD holatlari: kind -> (icon_stem, label)
OSD_SPECS: dict[str, tuple[str, str]] = {
    "active_new": ("tray-active", "Faol · yangi alifbo"),
    "active_old": ("tray-old", "Faol · eski yozuv"),
    "off": ("tray-off", "Öçirildi"),
    "excluded": ("tray-exception", "Bu ilovada öçirilgan"),
    "error": ("tray-error", "Matnni kiritişda xato"),
}

STOCK_ICON_FALLBACK: dict[str, str] = {
    "tray-active": "input-keyboard",
    "tray-old": "input-keyboard",
    "tray-exception": "input-keyboard",
    "tray-off": "process-stop",
    "tray-unavailable": "dialog-warning",
    "tray-error": "dialog-error",
}

DEFAULT_STATE: dict[str, Any] = {
    "t": "state",
    "active": True,
    "old": False,
    "suggest": True,
    "model": True,
    "indicator": True,
    "sound": True,
    "still": False,
    "autostart": False,
    "auto_capitalize": False,
    "excluded": False,
    "has_model": True,
    "has_dict": True,
    "error": False,
    "version": "0.2.0",
    "fallback": "",
    "exceptions": [],
}


# ---------------------------------------------------------------------------
# Sof (GTK/X11 siz) funksiyalar
# ---------------------------------------------------------------------------


def default_state() -> dict[str, Any]:
    """Boshlang'ich daemon holati nusxasini qaytaradi."""
    st = dict(DEFAULT_STATE)
    st["exceptions"] = []
    return st


def resolve_asset_path(
    name: str,
    exe_path: Optional[str] = None,
    env: Optional[Mapping[str, str]] = None,
    home: Optional[str] = None,
    script_dir: Optional[str] = None,
    exists: Callable[[str], bool] = os.path.isfile,
) -> Optional[str]:
    """Asset faylini (PNG/WAV) standart qidiruv tartibida topadi.

    Tartib:
    1. `YANGI_KLAVIYATURA_ASSETS` muhit o'zgaruvchisi
    2. `<exe_dir>/assets`
    3. `<repo>/crates/daemon-linux/assets`
    4. `~/.local/share/yangi-klaviyatura/assets`
    5. `/usr/share/yangi-klaviyatura/assets`
    """
    if not name:
        return None
    env_map = os.environ if env is None else env
    candidates: list[str] = []

    env_dir = env_map.get("YANGI_KLAVIYATURA_ASSETS")
    if env_dir:
        candidates.append(os.path.join(env_dir, name))

    if exe_path:
        exe_dir = os.path.dirname(os.path.abspath(exe_path))
        candidates.append(os.path.join(exe_dir, "assets", name))

    if script_dir:
        candidates.append(os.path.abspath(os.path.join(script_dir, "..", "assets", name)))
    elif "__file__" in globals():
        here = os.path.dirname(os.path.abspath(__file__))
        candidates.append(os.path.abspath(os.path.join(here, "..", "assets", name)))
    candidates.append(os.path.abspath(os.path.join(os.getcwd(), "crates", "daemon-linux", "assets", name)))

    user_home = os.path.expanduser("~") if home is None else home
    if user_home:
        candidates.append(os.path.join(user_home, ".local", "share", "yangi-klaviyatura", "assets", name))

    candidates.append(os.path.join("/usr/share/yangi-klaviyatura/assets", name))

    for path in candidates:
        if exists(path):
            return path
    return None


def parse_packet(raw: bytes | str) -> Optional[dict[str, Any]]:
    """Daemon -> Helper JSON paketini tahlil qiladi va me'yorlashtiradi."""
    if isinstance(raw, bytes):
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError:
            return None
    elif isinstance(raw, str):
        text = raw
    else:
        return None

    text = text.strip()
    if not text:
        return None
    try:
        data = json.loads(text)
    except (ValueError, TypeError):
        return None
    if not isinstance(data, dict):
        return None

    kind = data.get("t")
    if not isinstance(kind, str):
        return None

    if kind == "state":
        out = default_state()
        for key in (
            "active",
            "old",
            "suggest",
            "model",
            "indicator",
            "sound",
            "still",
            "autostart",
            "auto_capitalize",
            "excluded",
            "has_model",
            "has_dict",
            "error",
        ):
            if key in data:
                out[key] = bool(data[key])
        if isinstance(data.get("version"), str):
            out["version"] = data["version"]
        if isinstance(data.get("fallback"), str):
            out["fallback"] = data["fallback"]
        excs = data.get("exceptions")
        if isinstance(excs, list):
            out["exceptions"] = [str(x) for x in excs if isinstance(x, str) and x]
        return out

    if kind == "popup":
        rev = data.get("rev", 0)
        selected = data.get("selected", -1)
        words = data.get("words", [])
        if not isinstance(rev, int) or isinstance(rev, bool):
            return None
        if not isinstance(selected, int) or isinstance(selected, bool):
            selected = -1
        if not isinstance(words, list):
            words = []
        clean_words = [str(w) for w in words[:5] if isinstance(w, str) and w]
        return {"t": "popup", "rev": rev, "selected": selected, "words": clean_words}

    if kind == "osd":
        osd_kind = data.get("kind")
        if not isinstance(osd_kind, str) or osd_kind not in OSD_SPECS:
            return None
        return {"t": "osd", "kind": osd_kind}

    if kind in ("welcome", "settings", "quit"):
        return {"t": kind}

    return None


def resolve_tray_state(state: Mapping[str, Any]) -> tuple[str, str, str]:
    """Holatga ko'ra `(icon_stem, status_label, tooltip)` uchligini qaytaradi."""
    active = bool(state.get("active", True))
    old = bool(state.get("old", False))
    excluded = bool(state.get("excluded", False))
    has_model = bool(state.get("has_model", True))
    has_dict = bool(state.get("has_dict", True))
    error = bool(state.get("error", False))

    if not active:
        icon, label = "tray-off", "Öçirilgan"
    elif error:
        icon, label = "tray-error", "Matnni kiritişda xato"
    elif excluded:
        icon, label = "tray-exception", "Bu ilovada öçirilgan"
    elif not has_model:
        icon, label = "tray-unavailable", "Model yuklanmadi"
    elif not has_dict:
        icon, label = "tray-unavailable", "Söz takliflari işlamayapti"
    elif old:
        icon, label = "tray-old", "Faol · eski yozuv"
    else:
        icon, label = "tray-active", "Faol · yangi alifbo"

    tooltip = f"Yangi Klaviyatura · {label} · Ctrl+Alt+Y"
    return icon, label, tooltip


def build_tray_flags(state: Mapping[str, Any]) -> int:
    """`--desktop-frames tray` uchun u16 bayroq niqobini tuzadi (bits 0..6)."""
    flags = 0
    if state.get("active", True):
        flags |= 1 << 0
    if state.get("old", False):
        flags |= 1 << 1
    if state.get("suggest", True):
        flags |= 1 << 2
    if state.get("excluded", False):
        flags |= 1 << 3
    if not state.get("has_model", True):
        flags |= 1 << 4
    if not state.get("has_dict", True):
        flags |= 1 << 5
    if state.get("error", False):
        flags |= 1 << 6
    return flags


def build_settings_flags(
    state: Mapping[str, Any],
    has_prev: bool = False,
    has_next: bool = False,
) -> int:
    """`--desktop-frames settings` uchun u16 bayroq niqobini tuzadi (bits 0..11)."""
    flags = 0
    if state.get("active", True):
        flags |= 1 << 0
    if state.get("old", False):
        flags |= 1 << 1
    if state.get("suggest", True):
        flags |= 1 << 2
    if state.get("model", True):
        flags |= 1 << 3
    if state.get("indicator", True):
        flags |= 1 << 4
    if state.get("autostart", False):
        flags |= 1 << 5
    if state.get("auto_capitalize", False):
        flags |= 1 << 6
    if not state.get("has_model", True):
        flags |= 1 << 7
    if not state.get("has_dict", True):
        flags |= 1 << 8
    if state.get("excluded", False):
        flags |= 1 << 9
    if has_prev:
        flags |= 1 << 10
    if has_next:
        flags |= 1 << 11
    return flags


def build_journey_flags(
    state: Mapping[str, Any],
    still_override: Optional[bool] = None,
) -> int:
    """`--desktop-frames journey` uchun u16 bayroq niqobini tuzadi (bits 0..9)."""
    still = bool(state.get("still", False)) if still_override is None else bool(still_override)
    flags = 0
    if state.get("active", True):
        flags |= 1 << 0
    if state.get("old", False):
        flags |= 1 << 1
    if state.get("suggest", True):
        flags |= 1 << 2
    if state.get("model", True):
        flags |= 1 << 3
    if not state.get("sound", True):
        flags |= 1 << 4  # sound_muted
    if still:
        flags |= 1 << 5
    if state.get("indicator", True):
        flags |= 1 << 6
    if not state.get("has_model", True):
        flags |= 1 << 7  # no_model
    if state.get("autostart", False):
        flags |= 1 << 8
    if not state.get("has_dict", True):
        flags |= 1 << 9  # no_dictionary
    return flags


def format_desktop_frame_cmd(kind: str, **kwargs: Any) -> str:
    """`--desktop-frames` stdin buyruq satrini formatlaydi."""
    if kind == "release-intro":
        return "release-intro\n"

    scale = kwargs.get("scale", 1)
    if kind == "journey":
        page = int(kwargs.get("page", 0))
        phase = kwargs.get("phase", 0)
        flags = int(kwargs.get("flags", 0))
        last_toggle = int(kwargs.get("last_toggle", -1))
        return f"journey {page} {phase} {flags} {last_toggle} {scale}\n"

    if kind == "popup":
        selected = int(kwargs.get("selected", -1))
        strip = 1 if kwargs.get("strip", False) else 0
        words = [str(w).replace("\t", " ").replace("\n", " ") for w in (kwargs.get("words") or [])[:5]]
        if words:
            return f"popup {selected} {strip} {scale} " + "\t".join(words) + "\n"
        return f"popup {selected} {strip} {scale}\n"

    if kind == "tray":
        flags = int(kwargs.get("flags", 0))
        hover = int(kwargs.get("hover", -1))
        app_name = str(kwargs.get("app_name") or "").replace("\t", " ").replace("\n", " ")
        if app_name:
            return f"tray {flags} {hover} {scale}\t{app_name}\n"
        return f"tray {flags} {hover} {scale}\n"

    if kind == "settings":
        tab = int(kwargs.get("tab", 0))
        flags = int(kwargs.get("flags", 0))
        hover = int(kwargs.get("hover", -1))
        page = int(kwargs.get("page", 0))
        fallback = str(kwargs.get("fallback") or "").replace("\t", " ").replace("\n", " ")
        app_payload = str(kwargs.get("app_payload") or "").replace("\t", " ").replace("\n", " ")
        if fallback or app_payload:
            return f"settings {tab} {flags} {hover} {page} {scale}\t{fallback}\t{app_payload}\n"
        return f"settings {tab} {flags} {hover} {page} {scale}\n"

    raise ValueError(f"Noma'lum desktop-frame turi: {kind!r}")


def hit_tray(x: float, y: float) -> int:
    """Tray popover (`306x266`) ichida bosilgan qatorni qaytaradi (`0..3` yoki `-1`)."""
    if 8 <= x < 298 and 76 <= y < 256:
        return int((y - 76) // 45)
    return -1


def hit_settings(tab: int, x: float, y: float, app_count: int = 0) -> int:
    """5-bo'limli Sozlamalar oynasida (`660x396`) hit-test bajaradi.

    Qaytaradi:
    - `10..14`: yon panel bo'limlari (`Umumiy`..`Haqida`)
    - `7..9`: `Ilovalar` pastki tugmalari (`7=Refresh, 8=Prev, 9=Next`)
    - `0..3`: joriy bo'limdagi interaktiv qator indeksi
    - `-1`: bo'sh joy yoki interaktiv bo'lmagan qator
    """
    if tab == 2 and 326 <= y < 374 and 208 <= x < 630:
        if x < 418:
            return 7
        if x < 521:
            return 8
        return 9

    if 12 <= x < 174 and 83 <= y < 313 and (y - 83) % 46 < 40:
        return 10 + int((y - 83) // 46)

    if not (194 <= x < 644):
        return -1

    if tab == 0:
        if 76 <= y < 76 + 4 * 60:
            return int((y - 76) // 60)
    elif tab == 1:
        # 4-qator ("Zaxira tugmalar") faqat ma'lumot — bosilmaydi.
        if 76 <= y < 76 + 3 * 60:
            return int((y - 76) // 60)
    elif tab == 2:
        n = min(3, max(0, app_count))
        if n > 0 and 76 <= y < 76 + n * 72:
            return int((y - 76) // 72)
    elif tab == 3:
        # Maxfiylik — faqat ma'lumot.
        return -1
    elif tab == 4:
        # Haqida — faqat 2-qator ("Taniştiruvni qayta oçiş ›") interaktiv.
        if 76 + 2 * 72 <= y < 76 + 3 * 72:
            return 2

    return -1


def settings_focus_targets(tab: int, app_count: int = 0) -> list[int]:
    """Sozlamalar oynasi klaviatura navigatsiyasi uchun fokus nishonlari ro'yxati."""
    targets = [10, 11, 12, 13, 14]
    if tab == 0:
        targets.extend([0, 1, 2, 3])
    elif tab == 1:
        targets.extend([0, 1, 2])
    elif tab == 2:
        targets.extend(range(min(3, max(0, app_count))))
        targets.extend([7, 8, 9])
    elif tab == 4:
        targets.append(2)
    return targets


def hit_journey(page: int, x: float, y: float, old: bool = False) -> Optional[tuple[str, Any]]:
    """Tanishtiruv oynasi (`800x520`) uchun klik hit-testi.

    Qaytaradi:
    - `("sound", None)` — `♪` ovoz tugmasi
    - `("still", None)` — animatsiya tugmasi
    - `("next", None)` — keyingi/yakunlash tugmasi
    - `("prev", None)` — orqaga/takrorlash tugmasi
    - `("toggle", "alphabet")` — 1-sahifa `"Özbekiston"` sarlavhasi yoki alifbo tugmasi
    - `("page3", idx)` — 3-sahifa qatori (`0..2`, `PAGE3_TOGGLES` orqali)
    - `None` — hech narsa
    """
    if 726 <= x < 762 and 18 <= y < 54:
        return ("sound", None)
    if 680 <= x < 716 and 18 <= y < 54:
        return ("still", None)
    if 438 <= y < 490 and 602 <= x < 766:
        return ("next", None)
    if 438 <= y < 490 and 24 <= x < 166:
        return ("prev", None)
    if page == 1:
        if 180 <= x < 620 and 151 <= y < 254:
            return ("toggle", "alphabet")
        if 245 <= x < 555 and 274 <= y < 326:
            want_old = x >= 400
            if want_old != bool(old):
                return ("toggle", "alphabet")
            return None
    if page == 3 and 210 <= x < 590 and 216 <= y < 360:
        idx = int((y - 216) // 48)
        if 0 <= idx < len(PAGE3_TOGGLES):
            return ("page3", idx)
    return None


def hit_popup(x: float, y: float, count: int, strip: bool) -> int:
    """Taklif oynasida bosilgan so'z indeksini qaytaradi (`0..count-1` yoki `-1`)."""
    n = min(5, max(0, count))
    if n == 0:
        return -1
    if strip:
        if not (POPUP_PAD <= y < POPUP_STRIP_HEIGHT - POPUP_PAD):
            return -1
        if not (POPUP_PAD <= x < POPUP_PAD + POPUP_STRIP_COL_WIDTH * n):
            return -1
        idx = int((x - POPUP_PAD) // POPUP_STRIP_COL_WIDTH)
        return idx if 0 <= idx < n else -1
    if not (POPUP_PAD <= x < POPUP_VERTICAL_WIDTH - POPUP_PAD):
        return -1
    if not (POPUP_PAD <= y < POPUP_PAD + POPUP_ROW_HEIGHT * n):
        return -1
    idx = int((y - POPUP_PAD) // POPUP_ROW_HEIGHT)
    return idx if 0 <= idx < n else -1


def osd_alpha(elapsed_ms: float) -> float:
    """Mode OSD shaffofligi: 0..600ms solid (1.0), 600..800ms chiziqli so'nish (1.0..0.0)."""
    if elapsed_ms <= OSD_SOLID_MS:
        return 1.0
    if elapsed_ms >= OSD_TOTAL_MS:
        return 0.0
    return (OSD_TOTAL_MS - elapsed_ms) / (OSD_TOTAL_MS - OSD_SOLID_MS)


def place_popup(
    caret_rect: Optional[tuple[int, int, int, int]],
    workarea: tuple[int, int, int, int],
    count: int,
) -> tuple[int, int, bool, int, int]:
    """Taklif oynasi joylashuvi va rejimini (vertikal yoki gorizontal strip) hisoblaydi.

    Qaytaradi: `(x, y, strip, width, height)`.
    """
    n = max(1, min(5, count))
    wx, wy, ww, wh = workarea

    if caret_rect is not None:
        cx, cy, _cw, ch = caret_rect
        if 0 < ch < 300 and wx <= cx < wx + ww and wy <= cy < wy + wh:
            width = POPUP_VERTICAL_WIDTH
            height = POPUP_PAD * 2 + POPUP_ROW_HEIGHT * n
            below = cy + ch + 6
            top = below if below + height <= wy + wh else cy - height - 6
            px = max(wx, min(cx, wx + ww - width))
            py = max(wy, min(top, wy + wh - height))
            return int(px), int(py), False, width, height

    # Kursor koordinatasi mavjud emas (Wayland yoki AT-SPI yo'q): pastki-markaziy strip.
    width = POPUP_PAD * 2 + POPUP_STRIP_COL_WIDTH * n
    height = POPUP_STRIP_HEIGHT
    px = max(wx, min(wx + (ww - width) // 2, wx + ww - width))
    py = max(wy, min(wy + wh - height - 24, wy + wh - height))
    return int(px), int(py), True, width, height


def place_osd(
    anchor: tuple[int, int],
    workarea: tuple[int, int, int, int],
    width: int,
    height: int = OSD_HEIGHT,
    gap: int = 8,
) -> tuple[int, int]:
    """OSD tabletkasini kursor (yoki sichqoncha) yoniga ish maydoni ichida joylashtiradi."""
    ax, ay = anchor
    wx, wy, ww, wh = workarea
    y = ay + gap if ay + gap + height <= wy + wh else ay - height - 4 * gap
    x = max(wx, min(ax, wx + ww - width))
    y = max(wy, min(y, wy + wh - height))
    return int(x), int(y)


def build_apps_page(
    running_apps: Sequence[tuple[str, str]],
    exceptions: Sequence[str],
    page: int,
    per_page: int = 3,
) -> tuple[list[tuple[str, str, bool]], int, bool, bool, str]:
    """`Ilovalar` bo'limi uchun sahifalangan ilovalar ro'yxati va payload tuzadi.

    Qaytaradi: `(page_items, clamped_page, has_prev, has_next, app_payload)`
    Bu yerda `page_items` elementlari `(display_name, app_id, allowed)` ko'rinishida.
    """
    exc_set = {e.lower() for e in exceptions if e}
    merged: list[tuple[str, str, bool]] = []
    seen: set[str] = set()

    for name, app_id in running_apps:
        clean_id = (app_id or name or "").strip()
        if not clean_id:
            continue
        key = clean_id.lower()
        if key in seen:
            continue
        seen.add(key)
        display = (name or clean_id).strip()
        merged.append((display, clean_id, key not in exc_set))

    for exc in exceptions:
        clean_id = exc.strip()
        if not clean_id:
            continue
        key = clean_id.lower()
        if key in seen:
            continue
        seen.add(key)
        merged.append((clean_id, clean_id, False))

    total_pages = max(1, (len(merged) + per_page - 1) // per_page)
    clamped = max(0, min(page, total_pages - 1))
    start = clamped * per_page
    page_items = merged[start : start + per_page]
    has_prev = clamped > 0
    has_next = clamped + 1 < total_pages

    def _clean(s: str) -> str:
        return s.replace("|", " ").replace(";", " ").replace("\t", " ").replace("\n", " ")

    payload = ";".join(
        f"{_clean(name)}|{_clean(app_id)}|{1 if allowed else 0}"
        for name, app_id, allowed in page_items
    )
    return page_items, clamped, has_prev, has_next, payload


def find_audio_player(which_fn: Callable[[str], Optional[str]] = shutil.which) -> Optional[list[str]]:
    """Tizimdagi mavjud bloklamaydigan audio ijrochini aniqlaydi."""
    for cmd, args in (("pw-play", ["pw-play"]), ("paplay", ["paplay"]), ("aplay", ["aplay", "-q"])):
        if which_fn(cmd):
            return args
    return None


def cycle_focus(targets: Sequence[int], current: int, backwards: bool = False) -> int:
    """Fokus ro'yxati bo'ylab oldinga yoki orqaga aylanadi."""
    if not targets:
        return -1
    if current in targets:
        pos = targets.index(current)
        step = -1 if backwards else 1
        return targets[(pos + step) % len(targets)]
    return targets[-1] if backwards else targets[0]


# ---------------------------------------------------------------------------
# Audio ijrochi (bloklamaydigan)
# ---------------------------------------------------------------------------


class AudioPlayer:
    """Tanishtiruv ovozlarini (`intro.wav`, `tap.wav`) fon jarayonida chaladi."""

    def __init__(self, exe_path: Optional[str] = None) -> None:
        self._exe_path = exe_path
        self._player = find_audio_player()
        self._proc: Optional[subprocess.Popen[bytes]] = None

    def stop(self) -> None:
        proc = self._proc
        self._proc = None
        if proc is not None and proc.poll() is None:
            try:
                proc.terminate()
            except OSError:
                pass

    def play(self, filename: str, enabled: bool = True) -> None:
        self.stop()
        if not enabled or not self._player:
            return
        path = resolve_asset_path(filename, exe_path=self._exe_path)
        if not path:
            return
        try:
            self._proc = subprocess.Popen(
                self._player + [path],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
        except OSError:
            self._proc = None


# ---------------------------------------------------------------------------
# GTK3 runtime (faqat __main__ orqali ishga tushadi)
# ---------------------------------------------------------------------------


def _read_exact(stream: Any, size: int) -> Optional[bytes]:
    """Pipe'dan aniq `size` bayt o'qiydi."""
    chunks: list[bytes] = []
    remaining = size
    while remaining > 0:
        chunk = stream.read(remaining)
        if not chunk:
            return None
        chunks.append(chunk)
        remaining -= len(chunk)
    return b"".join(chunks)


def run_gtk_panel(exe_path: str) -> None:
    """GTK3 + AT-SPI panel yordamchisining asosiy ishchi sikli."""
    import cairo
    import gi

    gi.require_version("Gtk", "3.0")
    gi.require_version("Gdk", "3.0")
    from gi.repository import Gdk, GdkPixbuf, GLib, Gtk

    atspi_mod = None
    try:
        gi.require_version("Atspi", "2.0")
        from gi.repository import Atspi as _Atspi

        _Atspi.init()
        atspi_mod = _Atspi
    except Exception:
        atspi_mod = None

    channel = socket.socket(fileno=0)
    channel.setblocking(False)
    parent_pid = os.getppid()
    audio = AudioPlayer(exe_path=exe_path)

    state = default_state()
    focus_obj: Any = None
    active_app_name = ""
    running_apps: list[tuple[str, str]] = []

    # ------------------------------------------------------------------
    # IPC yuborish
    # ------------------------------------------------------------------
    def send(message: str) -> None:
        try:
            channel.send(message.encode("utf-8"))
        except (BlockingIOError, OSError):
            pass

    # ------------------------------------------------------------------
    # RGBA oyna va yumaloq qirqish yordamchilari
    # ------------------------------------------------------------------
    def enable_rgba(win: Any) -> None:
        screen = win.get_screen()
        visual = screen.get_rgba_visual() if screen else None
        if visual is not None:
            win.set_visual(visual)
        win.set_app_paintable(True)

    def rounded_rect_path(cr: Any, x: float, y: float, w: float, h: float, r: float) -> None:
        r = min(r, w / 2.0, h / 2.0)
        cr.new_sub_path()
        cr.arc(x + w - r, y + r, r, -math.pi / 2, 0)
        cr.arc(x + w - r, y + h - r, r, 0, math.pi / 2)
        cr.arc(x + r, y + h - r, r, math.pi / 2, math.pi)
        cr.arc(x + r, y + r, r, math.pi, 3 * math.pi / 2)
        cr.close_path()

    def attach_rounded_draw(win: Any, surface_getter: Callable[[], Any], radius: float = 12.0) -> None:
        def on_draw(widget: Any, cr: Any) -> bool:
            alloc = widget.get_allocation()
            w, h = alloc.width, alloc.height
            cr.set_operator(cairo.OPERATOR_SOURCE)
            cr.set_source_rgba(0, 0, 0, 0)
            cr.paint()
            cr.set_operator(cairo.OPERATOR_OVER)
            rounded_rect_path(cr, 0, 0, w, h, radius)
            cr.clip()
            surf = surface_getter()
            if surf is not None:
                cr.set_source_surface(surf, 0, 0)
                cr.paint()
            return True

        win.connect("draw", on_draw)

    def load_icon_pixbuf(icon_stem: str, size: Optional[int] = None) -> Optional[Any]:
        path = resolve_asset_path(f"{icon_stem}.png", exe_path=exe_path)
        if not path:
            return None
        try:
            if size is not None:
                return GdkPixbuf.Pixbuf.new_from_file_at_scale(path, size, size, True)
            return GdkPixbuf.Pixbuf.new_from_file(path)
        except Exception:
            return None

    def get_pointer_and_workarea() -> tuple[tuple[int, int], tuple[int, int, int, int]]:
        display = Gdk.Display.get_default()
        if display is None:
            return (0, 0), (0, 0, 1920, 1080)
        seat = display.get_default_seat()
        pointer = seat.get_pointer() if seat else None
        px, py = (0, 0)
        if pointer is not None:
            _, px, py = pointer.get_position()
        mon = display.get_monitor_at_point(px, py) or display.get_primary_monitor()
        if mon is None:
            return (px, py), (0, 0, 1920, 1080)
        wa = mon.get_workarea()
        return (px, py), (wa.x, wa.y, wa.width, wa.height)

    # ------------------------------------------------------------------
    # Bitta doimiy `--desktop-frames` jarayoni
    # ------------------------------------------------------------------
    frame_requests: dict[str, tuple[bytes, Callable[[int, int, bytes], None]]] = {}
    frame_tokens: dict[str, object] = {}
    frame_cond = threading.Condition()
    frame_priority = ("popup", "tray", "settings", "journey", "release-intro")

    def frame_worker() -> None:
        try:
            proc = subprocess.Popen(
                [exe_path, "--desktop-frames"],
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
            )
        except OSError:
            return
        with proc:
            assert proc.stdin is not None and proc.stdout is not None
            while True:
                with frame_cond:
                    frame_cond.wait_for(lambda: bool(frame_requests))
                    chosen = next((k for k in frame_priority if k in frame_requests), None)
                    if chosen is None:
                        chosen = next(iter(frame_requests))
                    cmd_bytes, callback = frame_requests.pop(chosen)
                try:
                    proc.stdin.write(cmd_bytes)
                    proc.stdin.flush()
                    header = proc.stdout.readline()
                    if not header:
                        return
                    parts = header.decode("ascii", errors="ignore").strip().split()
                    if len(parts) != 3:
                        return
                    w, h, length = int(parts[0]), int(parts[1]), int(parts[2])
                    payload = b""
                    if length > 0:
                        raw = _read_exact(proc.stdout, length)
                        if raw is None:
                            return
                        payload = raw
                    GLib.idle_add(callback, w, h, payload)
                except (OSError, ValueError):
                    return

    threading.Thread(target=frame_worker, daemon=True).start()

    def request_frame(
        kind: str,
        cmd: str,
        scale: int,
        on_surface: Callable[[Any, int, int], None],
    ) -> None:
        token = frame_tokens[kind] = object()

        def complete(w: int, h: int, data: bytes) -> bool:
            if frame_tokens.get(kind) is not token:
                return False
            if w <= 0 or h <= 0 or not data:
                on_surface(None, w, h)
                return False
            has_alpha = len(data) == w * h * 4
            if not has_alpha and len(data) != w * h * 3:
                return False
            stride = w * (4 if has_alpha else 3)
            pix = GdkPixbuf.Pixbuf.new_from_bytes(
                GLib.Bytes.new(data),
                GdkPixbuf.Colorspace.RGB,
                has_alpha,
                8,
                w,
                h,
                stride,
            )
            surf = Gdk.cairo_surface_create_from_pixbuf(pix, scale, None)
            on_surface(surf, w, h)
            return False

        with frame_cond:
            frame_requests[kind] = (cmd.encode("utf-8"), complete)
            frame_cond.notify()

    def send_release_intro() -> None:
        cmd = format_desktop_frame_cmd("release-intro")
        with frame_cond:
            frame_requests["release-intro"] = (cmd.encode("utf-8"), lambda _w, _h, _d: False)
            frame_cond.notify()

    # ------------------------------------------------------------------
    # AT-SPI yordamchilari
    # ------------------------------------------------------------------
    def get_app_name(obj: Any) -> str:
        if obj is None:
            return ""
        try:
            app = obj.get_application()
            if app is not None:
                name = app.get_name()
                if name:
                    return str(name)
        except Exception:
            pass
        return ""

    def inspect_focus(obj: Any) -> tuple[bool, bool, str]:
        if atspi_mod is None or obj is None:
            return False, False, ""
        try:
            role = obj.get_role()
            states = obj.get_state_set()
            is_password = role == atspi_mod.Role.PASSWORD_TEXT
            editable_roles = (
                atspi_mod.Role.TEXT,
                atspi_mod.Role.ENTRY,
                atspi_mod.Role.PARAGRAPH,
                atspi_mod.Role.PASSWORD_TEXT,
            )
            is_editable = role in editable_roles and all(
                states.contains(s)
                for s in (
                    atspi_mod.StateType.FOCUSED,
                    atspi_mod.StateType.EDITABLE,
                    atspi_mod.StateType.SHOWING,
                )
            )
            return is_editable, is_password, get_app_name(obj)
        except Exception:
            return False, False, ""

    def get_caret_rect(obj: Any) -> Optional[tuple[int, int, int, int]]:
        if atspi_mod is None or obj is None:
            return None
        display = Gdk.Display.get_default()
        if display is None or not display.__class__.__name__.startswith("X11"):
            return None
        try:
            text = obj.get_text_iface()
            if text is None:
                return None
            offset = text.get_caret_offset()
            if offset < 0:
                return None
            rect = text.get_character_extents(max(0, offset - 1), atspi_mod.CoordType.SCREEN)
            if not (0 < rect.height < 300):
                return None
            cx = rect.x + (rect.width if offset else 0)
            return (int(cx), int(rect.y), int(rect.width), int(rect.height))
        except Exception:
            return None

    def scan_running_apps() -> list[tuple[str, str]]:
        apps: list[tuple[str, str]] = []
        if atspi_mod is None:
            return apps
        try:
            desktop = atspi_mod.get_desktop(0)
            if desktop is None:
                return apps
            count = desktop.get_child_count()
            for i in range(count):
                child = desktop.get_child_at_index(i)
                if child is None:
                    continue
                name = (child.get_name() or "").strip()
                if not name or name.lower() in ("panel.py", "yangi-klaviyatura-linux"):
                    continue
                apps.append((name, name))
        except Exception:
            pass
        return apps

    # ------------------------------------------------------------------
    # 1. Tray ikonka va 306x266 borderless Slint Popover
    # ------------------------------------------------------------------
    tray_icon = Gtk.StatusIcon()
    tray_popover = Gtk.Window(type=Gtk.WindowType.TOPLEVEL)
    tray_popover.set_decorated(False)
    tray_popover.set_resizable(False)
    tray_popover.set_keep_above(True)
    tray_popover.set_skip_taskbar_hint(True)
    tray_popover.set_skip_pager_hint(True)
    tray_popover.set_type_hint(Gdk.WindowTypeHint.POPUP_MENU)
    tray_popover.set_size_request(TRAY_WIDTH, TRAY_HEIGHT)
    tray_popover.add_events(
        Gdk.EventMask.POINTER_MOTION_MASK
        | Gdk.EventMask.LEAVE_NOTIFY_MASK
        | Gdk.EventMask.BUTTON_RELEASE_MASK
        | Gdk.EventMask.KEY_PRESS_MASK
    )
    enable_rgba(tray_popover)

    tray_surface: list[Any] = [None]
    tray_hover = -1
    attach_rounded_draw(tray_popover, lambda: tray_surface[0], radius=12.0)

    def update_tray_icon() -> None:
        icon_stem, _label, tooltip = resolve_tray_state(state)
        pix = load_icon_pixbuf(icon_stem)
        if pix is not None:
            tray_icon.set_from_pixbuf(pix)
        else:
            tray_icon.set_from_icon_name(STOCK_ICON_FALLBACK.get(icon_stem, "input-keyboard"))
        tray_icon.set_tooltip_text(tooltip)

    def render_tray_popover() -> None:
        if not tray_popover.get_visible():
            return
        scale = min(4, max(1, tray_popover.get_scale_factor()))
        cmd = format_desktop_frame_cmd(
            "tray",
            flags=build_tray_flags(state),
            hover=tray_hover,
            scale=scale,
            app_name=active_app_name,
        )

        def on_surf(surf: Any, _w: int, _h: int) -> None:
            tray_surface[0] = surf
            tray_popover.queue_draw()

        request_frame("tray", cmd, scale, on_surf)

    def hide_tray_popover() -> None:
        nonlocal tray_hover
        tray_hover = -1
        tray_popover.hide()

    def activate_tray_row(idx: int) -> None:
        if not (0 <= idx < len(TRAY_ACTIONS)):
            return
        action, arg = TRAY_ACTIONS[idx]
        if action == "toggle":
            send(f"toggle {arg}")
        elif action == "settings":
            hide_tray_popover()
            open_settings()
        elif action == "quit":
            hide_tray_popover()
            send("quit")
            Gtk.main_quit()

    def toggle_tray_popover(*_args: Any) -> None:
        nonlocal tray_hover
        if tray_popover.get_visible():
            hide_tray_popover()
            return
        tray_hover = -1
        (px, py), (wx, wy, ww, wh) = get_pointer_and_workarea()
        x = max(wx, min(px - TRAY_WIDTH // 2, wx + ww - TRAY_WIDTH))
        if py - TRAY_HEIGHT - 8 >= wy:
            y = py - TRAY_HEIGHT - 8
        else:
            y = min(py + 8, wy + wh - TRAY_HEIGHT)
        tray_popover.move(int(x), int(max(wy, y)))
        tray_popover.show_all()
        tray_popover.present()
        render_tray_popover()

    def on_tray_motion(_widget: Any, event: Any) -> bool:
        nonlocal tray_hover
        nxt = hit_tray(event.x, event.y)
        if nxt != tray_hover:
            tray_hover = nxt
            render_tray_popover()
        return True

    def on_tray_leave(_widget: Any, _event: Any) -> bool:
        nonlocal tray_hover
        if tray_hover != -1:
            tray_hover = -1
            render_tray_popover()
        return True

    def on_tray_release(_widget: Any, event: Any) -> bool:
        if event.button != 1:
            return False
        idx = hit_tray(event.x, event.y)
        if idx >= 0:
            activate_tray_row(idx)
        return True

    def on_tray_key(_widget: Any, event: Any) -> bool:
        nonlocal tray_hover
        kv = event.keyval
        if kv == Gdk.KEY_Escape:
            hide_tray_popover()
            return True
        if kv in (Gdk.KEY_Up, Gdk.KEY_ISO_Left_Tab):
            tray_hover = cycle_focus([0, 1, 2, 3], tray_hover, backwards=True)
            render_tray_popover()
            return True
        if kv in (Gdk.KEY_Down, Gdk.KEY_Tab):
            backwards = bool(event.state & Gdk.ModifierType.SHIFT_MASK) and kv == Gdk.KEY_Tab
            tray_hover = cycle_focus([0, 1, 2, 3], tray_hover, backwards=backwards)
            render_tray_popover()
            return True
        if kv in (Gdk.KEY_Return, Gdk.KEY_KP_Enter, Gdk.KEY_space):
            if tray_hover >= 0:
                activate_tray_row(tray_hover)
            return True
        return False

    tray_popover.connect("focus-out-event", lambda *_: (hide_tray_popover(), False)[1])
    tray_popover.connect("motion-notify-event", on_tray_motion)
    tray_popover.connect("leave-notify-event", on_tray_leave)
    tray_popover.connect("button-release-event", on_tray_release)
    tray_popover.connect("key-press-event", on_tray_key)
    tray_icon.connect("activate", toggle_tray_popover)
    tray_icon.connect("popup-menu", toggle_tray_popover)

    # ------------------------------------------------------------------
    # 2. 5-bo'limli Sozlamalar oynasi (660x396)
    # ------------------------------------------------------------------
    settings_win = Gtk.Window(title="Yangi Klaviyatura · Sozlamalar")
    settings_win.set_resizable(False)
    settings_win.set_default_size(SETTINGS_WIDTH, SETTINGS_HEIGHT)
    settings_win.connect("delete-event", settings_win.hide_on_delete)

    settings_area = Gtk.EventBox()
    settings_area.set_size_request(SETTINGS_WIDTH, SETTINGS_HEIGHT)
    settings_area.add_events(
        Gdk.EventMask.POINTER_MOTION_MASK
        | Gdk.EventMask.LEAVE_NOTIFY_MASK
        | Gdk.EventMask.BUTTON_RELEASE_MASK
        | Gdk.EventMask.SCROLL_MASK
    )
    settings_img = Gtk.Image()
    settings_area.add(settings_img)
    settings_win.add(settings_area)

    settings_tab = 0
    settings_hover = -1
    apps_page = 0
    current_page_apps: list[tuple[str, str, bool]] = []

    def refresh_apps_list() -> None:
        nonlocal running_apps
        running_apps = scan_running_apps()

    def render_settings() -> None:
        nonlocal apps_page, current_page_apps
        if not settings_win.get_visible():
            return
        scale = min(4, max(1, settings_win.get_scale_factor()))
        page_items, apps_page, has_prev, has_next, app_payload = build_apps_page(
            running_apps, state.get("exceptions", []), apps_page
        )
        current_page_apps = page_items
        flags = build_settings_flags(state, has_prev=has_prev, has_next=has_next)
        cmd = format_desktop_frame_cmd(
            "settings",
            tab=settings_tab,
            flags=flags,
            hover=settings_hover,
            page=apps_page,
            scale=scale,
            fallback=state.get("fallback", ""),
            app_payload=app_payload if settings_tab == 2 else "",
        )

        def on_surf(surf: Any, _w: int, _h: int) -> None:
            if surf is not None:
                settings_img.set_from_surface(surf)

        request_frame("settings", cmd, scale, on_surf)

    def open_settings() -> None:
        if settings_tab == 2:
            refresh_apps_list()
        settings_win.show_all()
        settings_win.present()
        render_settings()

    def activate_settings_target(target: int) -> None:
        nonlocal settings_tab, settings_hover, apps_page
        if target < 0:
            return
        if 10 <= target <= 14:
            settings_tab = target - 10
            settings_hover = target
            if settings_tab == 2:
                refresh_apps_list()
            render_settings()
            return
        if settings_tab == 0 and 0 <= target < len(SETTINGS_TAB0_TOGGLES):
            send(f"toggle {SETTINGS_TAB0_TOGGLES[target]}")
        elif settings_tab == 1 and 0 <= target < len(SETTINGS_TAB1_TOGGLES):
            send(f"toggle {SETTINGS_TAB1_TOGGLES[target]}")
        elif settings_tab == 2:
            if target == 7:
                refresh_apps_list()
                render_settings()
            elif target == 8:
                apps_page = max(0, apps_page - 1)
                render_settings()
            elif target == 9:
                apps_page += 1
                render_settings()
            elif 0 <= target < len(current_page_apps):
                app_id = current_page_apps[target][1]
                send(f"exception {app_id}")
        elif settings_tab == 4 and target == 2:
            open_welcome()

    def on_settings_motion(_widget: Any, event: Any) -> bool:
        nonlocal settings_hover
        nxt = hit_settings(settings_tab, event.x, event.y, app_count=len(current_page_apps))
        if nxt != settings_hover:
            settings_hover = nxt
            render_settings()
        return True

    def on_settings_leave(_widget: Any, _event: Any) -> bool:
        nonlocal settings_hover
        if settings_hover != -1:
            settings_hover = -1
            render_settings()
        return True

    def on_settings_release(_widget: Any, event: Any) -> bool:
        if event.button != 1:
            return False
        target = hit_settings(settings_tab, event.x, event.y, app_count=len(current_page_apps))
        if target >= 0:
            activate_settings_target(target)
        return True

    def on_settings_scroll(_widget: Any, event: Any) -> bool:
        nonlocal apps_page
        if settings_tab != 2:
            return False
        if event.direction == Gdk.ScrollDirection.UP:
            apps_page = max(0, apps_page - 1)
            render_settings()
            return True
        if event.direction == Gdk.ScrollDirection.DOWN:
            apps_page += 1
            render_settings()
            return True
        return False

    def on_settings_key(_widget: Any, event: Any) -> bool:
        nonlocal settings_tab, settings_hover
        kv = event.keyval
        if kv == Gdk.KEY_Escape:
            settings_win.hide()
            return True
        if kv == Gdk.KEY_Left:
            settings_tab = (settings_tab - 1) % 5
            settings_hover = 10 + settings_tab
            if settings_tab == 2:
                refresh_apps_list()
            render_settings()
            return True
        if kv == Gdk.KEY_Right:
            settings_tab = (settings_tab + 1) % 5
            settings_hover = 10 + settings_tab
            if settings_tab == 2:
                refresh_apps_list()
            render_settings()
            return True
        if kv in (Gdk.KEY_Up, Gdk.KEY_Down, Gdk.KEY_Tab, Gdk.KEY_ISO_Left_Tab):
            targets = settings_focus_targets(settings_tab, app_count=len(current_page_apps))
            backwards = kv in (Gdk.KEY_Up, Gdk.KEY_ISO_Left_Tab) or (
                kv == Gdk.KEY_Tab and bool(event.state & Gdk.ModifierType.SHIFT_MASK)
            )
            settings_hover = cycle_focus(targets, settings_hover, backwards=backwards)
            render_settings()
            return True
        if kv in (Gdk.KEY_Return, Gdk.KEY_KP_Enter, Gdk.KEY_space):
            activate_settings_target(settings_hover)
            return True
        return False

    settings_area.connect("motion-notify-event", on_settings_motion)
    settings_area.connect("leave-notify-event", on_settings_leave)
    settings_area.connect("button-release-event", on_settings_release)
    settings_area.connect("scroll-event", on_settings_scroll)
    settings_win.connect("key-press-event", on_settings_key)
    settings_win.connect("show", lambda *_: render_settings())
    settings_win.connect("notify::scale-factor", lambda *_: render_settings())

    # ------------------------------------------------------------------
    # 3. Tanishtiruv / Welcome oynasi (800x520, 60 FPS, ovoz + sinov)
    # ------------------------------------------------------------------
    welcome_win: list[Any] = [None]
    welcome_redraw: list[Optional[Callable[[], None]]] = [None]

    def open_welcome() -> None:
        if welcome_win[0] is not None:
            welcome_win[0].present()
            return

        win = Gtk.Window(title="Birinçi söz")
        win.set_resizable(False)
        win.set_default_size(JOURNEY_WIDTH, JOURNEY_HEIGHT)
        welcome_win[0] = win

        fixed = Gtk.Fixed()
        win.add(fixed)

        area = Gtk.EventBox()
        area.set_size_request(JOURNEY_WIDTH, JOURNEY_HEIGHT)
        img = Gtk.Image()
        area.add(img)
        fixed.put(area, 0, 0)

        entry = Gtk.Entry()
        entry.set_size_request(452, 40)
        entry.set_no_show_all(True)
        css = Gtk.CssProvider()
        css.load_from_data(
            b"entry { background-color: #091a22; color: #fff6df; "
            b"border: 1px solid #54837c; border-radius: 10px; "
            b"padding: 4px 10px; font-size: 15px; caret-color: #aaf6d8; }"
        )
        entry.get_style_context().add_provider(css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
        fixed.put(entry, 174, 268)

        page_idx = 0
        last_toggle = -1
        began_us = GLib.get_monotonic_time()
        timer_id: list[Optional[int]] = [None]

        def stop_timer() -> None:
            if timer_id[0] is not None:
                GLib.source_remove(timer_id[0])
                timer_id[0] = None

        def is_still() -> bool:
            gtk_anim = True
            gtk_settings = Gtk.Settings.get_default()
            if gtk_settings is not None:
                gtk_anim = bool(gtk_settings.get_property("gtk-enable-animations"))
            return bool(state.get("still", False)) or not gtk_anim

        def draw_journey() -> None:
            if welcome_win[0] is not win:
                return
            duration = JOURNEY_DURATION_MS.get(page_idx, 0)
            if is_still() or duration <= 0:
                tick_ms = duration if duration > 0 else 2000
            else:
                tick_ms = min(duration, max(0, (GLib.get_monotonic_time() - began_us) // 1000))
            scale = min(4, max(1, win.get_scale_factor()))
            flags = build_journey_flags(state, still_override=is_still())
            cmd = format_desktop_frame_cmd(
                "journey",
                page=page_idx,
                phase=tick_ms,
                flags=flags,
                last_toggle=last_toggle,
                scale=scale,
            )

            def on_surf(surf: Any, _w: int, _h: int) -> None:
                if welcome_win[0] is win and surf is not None:
                    img.set_from_surface(surf)

            request_frame("journey", cmd, scale, on_surf)
            if duration > 0 and not is_still() and tick_ms < duration:
                if timer_id[0] is None:
                    timer_id[0] = GLib.timeout_add(JOURNEY_FRAME_MS, on_anim_tick)
            else:
                stop_timer()

        def on_anim_tick() -> bool:
            if welcome_win[0] is not win:
                timer_id[0] = None
                return False
            duration = JOURNEY_DURATION_MS.get(page_idx, 0)
            elapsed = (GLib.get_monotonic_time() - began_us) // 1000
            draw_journey()
            if is_still() or elapsed >= duration:
                timer_id[0] = None
                return False
            return True

        def go(target_page: int) -> None:
            nonlocal page_idx, began_us
            stop_timer()
            if target_page > 4:
                win.destroy()
                return
            page_idx = max(0, target_page)
            began_us = GLib.get_monotonic_time()
            entry.set_visible(page_idx == 2)
            if page_idx == 2:
                entry.grab_focus()
            if page_idx in (0, 4):
                audio.play("intro.wav", enabled=bool(state.get("sound", True)))
            draw_journey()

        def on_press(_widget: Any, event: Any) -> bool:
            nonlocal last_toggle
            if event.button != 1:
                return False
            hit = hit_journey(page_idx, event.x, event.y, old=bool(state.get("old", False)))
            if hit is None:
                return False
            action, value = hit
            if action == "sound":
                next_sound = not bool(state.get("sound", True))
                state["sound"] = next_sound
                send("toggle sound")
                if not next_sound:
                    audio.stop()
                else:
                    audio.play("tap.wav", enabled=True)
                draw_journey()
            elif action == "still":
                state["still"] = not bool(state.get("still", False))
                send("toggle still")
                audio.play("tap.wav", enabled=bool(state.get("sound", True)))
                go(page_idx)
            elif action == "next":
                audio.play("tap.wav", enabled=bool(state.get("sound", True)))
                go(page_idx + 1)
            elif action == "prev":
                audio.play("tap.wav", enabled=bool(state.get("sound", True)))
                go(max(0, page_idx - 1))
            elif action == "toggle":
                send(f"toggle {value}")
                audio.play("tap.wav", enabled=bool(state.get("sound", True)))
            elif action == "page3":
                last_toggle = int(value)
                send(f"toggle {PAGE3_TOGGLES[last_toggle]}")
                audio.play("tap.wav", enabled=bool(state.get("sound", True)))
                draw_journey()
            return True

        def on_key(_widget: Any, event: Any) -> bool:
            kv = event.keyval
            if kv == Gdk.KEY_Escape:
                win.destroy()
                return True
            if page_idx == 2 and entry.has_focus():
                return False
            if kv == Gdk.KEY_Right:
                go(page_idx + 1)
                return True
            if kv == Gdk.KEY_Left:
                go(max(0, page_idx - 1))
                return True
            if kv in (Gdk.KEY_Return, Gdk.KEY_KP_Enter) and page_idx != 2:
                go(page_idx + 1)
                return True
            return False

        def on_destroy(*_args: Any) -> None:
            stop_timer()
            audio.stop()
            entry.set_text("")
            frame_tokens.pop("journey", None)
            welcome_win[0] = None
            welcome_redraw[0] = None
            send("seen")
            send_release_intro()

        welcome_redraw[0] = draw_journey
        area.connect("button-press-event", on_press)
        win.connect("key-press-event", on_key)
        win.connect("destroy", on_destroy)
        win.show_all()
        go(0)

    # ------------------------------------------------------------------
    # 4. Mode OSD / HUD Pill (Cairo, click-through, 800ms fade)
    # ------------------------------------------------------------------
    osd_win = Gtk.Window(type=Gtk.WindowType.POPUP)
    osd_win.set_decorated(False)
    osd_win.set_accept_focus(False)
    osd_win.set_keep_above(True)
    osd_win.set_skip_taskbar_hint(True)
    osd_win.set_skip_pager_hint(True)
    enable_rgba(osd_win)

    osd_state: dict[str, Any] = {
        "kind": "active_new",
        "start": 0.0,
        "timer": None,
        "width": OSD_MIN_WIDTH,
        "pixbuf": None,
        "label": OSD_SPECS["active_new"][1],
    }

    def on_osd_draw(widget: Any, cr: Any) -> bool:
        elapsed = (time.monotonic() - osd_state["start"]) * 1000.0
        alpha = osd_alpha(elapsed)
        alloc = widget.get_allocation()
        w, h = alloc.width, alloc.height

        cr.set_operator(cairo.OPERATOR_SOURCE)
        cr.set_source_rgba(0, 0, 0, 0)
        cr.paint()
        cr.set_operator(cairo.OPERATOR_OVER)

        # #202830 @ 96%
        rounded_rect_path(cr, 0.5, 0.5, w - 1.0, h - 1.0, OSD_RADIUS)
        cr.set_source_rgba(0x20 / 255.0, 0x28 / 255.0, 0x30 / 255.0, 0.96 * alpha)
        cr.fill_preserve()

        # 1px white border @ 14%
        cr.set_line_width(1.0)
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.14 * alpha)
        cr.stroke()

        # 22x22 Design 1 icon
        pix = osd_state.get("pixbuf")
        if pix is not None:
            cr.save()
            Gdk.cairo_set_source_pixbuf(cr, pix, 11, 10)
            cr.paint_with_alpha(alpha)
            cr.restore()

        # 14px semibold white text
        cr.select_font_face("sans-serif", cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD)
        cr.set_font_size(14.0)
        ext = cr.text_extents(osd_state["label"])
        cr.set_source_rgba(1.0, 1.0, 1.0, alpha)
        cr.move_to(43.0, (h - ext.height) / 2.0 - ext.y_bearing)
        cr.show_text(osd_state["label"])
        return True

    osd_win.connect("draw", on_osd_draw)

    def hide_osd() -> None:
        if osd_state["timer"] is not None:
            GLib.source_remove(osd_state["timer"])
            osd_state["timer"] = None
        osd_win.hide()

    def on_osd_tick() -> bool:
        elapsed = (time.monotonic() - osd_state["start"]) * 1000.0
        if elapsed >= OSD_TOTAL_MS:
            osd_state["timer"] = None
            osd_win.hide()
            return False
        osd_win.queue_draw()
        return True

    def show_osd(kind: str) -> None:
        if not state.get("indicator", True) or kind not in OSD_SPECS:
            return
        hide_osd()
        icon_stem, label = OSD_SPECS[kind]
        osd_state["kind"] = kind
        osd_state["label"] = label
        osd_state["pixbuf"] = load_icon_pixbuf(icon_stem, size=22)
        osd_state["start"] = time.monotonic()

        # Matn kengligini taxminiy o'lchash (>= 135px)
        est_width = max(OSD_MIN_WIDTH, 43 + int(len(label) * 8.4) + 18)
        osd_state["width"] = est_width
        osd_win.set_size_request(est_width, OSD_HEIGHT)
        osd_win.resize(est_width, OSD_HEIGHT)

        pointer, workarea = get_pointer_and_workarea()
        caret = get_caret_rect(focus_obj)
        anchor = (caret[0], caret[1] + caret[3]) if caret is not None else pointer
        ox, oy = place_osd(anchor, workarea, est_width, OSD_HEIGHT)
        osd_win.move(ox, oy)
        osd_win.show_all()
        osd_win.input_shape_combine_region(cairo.Region())
        osd_win.queue_draw()
        osd_state["timer"] = GLib.timeout_add(OSD_TICK_MS, on_osd_tick)

    # ------------------------------------------------------------------
    # 5. Takliflar oynasi (vertikal yoki pastki-markaziy strip, 12px clip)
    # ------------------------------------------------------------------
    popup_win = Gtk.Window(type=Gtk.WindowType.POPUP)
    popup_win.set_decorated(False)
    popup_win.set_accept_focus(False)
    popup_win.set_keep_above(True)
    popup_win.set_skip_taskbar_hint(True)
    popup_win.set_skip_pager_hint(True)
    popup_win.add_events(Gdk.EventMask.BUTTON_PRESS_MASK)
    enable_rgba(popup_win)

    popup_surface: list[Any] = [None]
    popup_meta: dict[str, Any] = {"words": [], "strip": False, "rev": 0}
    attach_rounded_draw(popup_win, lambda: popup_surface[0], radius=12.0)

    def on_popup_click(_widget: Any, event: Any) -> bool:
        if event.button != 1:
            return False
        idx = hit_popup(event.x, event.y, len(popup_meta["words"]), bool(popup_meta["strip"]))
        if idx >= 0:
            send(f"accept {idx}")
        return True

    popup_win.connect("button-press-event", on_popup_click)

    def hide_popup() -> None:
        frame_tokens.pop("popup", None)
        popup_meta["words"] = []
        popup_win.hide()

    def show_popup(rev: int, selected: int, words: list[str]) -> None:
        if not words:
            hide_popup()
            return
        caret = get_caret_rect(focus_obj)
        _, workarea = get_pointer_and_workarea()
        px, py, strip, width, height = place_popup(caret, workarea, len(words))
        popup_meta["words"] = words
        popup_meta["strip"] = strip
        popup_meta["rev"] = rev

        scale = min(4, max(1, popup_win.get_scale_factor()))
        cmd = format_desktop_frame_cmd(
            "popup",
            selected=selected,
            strip=strip,
            scale=scale,
            words=words,
        )

        def on_surf(surf: Any, _w: int, _h: int) -> None:
            if popup_meta["rev"] != rev or not popup_meta["words"]:
                return
            popup_surface[0] = surf
            popup_win.set_size_request(width, height)
            popup_win.resize(width, height)
            popup_win.move(px, py)
            popup_win.show_all()
            popup_win.queue_draw()
            if popup_win.get_mapped():
                send(f"shown {rev}")

        request_frame("popup", cmd, scale, on_surf)

    # ------------------------------------------------------------------
    # AT-SPI fokus kuzatuvi va Daemon paketlarini qabul qilish
    # ------------------------------------------------------------------
    def on_focus_changed(event: Any, *_args: Any) -> None:
        nonlocal focus_obj, active_app_name
        if not event.detail1:
            return
        editable, password, app_id = inspect_focus(event.source)
        focus_obj = event.source if editable else None
        if app_id:
            active_app_name = app_id
        msg = f"focus {1 if editable else 0} {1 if password else 0}"
        if app_id:
            msg += f" {app_id}"
        send(msg)
        if not editable or password:
            hide_popup()

    if atspi_mod is not None:
        try:
            listener = atspi_mod.EventListener.new(on_focus_changed, None)
            listener.register("object:state-changed:focused")
        except Exception:
            pass

    def on_channel_ready(*_args: Any) -> bool:
        while True:
            try:
                raw = channel.recv(65536)
            except BlockingIOError:
                break
            except OSError:
                Gtk.main_quit()
                return False
            if not raw:
                break
            pkt = parse_packet(raw)
            if pkt is None:
                continue
            kind = pkt["t"]
            if kind == "state":
                state.update(pkt)
                update_tray_icon()
                render_tray_popover()
                render_settings()
                if welcome_redraw[0] is not None:
                    welcome_redraw[0]()
            elif kind == "popup":
                show_popup(pkt["rev"], pkt["selected"], pkt["words"])
            elif kind == "osd":
                show_osd(pkt["kind"])
            elif kind == "welcome":
                open_welcome()
            elif kind == "settings":
                open_settings()
            elif kind == "quit":
                audio.stop()
                Gtk.main_quit()
                return False
        return True

    def on_watchdog() -> bool:
        if os.getppid() != parent_pid:
            audio.stop()
            Gtk.main_quit()
            return False
        return True

    update_tray_icon()
    GLib.io_add_watch(0, GLib.IO_IN, on_channel_ready)
    GLib.timeout_add(200, on_watchdog)
    Gtk.main()


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.stderr.write("Foydalanish: panel.py <yangi-klaviyatura-linux-exe>\n")
        sys.exit(2)
    run_gtk_panel(sys.argv[1])
