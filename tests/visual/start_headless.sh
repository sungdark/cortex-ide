#!/bin/bash
# Headless Visual Test Environment Startup Script
# Usage: ./start_headless.sh [DISPLAY_NUM]
# Starts Xvfb and cortex-iced app for headless visual testing

set -e

# Configuration
DISPLAY_NUM="${1:-99}"
DISPLAY=":$DISPLAY_NUM"
RESOLUTION="1920x1080x24"
APP_PORT=9876
TIMEOUT=30
PID_FILE="/tmp/visual-test-app.pid"
XVFB_PID_FILE="/tmp/visual-test-xvfb.pid"

echo "=== Starting Headless Visual Test Environment ==="
echo "Display: $DISPLAY"
echo "Resolution: $RESOLUTION"
echo ""

# Check if Xvfb is installed
if ! command -v Xvfb &> /dev/null; then
    echo "ERROR: Xvfb is not installed. Install with:"
    echo "  Debian/Ubuntu: sudo apt-get install xvfb"
    echo "  Fedora: sudo dnf install xorg-x11-server-Xvfb"
    echo "  macOS: brew install xquartz"
    exit 1
fi

# Check if display is already in use
if [ -f "$XVFB_PID_FILE" ]; then
    OLD_PID=$(cat "$XVFB_PID_FILE" 2>/dev/null || true)
    if [ -n "$OLD_PID" ] && kill -0 "$OLD_PID" 2>/dev/null; then
        echo "WARN: Xvfb already running (PID $OLD_PID) on $DISPLAY"
        echo "Stopping existing instance..."
        kill "$OLD_PID" 2>/dev/null || true
        rm -f "$XVFB_PID_FILE"
        sleep 1
    fi
fi

# Start Xvfb
echo "Starting Xvfb on $DISPLAY..."
Xvfb "$DISPLAY" -screen 0 "$RESOLUTION" -ac +extension GLX +render -noreset &
XVFB_PID=$!
echo "$XVFB_PID" > "$XVFB_PID_FILE"
sleep 2

# Verify Xvfb is running
if ! kill -0 "$XVFB_PID" 2>/dev/null; then
    echo "ERROR: Xvfb failed to start"
    rm -f "$XVFB_PID_FILE"
    exit 1
fi
echo "Xvfb started (PID $XVFB_PID)"

# Set environment variables for headless GPU rendering
export DISPLAY="$DISPLAY"
export WGPU_BACKEND=gl
export MESA_LOADER_DRIVER_OVERRIDE=llvmpipe

echo "Environment configured:"
echo "  DISPLAY=$DISPLAY"
echo "  WGPU_BACKEND=$WGPU_BACKEND"
echo "  MESA_LOADER_DRIVER_OVERRIDE=$MESA_LOADER_DRIVER_OVERRIDE"
echo ""

# Change to project root
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
cd "$PROJECT_ROOT"

# Start the app
echo "Starting cortex-iced..."
cargo run --package cortex-iced &
APP_PID=$!
echo "$APP_PID" > "$PID_FILE"

echo "App started (PID $APP_PID)"
echo "Waiting for app to be ready on port $APP_PORT..."

# Wait for port to be ready
WAITED=0
while [ $WAITED -lt $TIMEOUT ]; do
    if nc -z localhost "$APP_PORT" 2>/dev/null; then
        echo ""
        echo "=== Headless Environment Ready ==="
        echo "App PID: $APP_PID (stored in $PID_FILE)"
        echo "Xvfb PID: $XVFB_PID (stored in $XVFB_PID_FILE)"
        echo "API endpoint: http://localhost:$APP_PORT"
        exit 0
    fi
    sleep 1
    WAITED=$((WAITED + 1))
    echo -n "."
done

echo ""
echo "ERROR: App did not start within ${TIMEOUT}s timeout"
echo "Cleaning up..."

# Cleanup on failure
kill "$APP_PID" 2>/dev/null || true
kill "$XVFB_PID" 2>/dev/null || true
rm -f "$PID_FILE" "$XVFB_PID_FILE"
exit 1
