#!/usr/bin/env python3
"""Zero-dependency PNG snapshot generator for Linux UI surfaces.

Drives `yangi-klaviyatura-linux --desktop-frames` over stdin/stdout, writes
PNGs into `target/linux-ui-snapshots/`, and asserts that every rendered frame
has expected dimensions and non-blank pixels.
"""

from __future__ import annotations

import argparse
import os
import struct
import subprocess
import sys
import zlib
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_OUT_DIR = REPO_ROOT / "target" / "linux-ui-snapshots"


def _png_chunk(chunk_type: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)


def encode_png(width: int, height: int, pixels: bytes, channels: int) -> bytes:
    """Encode raw RGB888 (channels=3) or RGBA8888 (channels=4) bytes as PNG."""
    if channels == 4:
        color_type = 6  # RGBA
    elif channels == 3:
        color_type = 2  # RGB
    else:
        raise ValueError(f"Unsupported channel count: {channels}")

    stride = width * channels
    expected = stride * height
    if len(pixels) != expected:
        raise ValueError(f"Pixel buffer size {len(pixels)} != {expected}")

    raw_rows = bytearray()
    for y in range(height):
        raw_rows.append(0)  # Filter type 0 (None)
        start = y * stride
        raw_rows.extend(pixels[start : start + stride])

    ihdr = struct.pack(">IIBBBBB", width, height, 8, color_type, 0, 0, 0)
    idat = zlib.compress(bytes(raw_rows), level=6)
    return (
        b"\x89PNG\r\n\x1a\n"
        + _png_chunk(b"IHDR", ihdr)
        + _png_chunk(b"IDAT", idat)
        + _png_chunk(b"IEND", b"")
    )


