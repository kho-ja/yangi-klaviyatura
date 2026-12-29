#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

if [ -t 1 ]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_GREEN=$'\033[32m'
    C_RED=$'\033[31m'
    C_YELLOW=$'\033[33m'
    C_CYAN=$'\033[36m'
else
    C_RESET=""
    C_BOLD=""
    C_GREEN=""
    C_RED=""
    C_YELLOW=""
    C_CYAN=""
fi

usage() {
    cat <<'EOF'
Usage: ./scripts/test-linux.sh [OPTIONS]

One-command Linux test & verification harness (works on both macOS and Linux).

Options:
  (no flags)        Run full local suite:
                      1. cargo test -p yk-desktop-ui -p yangi-klaviyatura-linux
                      2. cargo clippy -p yk-desktop-ui -p yangi-klaviyatura-linux --all-targets -- -D warnings
                      3. python3 -m py_compile (panel.py + render-linux-snapshots.py)
                      4. python3 -m unittest discover -s crates/daemon-linux/tests -v
                      5. bash -n on all Linux scripts
                      6. --simulate E2E keystream checks
                      7. Settings hit areas at 1x and 2x
                      8. UI PNG snapshot generation + pixel verification
  --snapshots-only  Quickly build & regenerate UI PNG snapshots in target/linux-ui-snapshots/
  --docker          Run full Linux target_os="linux" build, cargo test, and GTK3/xvfb-run
                    smoke test of panel.py inside an Ubuntu/Rust Docker container
  -h, --help        Show this help message
EOF
}

MODE="default"
while [ $# -gt 0 ]; do
    case "$1" in
        --snapshots-only)
            MODE="snapshots-only"
            ;;
        --docker)
            MODE="docker"
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
    shift
done

PASS_COUNT=0
FAIL_COUNT=0
SKIP_COUNT=0
START_TS="$(date +%s)"

step_header() {
    echo ""
    echo "${C_CYAN}${C_BOLD}==> $1${C_RESET}"
}

run_step() {
    local title="$1"
    shift
    step_header "$title"
    if "$@"; then
        echo "${C_GREEN}PASS${C_RESET}: $title"
        PASS_COUNT=$((PASS_COUNT + 1))
    else
        echo "${C_RED}FAIL${C_RESET}: $title" >&2
        FAIL_COUNT=$((FAIL_COUNT + 1))
    fi
}

print_summary() {
    local end_ts elapsed
    end_ts="$(date +%s)"
    elapsed=$((end_ts - START_TS))
    echo ""
    echo "${C_BOLD}========================================${C_RESET}"
    echo "${C_BOLD}Linux Test Summary (${elapsed}s)${C_RESET}"
    echo "  ${C_GREEN}PASS${C_RESET}: $PASS_COUNT"
    echo "  ${C_RED}FAIL${C_RESET}: $FAIL_COUNT"
    if [ "$SKIP_COUNT" -gt 0 ]; then
        echo "  ${C_YELLOW}SKIP${C_RESET}: $SKIP_COUNT"
    fi
    echo "${C_BOLD}========================================${C_RESET}"
    [ "$FAIL_COUNT" -eq 0 ]
}

run_simulate_checks() {
    local bin="$REPO_ROOT/target/debug/yangi-klaviyatura-linux"
    cargo build --locked --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-linux || return 1

    local out1 out2
    out1="$("$bin" --simulate "g ' i s h t Space")" || return 1
    echo "  simulate[new]: $out1"
    if [[ "$out1" != *"ğ"* && "$out1" != *"Ğ"* ]]; then
        echo "Expected converted 'ğ' in --simulate output for g'isht" >&2
        return 1
    fi

    out2="$("$bin" --simulate "Ctrl+Alt+L o ' z b e k Space")" || return 1
    echo "  simulate[old]: $out2"
    if [[ "${out2%%$'\n'*}" != "matn: o'zbek " || "$out2" != *"active=true old=true"* ]]; then
        echo "Expected old-script passthrough (no 'ö') after Ctrl+Alt+L" >&2
        return 1
    fi

    local out3
    out3="$("$bin" --simulate "Ctrl+Alt+Y o ' z b e k Space")" || return 1
    echo "  simulate[off]: $out3"
    if [[ "${out3%%$'\n'*}" != "matn: o'zbek " || "$out3" != *"active=false"* ]]; then
        echo "Expected disabled passthrough (no 'ö') after Ctrl+Alt+Y" >&2
        return 1
    fi
}

