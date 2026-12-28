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
                      7. UI PNG snapshot generation + pixel verification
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
    cargo build --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-linux

    local out1 out2
    out1="$("$bin" --simulate "g ' i s h t Space")"
    echo "  simulate[new]: $out1"
    if [[ "$out1" != *"ğ"* && "$out1" != *"Ğ"* ]]; then
        echo "Expected converted 'ğ' in --simulate output for g'isht" >&2
        return 1
    fi

    out2="$("$bin" --simulate "Ctrl+Alt+L o ' z b e k Space")"
    echo "  simulate[old]: $out2"
    if [[ "$out2" == *"ö"* ]]; then
        echo "Expected old-script passthrough (no 'ö') after Ctrl+Alt+L" >&2
        return 1
    fi

    local out3
    out3="$("$bin" --simulate "Ctrl+Alt+Y o ' z b e k Space")"
    echo "  simulate[off]: $out3"
    if [[ "$out3" == *"ö"* ]]; then
        echo "Expected disabled passthrough (no 'ö') after Ctrl+Alt+Y" >&2
        return 1
    fi
}

run_snapshots() {
    local bin="$REPO_ROOT/target/debug/yangi-klaviyatura-linux"
    cargo build --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-linux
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
    docker build -t "$image" - <<'DOCKERFILE'
FROM rust:1-bookworm

RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    python3 \
    python3-gi \
    python3-gi-cairo \
    gir1.2-gtk-3.0 \
    gir1.2-atspi-2.0 \
    at-spi2-core \
    xvfb \
    dbus-x11 \
    pkg-config \
    libclang-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace
DOCKERFILE

    step_header "Running Linux target_os=\"linux\" cargo test + GTK3 xvfb-run smoke test"
    docker run --rm \
        -v "$REPO_ROOT:/workspace:ro" \
        -e CARGO_TARGET_DIR=/tmp/yk-linux-target \
        "$image" \
        bash -euo pipefail -c '
            echo "--- 1. cargo test (target_os = linux) ---"
            cargo test --manifest-path /workspace/Cargo.toml -p yk-desktop-ui -p yangi-klaviyatura-linux

            echo "--- 2. panel.py unit tests ---"
            python3 -m unittest discover -s /workspace/crates/daemon-linux/tests -v

            echo "--- 3. GTK3 + xvfb-run smoke test for panel.py ---"
            xvfb-run -a dbus-run-session -- python3 - <<'"'"'PY'"'"'
import json
import os
import socket
import subprocess
import tempfile
import time

with tempfile.TemporaryDirectory() as tmp:
    daemon_sock_path = os.path.join(tmp, "daemon.sock")
    panel_sock_path = os.path.join(tmp, "panel.sock")

    srv = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    srv.bind(daemon_sock_path)
    srv.settimeout(5.0)

    bin_path = "/tmp/yk-linux-target/debug/yangi-klaviyatura-linux"
    proc = subprocess.Popen(
        ["python3", "/workspace/crates/daemon-linux/src/panel.py", panel_sock_path, daemon_sock_path, bin_path],
        env={**os.environ, "YANGI_KLAVIYATURA_ASSETS": "/workspace/crates/daemon-linux/assets"},
    )
    try:
        # Wait briefly for panel.py to bind its UnixDatagram socket
        deadline = time.time() + 10.0
        while not os.path.exists(panel_sock_path) and time.time() < deadline:
            if proc.poll() is not None:
                raise RuntimeError(f"panel.py exited early with code {proc.returncode}")
            time.sleep(0.1)
        if not os.path.exists(panel_sock_path):
            raise RuntimeError("panel.py did not create its UnixDatagram socket in time")

        def send(obj):
            srv.sendto(json.dumps(obj).encode("utf-8"), panel_sock_path)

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
            "version": "0.2.0",
            "fallback": "Shift+X -> ş",
            "exceptions": [],
        })
        time.sleep(0.25)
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
        srv.close()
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
    python3 -m py_compile "$REPO_ROOT/crates/daemon-linux/src/panel.py" "$REPO_ROOT/scripts/render-linux-snapshots.py"

if [ -d "$REPO_ROOT/crates/daemon-linux/tests" ]; then
    run_step "Python unit tests (crates/daemon-linux/tests)" \
        python3 -m unittest discover -s "$REPO_ROOT/crates/daemon-linux/tests" -v
else
    echo "${C_YELLOW}SKIP${C_RESET}: crates/daemon-linux/tests directory not found"
    SKIP_COUNT=$((SKIP_COUNT + 1))
fi

run_step "Bash syntax check (Linux scripts)" \
    bash -n \
        "$REPO_ROOT/scripts/install-linux.sh" \
        "$REPO_ROOT/scripts/uninstall-linux.sh" \
        "$REPO_ROOT/scripts/package-linux-deb.sh" \
        "$REPO_ROOT/scripts/get.sh" \
        "$REPO_ROOT/scripts/test-linux.sh"

run_step "E2E keystream simulation (--simulate)" run_simulate_checks

run_step "Linux UI PNG snapshots & pixel verification" run_snapshots

print_summary
