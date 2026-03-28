#!/bin/bash
# Visual Test Runner Script
# Usage: ./run_test.sh <test_name> <node_id> <state_json> [file_key]
# 
# Example:
#   ./run_test.sh folder-default 903:15969 '{"widget":"file-tree","item_index":0,"state":"default"}'
#
# Exit codes:
#   0 - PASS (matchScore >= 95%)
#   1 - FAIL (matchScore < 95%)
#   2 - Error (API unavailable, invalid input, etc.)

set -e

# Configuration
APP_PORT="${VISUAL_TEST_PORT:-9876}"
APP_HOST="${VISUAL_TEST_HOST:-localhost}"
BASE_URL="http://${APP_HOST}:${APP_PORT}"
DEFAULT_FILE_KEY="YdhkP877UOSikQVn8rYFdo"
EVIDENCE_DIR=".sisyphus/evidence"
TIMEOUT=30

# Parse arguments
if [ $# -lt 3 ]; then
    echo "Usage: $0 <test_name> <node_id> <state_json> [file_key]"
    echo ""
    echo "Arguments:"
    echo "  test_name   - Name for the test (e.g., folder-default)"
    echo "  node_id     - Figma component node ID (e.g., 903:15969)"
    echo "  state_json  - JSON string for state injection"
    echo "  file_key    - Figma file key (default: ${DEFAULT_FILE_KEY})"
    echo ""
    echo "Example:"
    echo "  $0 folder-default 903:15969 '{\"widget\":\"file-tree\",\"item_index\":0,\"state\":\"default\"}'"
    exit 2
fi

TEST_NAME="$1"
NODE_ID="$2"
STATE_JSON="$3"
FILE_KEY="${4:-$DEFAULT_FILE_KEY}"

# Setup directories
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
cd "$PROJECT_ROOT"

mkdir -p "$EVIDENCE_DIR"

# Log file path
LOG_FILE="${EVIDENCE_DIR}/visual-${TEST_NAME}.log"
TEMP_SCREENSHOT="/tmp/visual-test-screenshot-${TEST_NAME}.png"
TEMP_DIFF="${EVIDENCE_DIR}/diff-${TEST_NAME}.png"

# Initialize log
log() {
    local timestamp
    timestamp=$(date '+%Y-%m-%d %H:%M:%S')
    echo "[$timestamp] $1" | tee -a "$LOG_FILE"
}

# Clear previous log
: > "$LOG_FILE"

log "=== Visual Test: ${TEST_NAME} ==="
log "Node ID: ${NODE_ID}"
log "File Key: ${FILE_KEY}"
log "State: ${STATE_JSON}"
log ""

# Check if app is running
log "Checking if app is available at ${BASE_URL}..."
if ! curl -s --connect-timeout 5 "${BASE_URL}/health" > /dev/null 2>&1; then
    log "ERROR: App not available at ${BASE_URL}"
    log "Start the app first with: ./tests/visual/start_headless.sh"
    exit 2
fi
log "App is running"
log ""

# Step 1: Inject state
log "Step 1: Injecting widget state..."
HTTP_CODE=$(curl -s -w "%{http_code}" -o /tmp/state-response.json \
    -X POST "${BASE_URL}/test/state" \
    -H "Content-Type: application/json" \
    -d "$STATE_JSON")

if [ "$HTTP_CODE" != "200" ]; then
    log "ERROR: State injection failed with HTTP $HTTP_CODE"
    if [ -f /tmp/state-response.json ]; then
        log "Response: $(cat /tmp/state-response.json)"
    fi
    exit 2
fi
log "State injection successful"
log ""

# Brief pause to let UI update
sleep 0.5

# Step 2: Capture component screenshot (cropped to widget bounds)
# Parse widget type and index from state_json
WIDGET=$(echo "$STATE_JSON" | jq -r '.widget // "filetree-item"' | sed 's/file-tree/filetree-item/')
ITEM_INDEX=$(echo "$STATE_JSON" | jq -r '.item_index // 0')

log "Step 2: Capturing component screenshot..."
log "  Widget: ${WIDGET}"
log "  Index: ${ITEM_INDEX}"
HTTP_CODE=$(curl -s -w "%{http_code}" -o "$TEMP_SCREENSHOT" \
    "${BASE_URL}/screenshot/component?widget=${WIDGET}&index=${ITEM_INDEX}")

if [ "$HTTP_CODE" != "200" ]; then
    log "ERROR: Screenshot capture failed with HTTP $HTTP_CODE"
    exit 2
fi

if [ ! -f "$TEMP_SCREENSHOT" ] || [ ! -s "$TEMP_SCREENSHOT" ]; then
    log "ERROR: Screenshot file is empty or missing"
    exit 2
fi

SCREENSHOT_SIZE=$(stat -c%s "$TEMP_SCREENSHOT" 2>/dev/null || stat -f%z "$TEMP_SCREENSHOT" 2>/dev/null)
log "Screenshot captured: ${TEMP_SCREENSHOT} (${SCREENSHOT_SIZE} bytes)"
log ""

# Step 3: Compare with Figma using MCP tool
log "Step 3: Comparing with Figma design..."
log "Calling figma_compare_image with:"
log "  fileKey: ${FILE_KEY}"
log "  nodeId: ${NODE_ID}"
log "  imageUrl: ${TEMP_SCREENSHOT}"

COMPARISON_REQUEST="${EVIDENCE_DIR}/compare-request-${TEST_NAME}.json"
cat > "$COMPARISON_REQUEST" << EOF
{
  "fileKey": "${FILE_KEY}",
  "nodeId": "${NODE_ID}",
  "imageUrl": "${TEMP_SCREENSHOT}",
  "scale": 2,
  "generateFixes": true
}
EOF

log "Comparison request written to: ${COMPARISON_REQUEST}"
log ""

# For standalone execution, provide instructions
log "==============================================="
log "IMPORTANT: This script requires the Figma MCP tool."
log "The orchestrator should:"
log "  1. Read: ${COMPARISON_REQUEST}"
log "  2. Call figma_compare_image with those parameters"
log "  3. Write result to: ${EVIDENCE_DIR}/compare-result-${TEST_NAME}.json"
log "  4. Re-run this script with COMPARE_RESULT env var"
log "==============================================="
log ""

# Check if comparison result is provided via environment (for orchestrated runs)
if [ -n "$COMPARE_RESULT" ]; then
    log "Using provided comparison result..."
    MATCH_SCORE=$(echo "$COMPARE_RESULT" | jq -r '.matchScore // 0')
    log "Match Score: ${MATCH_SCORE}"
    
    # Save diff image if available and score is low
    if [ "$(echo "$MATCH_SCORE < 0.95" | bc -l)" -eq 1 ]; then
        log "Score below 95%, saving diff..."
        if echo "$COMPARE_RESULT" | jq -r '.diffImage // empty' > /tmp/diff-base64.txt 2>/dev/null; then
            if [ -s /tmp/diff-base64.txt ]; then
                base64 -d /tmp/diff-base64.txt > "$TEMP_DIFF" 2>/dev/null || true
                log "Diff image saved: ${TEMP_DIFF}"
            fi
        fi
    fi
    
    # Determine result
    THRESHOLD=0.95
    PASS=$(echo "$MATCH_SCORE >= $THRESHOLD" | bc -l)
    
    log ""
    log "=== Result ==="
    if [ "$PASS" -eq 1 ]; then
        log "PASS: matchScore=${MATCH_SCORE} (>= ${THRESHOLD})"
        log "Test: ${TEST_NAME} - PASSED"
        exit 0
    else
        log "FAIL: matchScore=${MATCH_SCORE} (< ${THRESHOLD})"
        log "Test: ${TEST_NAME} - FAILED"
        exit 1
    fi
fi

# Wait for comparison result file (for orchestrated runs)
RESULT_FILE="${EVIDENCE_DIR}/compare-result-${TEST_NAME}.json"
WAITED=0
log "Waiting for comparison result at: ${RESULT_FILE}"
while [ $WAITED -lt $TIMEOUT ]; do
    if [ -f "$RESULT_FILE" ]; then
        log "Comparison result received"
        MATCH_SCORE=$(jq -r '.matchScore // 0' "$RESULT_FILE" 2>/dev/null || echo "0")
        log "Match Score: ${MATCH_SCORE}"
        
        # Check for issues
        ISSUES=$(jq -r '.criticalIssues // [] | length' "$RESULT_FILE" 2>/dev/null || echo "0")
        if [ "$ISSUES" -gt 0 ]; then
            log "Critical issues found: ${ISSUES}"
            jq -r '.criticalIssues[]' "$RESULT_FILE" 2>/dev/null | head -5 | while read -r issue; do
                log "  - ${issue}"
            done
        fi
        
        # Save diff image if score is low
        THRESHOLD=0.95
        PASS=$(echo "$MATCH_SCORE >= $THRESHOLD" | bc -l 2>/dev/null || echo "0")
        
        if [ "$PASS" -eq 0 ]; then
            log "Score below 95%, checking for diff image..."
            # Try to extract diff image if available
            if jq -e '.diffImage' "$RESULT_FILE" > /dev/null 2>&1; then
                jq -r '.diffImage' "$RESULT_FILE" | base64 -d > "$TEMP_DIFF" 2>/dev/null || true
                if [ -f "$TEMP_DIFF" ] && [ -s "$TEMP_DIFF" ]; then
                    log "Diff image saved: ${TEMP_DIFF}"
                fi
            fi
        fi
        
        # Determine result
        log ""
        log "=== Result ==="
        if [ "$PASS" -eq 1 ]; then
            log "PASS: matchScore=${MATCH_SCORE} (>= ${THRESHOLD})"
            log "Test: ${TEST_NAME} - PASSED"
            exit 0
        else
            log "FAIL: matchScore=${MATCH_SCORE} (< ${THRESHOLD})"
            log "Test: ${TEST_NAME} - FAILED"
            exit 1
        fi
    fi
    
    sleep 1
    WAITED=$((WAITED + 1))
    echo -n "." >> "$LOG_FILE"
done

log ""
log "ERROR: Timeout waiting for comparison result"
log "Expected result file: ${RESULT_FILE}"
exit 2
