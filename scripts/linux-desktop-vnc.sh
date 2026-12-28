#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
IMAGE="yangi-klaviyatura-linux-vnc:latest"
CONTAINER="yk-linux-vnc"
PORT="${YK_VNC_PORT:-6080}"

if ! command -v docker >/dev/null 2>&1; then
    echo "Docker CLI not found. Install Docker Desktop or OrbStack first." >&2
    exit 1
fi

if ! docker info >/dev/null 2>&1; then
    echo "Waiting for Docker daemon..."
    for _ in $(seq 1 30); do
        if docker info >/dev/null 2>&1; then
            break
        fi
        sleep 1
    done
fi

if ! docker info >/dev/null 2>&1; then
    echo "Docker daemon is not running. Open Docker Desktop and re-run." >&2
    exit 1
fi

if [ "${1:-}" = "--stop" ]; then
    docker rm -f "$CONTAINER" >/dev/null 2>&1 || true
    echo "Stopped $CONTAINER."
    exit 0
fi

echo "==> Building Linux noVNC desktop image ($IMAGE)..."
docker build -t "$IMAGE" - <<'DOCKERFILE'
FROM rust:1-bookworm

RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    xvfb \
    openbox \
    tint2 \
    x11vnc \
    novnc \
    websockify \
    dbus-x11 \
    at-spi2-core \
    python3 \
    python3-gi \
    python3-gi-cairo \
    gir1.2-gtk-3.0 \
    gir1.2-atspi-2.0 \
    fonts-dejavu-core \
    fonts-noto-core \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

ENV DISPLAY=:1
ENV CARGO_TARGET_DIR=/workspace/target/linux-docker
WORKDIR /workspace
DOCKERFILE

docker rm -f "$CONTAINER" >/dev/null 2>&1 || true

echo "==> Starting Linux desktop container on http://localhost:${PORT}/vnc.html?autoconnect=1&resize=scale ..."
docker run -d --rm \
    --name "$CONTAINER" \
    -p "${PORT}:6080" \
    -v "$REPO_ROOT:/workspace" \
    -v yk-linux-cargo-cache:/usr/local/cargo/registry \
    "$IMAGE" \
    bash -lc '
        set -e
        if [ ! -x /workspace/target/linux-docker/debug/yangi-klaviyatura-linux ] || [ "${YK_REBUILD:-0}" = "1" ]; then
            echo "==> Building yangi-klaviyatura-linux (target_os=linux)..."
            cargo build -p yangi-klaviyatura-linux
        fi
        Xvfb :1 -screen 0 1280x800x24 &
        sleep 1
        eval "$(dbus-launch --sh-syntax)"
        /usr/libexec/at-spi-bus-launcher --launch-immediately >/dev/null 2>&1 &
        openbox &
        tint2 &
        x11vnc -display :1 -nopw -forever -shared -rfbport 5900 >/tmp/x11vnc.log 2>&1 &
        websockify --web=/usr/share/novnc 6080 localhost:5900 >/tmp/novnc.log 2>&1 &
        sleep 1
        echo "==> Launching Yangi Klaviyatura Linux UI Test Bench..."
        python3 /workspace/scripts/linux-vnc-demo.py
    ' >/dev/null

echo "==> Building Linux binary & starting X11 + noVNC (first build takes ~30-60s)..."
for _ in $(seq 1 90); do
    if curl -sf "http://localhost:${PORT}/vnc.html" >/dev/null 2>&1; then
        echo ""
        echo "READY! Open in your browser:"
        echo "  http://localhost:${PORT}/vnc.html?autoconnect=1&resize=scale"
        echo ""
        echo "To view logs:  docker logs -f $CONTAINER"
        echo "To stop:       bash scripts/linux-desktop-vnc.sh --stop"
        exit 0
    fi
    sleep 2
done

echo "Container is still building; check progress with: docker logs -f $CONTAINER"
