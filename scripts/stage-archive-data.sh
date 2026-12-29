#!/usr/bin/env bash
# Both standalone installers need complete data without a local Cargo toolchain.
set -euo pipefail
source_dir="${1:?missing data directory}"
stage="${2:?missing staging directory}"
version="${3:?missing release version}"
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$stage/data"
model=model.bin
if [ ! -f "$source_dir/$model" ]; then model=model.ykmm; fi
python3 - "$source_dir" "$stage/data" "$model" <<'PYTHON'
import os, shutil, sys, tempfile
from pathlib import Path
src, dst = map(Path, sys.argv[1:3])
for name in (sys.argv[3], "lexicon.bin", "english_reject.txt", "uz_UZ.aff"):
    with tempfile.NamedTemporaryFile(dir=dst, delete=False) as tmp:
        path = Path(tmp.name)
        try:
            with (src / name).open("rb") as source:
                shutil.copyfileobj(source, tmp)
            tmp.flush()
            os.fchmod(tmp.fileno(), 0o644)
            os.fsync(tmp.fileno())
            os.replace(path, dst / name)
        finally:
            path.unlink(missing_ok=True)
PYTHON
if [ "$model" = model.ykmm ]; then
    rm -f "$stage/data/model.bin"
else
    rm -f "$stage/data/model.ykmm"
fi
cargo run --locked --release --manifest-path "$root/Cargo.toml" -p yangi-klaviyatura-engine --bin build_suggestions -- "$stage/data"
test -s "$stage/data/suggestions.bin"
printf '%s\n' "$version" > "$stage/VERSION"