def assert_non_blank(name: str, width: int, height: int, pixels: bytes, channels: int) -> None:
    """Verify the rendered frame is not empty, fully transparent, or solid uniform."""
    if width <= 0 or height <= 0:
        raise AssertionError(f"{name}: invalid dimensions {width}x{height}")

    step = max(1, (width * height) // 4000)
    unique_samples = set()
    has_visible = False
    for idx in range(0, width * height, step):
        off = idx * channels
        px = pixels[off : off + channels]
        unique_samples.add(px)
        if channels == 3 or px[3] > 0:
            has_visible = True
        if has_visible and len(unique_samples) >= 8:
            return

    if not has_visible:
        raise AssertionError(f"{name}: frame is completely transparent")
    if len(unique_samples) < 8:
        raise AssertionError(
            f"{name}: frame appears blank/uniform (only {len(unique_samples)} unique sampled colors)"
        )


def read_exact(stream, size: int) -> bytes:
    buf = bytearray()
    while len(buf) < size:
        chunk = stream.read(size - len(buf))
        if not chunk:
            raise EOFError(f"Unexpected EOF after {len(buf)}/{size} bytes")
        buf.extend(chunk)
    return bytes(buf)


def request_frame(
    proc: subprocess.Popen,
    command: str,
) -> tuple[int, int, bytes, int]:
    assert proc.stdin is not None and proc.stdout is not None
    proc.stdin.write((command + "\n").encode("utf-8"))
    proc.stdin.flush()

    header_raw = proc.stdout.readline()
    if not header_raw:
        stderr_out = ""
        if proc.stderr is not None:
            stderr_out = proc.stderr.read().decode("utf-8", errors="replace").strip()
        raise RuntimeError(
            f"No header returned for command {command!r}. stderr={stderr_out!r}"
        )

    parts = header_raw.decode("utf-8", errors="replace").strip().split()
    if len(parts) != 3:
        raise RuntimeError(
            f"Malformed frame header {header_raw!r} for command {command!r}"
        )
    width, height, length = int(parts[0]), int(parts[1]), int(parts[2])
    payload = read_exact(proc.stdout, length) if length > 0 else b""
    if width == 0 and height == 0 and length == 0:
        return 0, 0, b"", 4

    if length == width * height * 4:
        channels = 4
    elif length == width * height * 3:
        channels = 3
    else:
        raise AssertionError(
            f"Unexpected byte length {length} for {width}x{height} frame"
        )
    return width, height, payload, channels


def find_binary(explicit: str | None) -> Path:
    if explicit:
        path = Path(explicit)
        if not path.is_file():
            raise FileNotFoundError(f"Specified binary not found: {path}")
        return path

    candidates = [
        REPO_ROOT / "target" / "debug" / "yangi-klaviyatura-linux",
        REPO_ROOT / "target" / "release" / "yangi-klaviyatura-linux",
    ]
    for candidate in candidates:
        if candidate.is_file():
            return candidate

    print("Building yangi-klaviyatura-linux (debug)...", file=sys.stderr)
    subprocess.run(
        [
            "cargo",
            "build",
            "--manifest-path",
            str(REPO_ROOT / "Cargo.toml"),
            "-p",
            "yangi-klaviyatura-linux",
        ],
        check=True,
    )
    return REPO_ROOT / "target" / "debug" / "yangi-klaviyatura-linux"


def build_snapshot_specs(scale: int) -> list[tuple[str, str, tuple[int, int]]]:
    s = scale
    # Tray flags bits: 0:active, 1:old, 2:suggest, 3:excluded, 4:no_model, 5:no_dict, 6:error
    tray_active_flags = 1 | 4
    tray_off_flags = 4

    # Settings flags bits:
    # 0:active, 1:old, 2:suggest, 3:model, 4:indicator, 5:autostart, 6:auto_capitalize,
    # 7:no_model, 8:no_dict, 9:excluded, 10:has_prev, 11:has_next
    settings_flags = 1 | 4 | 8 | 16 | 32 | 64
    fallback = "Shift+X → ş, Shift+V → ç"
    apps = "Firefox|firefox|0;VS Code|code|1;Terminal|gnome-terminal|0"

    # Journey flags bits:
    # 0:active, 1:old, 2:suggest, 3:model, 4:sound_muted, 5:still, 6:indicator,
    # 7:no_model, 8:autostart, 9:no_dictionary
    journey_flags = 1 | 4 | 8 | 64 | 256

    words_5 = "\t".join(["özbek", "özbekiston", "özbekça", "özgar", "özgariş"])
    words_3 = "\t".join(["özbek", "özbekiston", "özbekça"])

    return [
        # Tray popover (306 x 266)
        ("tray-active.png", f"tray {tray_active_flags} -1 {s}", (306 * s, 266 * s)),
        ("tray-off.png", f"tray {tray_off_flags} -1 {s}", (306 * s, 266 * s)),
        ("tray-hover.png", f"tray {tray_active_flags} 2 {s}", (306 * s, 266 * s)),
        # 5-tab Settings (660 x 396)
        ("settings-0-umumiy.png", f"settings 0 {settings_flags} -1 0 {s}\t{fallback}\t", (660 * s, 396 * s)),
        ("settings-1-yozish.png", f"settings 1 {settings_flags} -1 0 {s}\t{fallback}\t", (660 * s, 396 * s)),
        ("settings-2-ilovalar.png", f"settings 2 {settings_flags} -1 0 {s}\t{fallback}\t{apps}", (660 * s, 396 * s)),
        ("settings-3-maxfiylik.png", f"settings 3 {settings_flags} -1 0 {s}\t{fallback}\t", (660 * s, 396 * s)),
        ("settings-4-haqida.png", f"settings 4 {settings_flags} -1 0 {s}\t{fallback}\t", (660 * s, 396 * s)),
        # Welcome / Journey pages 0..4 (800 x 520)
        ("welcome-0.png", f"journey 0 1.0 {journey_flags} -1 {s}", (800 * s, 520 * s)),
        ("welcome-1.png", f"journey 1 1.0 {journey_flags} -1 {s}", (800 * s, 520 * s)),
        ("welcome-2.png", f"journey 2 1.0 {journey_flags} -1 {s}", (800 * s, 520 * s)),
        ("welcome-3.png", f"journey 3 1.0 {journey_flags} 0 {s}", (800 * s, 520 * s)),
        ("welcome-4.png", f"journey 4 1.0 {journey_flags} -1 {s}", (800 * s, 520 * s)),
        # Suggestion popups
        ("popup-vertical-tab.png", f"popup -1 0 {s} {words_5}", (282 * s, (10 + 38 * 5) * s)),
        ("popup-vertical-enter.png", f"popup 1 0 {s} {words_5}", (282 * s, (10 + 38 * 5) * s)),
        ("popup-strip.png", f"popup -1 1 {s} {words_3}", ((10 + 180 * 3) * s, 48 * s)),
    ]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Render Linux UI snapshots via `yangi-klaviyatura-linux --desktop-frames`."
    )
    parser.add_argument("--bin", dest="binary", help="Path to yangi-klaviyatura-linux binary")
    parser.add_argument(
        "--out",
        default=str(DEFAULT_OUT_DIR),
        help=f"Output directory for PNG snapshots (default: {DEFAULT_OUT_DIR})",
    )
    parser.add_argument("--scale", type=int, default=1, choices=(1, 2), help="UI scale factor (1 or 2)")
    args = parser.parse_args(argv)

    binary = find_binary(args.binary)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    specs = build_snapshot_specs(args.scale)

    proc = subprocess.Popen(
        [str(binary), "--desktop-frames"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )

    try:
        for filename, command, (exp_w, exp_h) in specs:
            width, height, pixels, channels = request_frame(proc, command)
            if (width, height) != (exp_w, exp_h):
                raise AssertionError(
                    f"{filename}: expected {exp_w}x{exp_h}, got {width}x{height}"
                )
            assert_non_blank(filename, width, height, pixels, channels)
            png_bytes = encode_png(width, height, pixels, channels)
            dest = out_dir / filename
            dest.write_bytes(png_bytes)
            print(f"  OK  {filename:<26} {width}x{height} ({len(png_bytes):>6} B)")

        # Release cached intro wave buffer cleanly before exit
        try:
            request_frame(proc, "release-intro")
        except Exception:
            pass
    finally:
        if proc.stdin is not None and not proc.stdin.closed:
            proc.stdin.close()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()

    if proc.returncode not in (0, None):
        stderr_out = proc.stderr.read().decode("utf-8", errors="replace").strip() if proc.stderr else ""
        raise RuntimeError(f"--desktop-frames exited with code {proc.returncode}: {stderr_out}")

    print(f"\nRendered {len(specs)} Linux UI snapshots into: {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