check_shell_scripts() {
    local script
    for script in "$SCRIPT_DIR"/*linux*.sh "$SCRIPT_DIR/get.sh"; do
        bash -n "$script" || return 1
    done
}

run_snapshots() {
    local bin="$REPO_ROOT/target/debug/yangi-klaviyatura-linux"
    cargo build --locked --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-linux || return 1
    python3 "$REPO_ROOT/scripts/render-linux-snapshots.py" --bin "$bin"
}

run_docker_suite() {
    if ! command -v docker >/dev/null 2>&1; then
        echo "${C_YELLOW}Docker CLI is not installed.${C_RESET}" >&2
        echo "Install Docker Desktop, OrbStack, or Colima (macOS), or docker.io (Linux) and re-run with --docker." >&2
        exit 1
    fi

    if ! docker info >/dev/null 2>&1; then
        echo "${C_YELLOW}Docker daemon is not running.${C_RESET}" >&2
        echo "Start Docker first:" >&2
        echo "  - macOS: open -a Docker   (or: orb start / colima start)" >&2
        echo "  - Linux: sudo systemctl start docker" >&2
        exit 1
    fi

    local image="yangi-klaviyatura-linux-test:latest"
    step_header "Building Linux test Docker image ($image)"
    docker build -t "$image" - <<'DOCKERFILE' || return 1
FROM rust:1-bookworm

RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    python3 \
    python3-gi \
    python3-gi-cairo \
    gir1.2-gtk-3.0 \
    gir1.2-atspi-2.0 \
    at-spi2-core \
    xvfb xauth libfontconfig1-dev \
    dbus-x11 \
    pkg-config \
    libclang-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace
DOCKERFILE

    step_header "Running Linux target_os=\"linux\" cargo test + GTK3 xvfb-run smoke test"
    docker run --rm --cpus=2 --memory=3g -e CARGO_BUILD_JOBS=2 -e CARGO_PROFILE_DEV_DEBUG=0 \
        -v "$REPO_ROOT:/workspace:ro" \
        -e CARGO_TARGET_DIR=/tmp/yk-linux-target \
        "$image" \
        bash -euo pipefail -c '
            echo "--- 1. cargo test (target_os = linux) ---"
            cargo test --manifest-path /workspace/Cargo.toml -p yk-desktop-ui -p yangi-klaviyatura-linux

            cargo build --locked -p yangi-klaviyatura-linux
            echo "--- 2. panel.py unit tests ---"
            python3 -m unittest discover -s /workspace/crates/daemon-linux/tests -v

            python3 scripts/check-settings-layout.py "$CARGO_TARGET_DIR/debug/yangi-klaviyatura-linux"
            echo "--- 3. GTK3 + xvfb-run smoke test for panel.py ---"
            xvfb-run -a dbus-run-session -- python3 - <<'"'"'PY'"'"'
import json
import os
import socket
import subprocess
import time

bin_path = "/tmp/yk-linux-target/debug/yangi-klaviyatura-linux"
layout = subprocess.check_output([bin_path, "--settings-layout"], text=True).strip()
srv, child = socket.socketpair(socket.AF_UNIX, socket.SOCK_DGRAM)
with srv, child:
    proc = subprocess.Popen(
        ["python3", "/workspace/crates/daemon-linux/src/panel.py", bin_path, layout],
        stdin=child,
        env={**os.environ, "YANGI_KLAVIYATURA_ASSETS": "/workspace/crates/daemon-linux/assets"},
    )
    child.close()
    try:
        def send(obj):
            srv.send(json.dumps(obj).encode("utf-8"))

        send({
            "t": "state",
            "active": True,
            "old": False,
            "suggest": True,
            "model": True,
            "indicator": True,
            "sound": False,
            "still": False,
            "autostart": False,
            "auto_capitalize": True,
            "excluded": False,
            "has_model": True,
            "has_dict": True,
            "error": False,
            "version": "0.6.0",
            "fallback": "Shift+X -> ş",
            "exceptions": [],
        })
        send({"t": "settings"})
        time.sleep(0.8)
        send({"t": "popup", "rev": 1, "selected": -1, "words": ["özbek", "özbekiston"]})
        time.sleep(0.25)
        send({"t": "osd", "kind": "active_new"})
        time.sleep(0.25)
        send({"t": "popup", "rev": 2, "selected": -1, "words": []})
        time.sleep(0.15)
        send({"t": "quit"})
        rc = proc.wait(timeout=8)
        if rc != 0:
            raise RuntimeError(f"panel.py exited with non-zero code {rc}")
        print("GTK3 xvfb-run smoke test PASSED!")
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
PY
        '
}

if [ "$MODE" = "snapshots-only" ]; then
    run_step "Render Linux UI PNG snapshots" run_snapshots
    print_summary
    exit $?
fi

if [ "$MODE" = "docker" ]; then
    run_step "Docker Linux build, cargo test & GTK3 xvfb-run smoke test" run_docker_suite
    print_summary
    exit $?
fi

# Default mode
run_step "Cargo unit tests (yk-desktop-ui + yangi-klaviyatura-linux)" \
    cargo test --manifest-path "$REPO_ROOT/Cargo.toml" -p yk-desktop-ui -p yangi-klaviyatura-linux

run_step "Cargo clippy (-D warnings)" \
    cargo clippy --manifest-path "$REPO_ROOT/Cargo.toml" -p yk-desktop-ui -p yangi-klaviyatura-linux --all-targets -- -D warnings

run_step "Python syntax check (panel.py + render-linux-snapshots.py)" \
    python3 -m py_compile "$REPO_ROOT/crates/daemon-linux/src/panel.py" "$REPO_ROOT/scripts/render-linux-snapshots.py" "$REPO_ROOT/scripts/linux-vnc-demo.py"

if [ -d "$REPO_ROOT/crates/daemon-linux/tests" ]; then
    run_step "Python unit tests (crates/daemon-linux/tests)" \
        python3 -m unittest discover -s "$REPO_ROOT/crates/daemon-linux/tests" -v
else
    echo "${C_YELLOW}SKIP${C_RESET}: crates/daemon-linux/tests directory not found"
    SKIP_COUNT=$((SKIP_COUNT + 1))
fi

run_step "Bash syntax check (Linux scripts)" check_shell_scripts

run_step "E2E keystream simulation (--simulate)" run_simulate_checks

run_step "Settings hit areas and rendered pixels" python3 "$REPO_ROOT/scripts/check-settings-layout.py" "$REPO_ROOT/target/debug/yangi-klaviyatura-linux"
run_step "Linux UI PNG snapshots & pixel verification" run_snapshots

print_summary
