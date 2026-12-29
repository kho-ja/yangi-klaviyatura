"""Teg, paket va dastur oynasida bir xil versiya ko‘rinishi uchun tekshiruv."""
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
packages = ["daemon-common", "desktop-ui", "daemon-linux", "daemon-macos", "daemon-windows"]
versions = {}
for name in packages:
    manifest = root / "crates" / name / "Cargo.toml"
    version = re.search(r'^version = "([^"]+)"', manifest.read_text(encoding="utf-8"), re.M)
    if not version:
        sys.exit(f"Missing version in {manifest}")
    versions[name] = version[1]
expected = sys.argv[1].removeprefix("v") if len(sys.argv) > 1 else versions["desktop-ui"]
if not re.fullmatch(r"[0-9]+[.][0-9]+[.][0-9]+", expected):
    sys.exit(f"Invalid release version {expected!r}")
for path, pattern in [
    *((f"scripts/{action}.sh", r'^DEFAULT_VERSION="([^"]+)"') for action in
      ("install-macos", "install-linux", "package-linux-deb", "package-macos-pkg")),
    ("scripts/package-windows-release.ps1", r"\$Version = '([^']+)'"),
    ("installer/windows/yangi-klaviyatura.iss", r'#define MyAppVersion "([^"]+)"'),
]:
    match = re.search(pattern, (root / path).read_text(encoding="utf-8-sig"), re.M)
    versions[path] = match[1] if match else None
if any(value != expected for value in versions.values()):
    sys.exit(f"Expected {expected}, found {versions}")
print(expected)
