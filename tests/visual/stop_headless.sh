#!/bin/bash
# Headless Visual Test Environment Stop Script
# Usage: ./stop_headless.sh
# Stops Xvfb and cortex-iced app, cleans up PIDs

set -e

PID_FILE="/tmp/visual-test-app.pid"
XVFB_PID_FILE="/tmp/visual-test-xvfb.pid"

echo "=== Stopping Headless Visual Test Environment ==="

# Stop app process
if [ -f "$PID_FILE" ]; then
    APP_PID=$(cat "$PID_FILE" 2>/dev/null || true)
    if [ -n "$APP_PID" ]; then
        if kill -0 "$APP_PID" 2>/dev/null; then
            echo "Stopping app (PID $APP_PID)..."
            kill "$APP_PID" 2>/dev/null || true
            
            # Wait for process to terminate
            WAITED=0
            while kill -0 "$APP_PID" 2>/dev/null && [ $WAITED -lt 10 ]; do
                sleep 1
                WAITED=$((WAITED + 1))
            done
            
            # Force kill if still running
            if kill -0 "$APP_PID" 2>/dev/null; then
                echo "Force killing app..."
                kill -9 "$APP_PID" 2>/dev/null || true
            fi
            echo "App stopped"
        else
            echo "App process (PID $APP_PID) already terminated"
        fi
    fi
    rm -f "$PID_FILE"
else
    echo "No PID file found at $PID_FILE"
fi

# Stop Xvfb process
if [ -f "$XVFB_PID_FILE" ]; then
    XVFB_PID=$(cat "$XVFB_PID_FILE" 2>/dev/null || true)
    if [ -n "$XVFB_PID" ]; then
        if kill -0 "$XVFB_PID" 2>/dev/null; then
            echo "Stopping Xvfb (PID $XVFB_PID)..."
            kill "$XVFB_PID" 2>/dev/null || true
            
            # Wait for process to terminate
            WAITED=0
            while kill -0 "$XVFB_PID" 2>/dev/null && [ $WAITED -lt 5 ]; do
                sleep 1
                WAITED=$((WAITED + 1))
            done
            
            # Force kill if still running
            if kill -0 "$XVFB_PID" 2>/dev/null; then
                echo "Force killing Xvfb..."
                kill -9 "$XVFB_PID" 2>/dev/null || true
            fi
            echo "Xvfb stopped"
        else
            echo "Xvfb process (PID $XVFB_PID) already terminated"
        fi
    fi
    rm -f "$XVFB_PID_FILE"
else
    echo "No Xvfb PID file found at $XVFB_PID_FILE"
fi

# Verify cleanup
echo ""
echo "Verifying cleanup..."
REMAINING=0

if [ -f "$PID_FILE" ]; then
    echo "WARN: PID file still exists: $PID_FILE"
    REMAINING=$((REMAINING + 1))
fi

if [ -f "$XVFB_PID_FILE" ]; then
    echo "WARN: Xvfb PID file still exists: $XVFB_PID_FILE"
    REMAINING=$((REMAINING + 1))
fi

if [ $REMAINING -eq 0 ]; then
    echo "All processes stopped and PID files cleaned up"
    echo "=== Stop Complete ==="
    exit 0
else
    echo "WARN: $REMAINING file(s) remain"
    exit 1
fi
