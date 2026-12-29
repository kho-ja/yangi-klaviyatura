"""GTK tanlaydigan qator Slint chizgan qatorga mosligini tekshiradi."""
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "crates/daemon-linux/src"))
import panel


def render(proc, tab, scale, hover, width, height):
    cmd = panel.format_desktop_frame_cmd(
        "settings", tab=tab, scale=scale, hover=hover, app_payload="A|a;B|b;C|c"
    )
    proc.stdin.write(cmd.encode())
    proc.stdin.flush()
    w, h, size = map(int, proc.stdout.readline().split())
    assert (w, h, size) == (width * scale, height * scale, width * height * 4 * scale**2)
    frame = proc.stdout.read(size)
    assert len(frame) == size
    return frame


def check(binary):
    layout = subprocess.check_output([binary, "--settings-layout"], text=True)
    width, height, pages = json.loads(layout)
    assert [len(page) for page in pages] == [9, 8, 11, 5, 6]
    with subprocess.Popen(
        [binary, "--desktop-frames"], stdin=subprocess.PIPE, stdout=subprocess.PIPE
    ) as proc:
        for scale in (1, 2):
            for tab, items in enumerate(pages):
                base = render(proc, tab, scale, -1, width, height)
                for target, x, y, w, h in items:
                    assert panel.hit_settings(items, x + w / 2, y + h / 2) == target
                    hovered = render(proc, tab, scale, target, width, height)
                    # Matn va yumaloq burchaklardan chetda fon rangini tekshiramiz.
                    offset = ((y + h // 2) * scale * width * scale + (x + 6) * scale) * 4
                    assert base[offset:offset + 4] != hovered[offset:offset + 4], (
                        tab, target, x, y, scale
                    )
        proc.stdin.close()
        assert proc.wait(timeout=10) == 0
    print("39 controls matched at 1x and 2x")


if __name__ == "__main__":
    check(sys.argv[1])
