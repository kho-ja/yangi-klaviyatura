"""Mahalliy Desktop paketini örnatmasdan tekşiriş. Faqat özimiz yiğgan paket uçun."""
from pathlib import Path
from tempfile import TemporaryDirectory
import hashlib
import os
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
EXE = "yangi-klaviyatura-windows.exe"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(installer, unpacker):
    expected = {EXE: ROOT / "target/release" / EXE}
    for name in ("model.ykmm", "lexicon.bin", "suggestions.bin", "uz_UZ.aff", "english_reject.txt"):
        expected["data/" + name] = ROOT / "target/desktop/data" / name
    env = os.environ.copy()
    env.pop("YANGI_KLAVIYATURA_DATA", None)
    with TemporaryDirectory() as folder:
        subprocess.run([unpacker, "-x", "-y", "-d" + folder, installer],
                       check=True, timeout=60, cwd=folder)
        app = Path(folder) / "{app}"
        for name, source in expected.items():
            if digest(app / name) != digest(source):
                raise ValueError(name)
        cases = 0
        for line in (ROOT / "crates/engine/data/eval-quality.tsv").read_text(encoding="utf8").splitlines():
            if not line.strip() or line.lstrip().startswith("#"):
                continue
            raw, wanted = line.split("\t", 1)
            if wanted.strip() == "?":
                continue
            result = subprocess.run([app / EXE, "--selftest", raw], cwd=folder, env=env,
                                    capture_output=True, check=True, encoding="utf8", timeout=10)
            lines = result.stdout.splitlines()
            if "model: yuklangan" not in lines or "natija : " + wanted not in lines:
                raise ValueError((raw, wanted, lines))
            if not any(str(app / "data" / "lexicon.bin") in s for s in lines):
                raise ValueError("Paket luğati topilmadi")
            cases += 1
        if not cases:
            raise ValueError("Sinovlar topilmadi")
        print(f"{len(expected)} fayl, {cases} ta sinov muvaffaqiyatli. SHA-256 {digest(installer)}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("python scripts/verify-desktop.py SETUP.exe innounp.exe")
    verify(*(Path(arg).resolve(strict=True) for arg in sys.argv[1:]))
