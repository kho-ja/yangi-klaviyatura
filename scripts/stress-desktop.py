"""Desktop oynalarini fokus va haqiqiy klaviaturasiz chegaralangan vaqtda sinash."""
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]


def stress(binary):
    binary = Path(binary).resolve(strict=True)
    deadline = time.monotonic() + 30
    tests = [
        "panel::tests::selection_moves_at_desktop_scales",
        "preferences::tests::actions_match_visible_rows",
        "desktop_settings::tests::journey_settings_roundtrip",
        "caret::protected_edit_styles",
        "popup::scrolling_rows",
    ]
    for cycle in range(12):
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("30 soniya tugadi")
        result = subprocess.run(
            [binary, "--exact", *tests, "--test-threads=1"],
            cwd=ROOT, capture_output=True, encoding="utf8",
            timeout=min(remaining, 10),
        )
        if result.returncode or f"test result: ok. {len(tests)} passed;" not in result.stdout:
            raise RuntimeError(result.stdout + result.stderr)
    print(f"{cycle + 1} × {len(tests)} test, {time.monotonic() - deadline + 30:.2f} s")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("python scripts/stress-desktop.py <cargo test main.exe>")
    stress(sys.argv[1])
