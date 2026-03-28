#!/bin/bash
# Visual Test Suite Runner
# Orchestrates: start_headless.sh → run all 8 tests → stop_headless.sh
# Generates JUnit XML report for CI integration
#
# Usage: ./run_all_tests.sh [--mock]
#
# Options:
#   --mock    Run in mock mode (simulates comparison results for testing)
#
# Exit codes:
#   0 - All tests passed
#   1 - One or more tests failed
#   2 - Environment setup failed

set -e

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
EVIDENCE_DIR="$PROJECT_ROOT/.sisyphus/evidence"
LOG_FILE="$EVIDENCE_DIR/visual-test-suite.log"
JUNIT_FILE="$EVIDENCE_DIR/visual-tests.xml"
APP_PORT="${VISUAL_TEST_PORT:-9876}"
DEFAULT_FILE_KEY="YdhkP877UOSikQVn8rYFdo"

# Test definitions: name -> "node_id:state_json"
declare -A TESTS=(
    ["folder-default"]="903:15969:{\"widget\":\"file-tree\",\"item_type\":\"folder\",\"item_index\":0,\"state\":\"default\"}"
    ["folder-hover"]="1027:22351:{\"widget\":\"file-tree\",\"item_type\":\"folder\",\"item_index\":0,\"state\":\"hover\"}"
    ["folder-selected"]="954:20174:{\"widget\":\"file-tree\",\"item_type\":\"folder\",\"item_index\":0,\"state\":\"selected\"}"
    ["folder-hover-selected"]="1027:22473:{\"widget\":\"file-tree\",\"item_type\":\"folder\",\"item_index\":0,\"state\":\"hover-selected\"}"
    ["file-default"]="903:16030:{\"widget\":\"file-tree\",\"item_type\":\"file\",\"item_index\":0,\"state\":\"default\"}"
    ["file-hover"]="903:16356:{\"widget\":\"file-tree\",\"item_type\":\"file\",\"item_index\":0,\"state\":\"hover\"}"
    ["file-selected"]="954:19808:{\"widget\":\"file-tree\",\"item_type\":\"file\",\"item_index\":0,\"state\":\"selected\"}"
    ["file-hover-selected"]="954:19814:{\"widget\":\"file-tree\",\"item_type\":\"file\",\"item_index\":0,\"state\":\"hover-selected\"}"
)

# Test execution order (for consistent JUnit output)
TEST_ORDER=(
    "folder-default"
    "folder-hover"
    "folder-selected"
    "folder-hover-selected"
    "file-default"
    "file-hover"
    "file-selected"
    "file-hover-selected"
)

# Results tracking
declare -A TEST_RESULTS
declare -A TEST_EXIT_CODES
declare -A TEST_DURATIONS

# Parse arguments
MOCK_MODE=false
while [[ $# -gt 0 ]]; do
    case $1 in
        --mock)
            MOCK_MODE=true
            shift
            ;;
        *)
            echo "Unknown option: $1"
            exit 2
            ;;
    esac
done

# Setup directories
mkdir -p "$EVIDENCE_DIR"

# Initialize log
log() {
    local timestamp
    timestamp=$(date '+%Y-%m-%d %H:%M:%S')
    echo "[$timestamp] $1" | tee -a "$LOG_FILE"
}

# Clear previous log
: > "$LOG_FILE"

log "=== Visual Test Suite ==="
log "Started at: $(date -Iseconds)"
log "Mock mode: $MOCK_MODE"
log ""

# Cleanup function (called on EXIT, SIGINT, SIGTERM)
cleanup() {
    local exit_code=$?
    log ""
    log "Cleaning up..."
    
    # Stop headless environment
    if "$SCRIPT_DIR/stop_headless.sh" >> "$LOG_FILE" 2>&1; then
        log "Headless environment stopped"
    else
        log "WARN: Failed to stop headless environment cleanly"
    fi
    
    log "Cleanup complete"
}
trap cleanup EXIT

# Handle interrupt signals for graceful shutdown
handle_interrupt() {
    log ""
    log "Received interrupt signal, cleaning up..."
    exit 1
}
trap handle_interrupt SIGINT SIGTERM

# Start headless environment
log "Step 1: Starting headless environment..."
if ! "$SCRIPT_DIR/start_headless.sh" >> "$LOG_FILE" 2>&1; then
    log "ERROR: Failed to start headless environment"
    exit 2
fi
log "Headless environment started successfully"
log ""

# Brief pause to ensure environment is stable
sleep 2

# Verify app is responding
log "Verifying app is responding..."
if ! curl -s --connect-timeout 5 "http://localhost:${APP_PORT}/health" > /dev/null 2>&1; then
    log "ERROR: App not responding on port ${APP_PORT}"
    exit 2
fi
log "App is responding"
log ""

# If mock mode, provide simulated comparison results
if [ "$MOCK_MODE" = true ]; then
    log "Running in MOCK mode - will simulate comparison results"
    log ""
fi

# Run tests
log "Step 2: Running visual tests..."
log ""

TOTAL_TESTS=${#TEST_ORDER[@]}
PASSED=0
FAILED=0
ERRORS=0

for test_name in "${TEST_ORDER[@]}"; do
    test_spec="${TESTS[$test_name]}"
    
    # Parse test spec: "node_id:state_json"
    IFS=':' read -r node_id_part1 node_id_part2 state_json <<< "$test_spec"
    
    # Handle node IDs with colons (e.g., "903:15969")
    node_id="${node_id_part1}:${node_id_part2}"
    
    log "----------------------------------------"
    log "Test: ${test_name}"
    log "  Node ID: ${node_id}"
    log "  State: ${state_json}"
    
    START_TIME=$(date +%s.%N)
    
    # In mock mode, provide simulated comparison result
    if [ "$MOCK_MODE" = true ]; then
        # Simulate a passing result
        MOCK_SCORE=$(echo "scale=2; 0.95 + ($RANDOM % 5) / 100" | bc)
        MOCK_RESULT="{\"matchScore\":${MOCK_SCORE},\"criticalIssues\":[],\"diffImage\":null}"
        
        # Create fake result file before running test
        echo "$MOCK_RESULT" > "${EVIDENCE_DIR}/compare-result-${test_name}.json"
        
        # Run test with result in environment
        export COMPARE_RESULT="$MOCK_RESULT"
        TEST_OUTPUT=$("$SCRIPT_DIR/run_test.sh" "$test_name" "$node_id" "$state_json" "$DEFAULT_FILE_KEY" 2>&1) || EXIT_CODE=$?
        unset COMPARE_RESULT
        
        # Clean up the mock result file
        rm -f "${EVIDENCE_DIR}/compare-result-${test_name}.json"
    else
        # Run test normally (will wait for external comparison result)
        TEST_OUTPUT=$("$SCRIPT_DIR/run_test.sh" "$test_name" "$node_id" "$state_json" "$DEFAULT_FILE_KEY" 2>&1) || EXIT_CODE=$?
    fi
    
    END_TIME=$(date +%s.%N)
    DURATION=$(echo "$END_TIME - $START_TIME" | bc)
    
    # Capture exit code if not set by errexit
    EXIT_CODE=${EXIT_CODE:-$?}
    
    # Store results
    TEST_EXIT_CODES[$test_name]=$EXIT_CODE
    TEST_DURATIONS[$test_name]=$DURATION
    
    case $EXIT_CODE in
        0)
            log "  Result: PASS"
            TEST_RESULTS[$test_name]="PASS"
            PASSED=$((PASSED + 1))
            ;;
        1)
            log "  Result: FAIL"
            TEST_RESULTS[$test_name]="FAIL"
            FAILED=$((FAILED + 1))
            ;;
        *)
            log "  Result: ERROR (exit code $EXIT_CODE)"
            TEST_RESULTS[$test_name]="ERROR"
            ERRORS=$((ERRORS + 1))
            ;;
    esac
    
    log "  Duration: ${DURATION}s"
    
    # Reset exit code for next iteration
    unset EXIT_CODE
done

log ""
log "----------------------------------------"
log "Step 3: Test execution complete"
log ""

# Generate JUnit XML report
log "Step 4: Generating JUnit XML report..."

generate_junit_xml() {
    local total=$1
    local passed=$2
    local failed=$3
    local errors=$4
    
    local test_errors=$((failed + errors))
    local failures=$failed
    
    cat << EOF
<?xml version="1.0" encoding="UTF-8"?>
<testsuites>
  <testsuite name="visual-tests" tests="${total}" failures="${failures}" errors="${errors}" skipped="0" time="0">
    <properties>
      <property name="mock_mode" value="${MOCK_MODE}"/>
      <property name="app_port" value="${APP_PORT}"/>
    </properties>
EOF
    
    for test_name in "${TEST_ORDER[@]}"; do
        local result="${TEST_RESULTS[$test_name]}"
        local exit_code="${TEST_EXIT_CODES[$test_name]}"
        local duration="${TEST_DURATIONS[$test_name]}"
        local class_name="visual.file-tree"
        local testcase_name="${test_name}"
        
        if [ "$result" = "PASS" ]; then
            echo "    <testcase classname=\"${class_name}\" name=\"${testcase_name}\" time=\"${duration}\"/>"
        elif [ "$result" = "FAIL" ]; then
            echo "    <testcase classname=\"${class_name}\" name=\"${testcase_name}\" time=\"${duration}\">"
            echo "      <failure message=\"Visual comparison failed\" type=\"AssertionError\">"
            echo "        Match score below threshold (95%)"
            echo "      </failure>"
            echo "    </testcase>"
        else
            echo "    <testcase classname=\"${class_name}\" name=\"${testcase_name}\" time=\"${duration}\">"
            echo "      <error message=\"Test error\" type=\"TestError\">"
            echo "        Exit code: ${exit_code}"
            echo "      </error>"
            echo "    </testcase>"
        fi
    done
    
    echo "  </testsuite>"
    echo "</testsuites>"
}

generate_junit_xml "$TOTAL_TESTS" "$PASSED" "$FAILED" "$ERRORS" > "$JUNIT_FILE"
log "JUnit XML written to: ${JUNIT_FILE}"
log ""

# Print summary
log "=== Test Summary ==="
log "Total:  ${TOTAL_TESTS}"
log "Passed: ${PASSED}"
log "Failed: ${FAILED}"
log "Errors: ${ERRORS}"
log ""

# Print individual results
log "Individual Results:"
for test_name in "${TEST_ORDER[@]}"; do
    result="${TEST_RESULTS[$test_name]}"
    log "  ${test_name}: ${result}"
done
log ""

# Determine exit code
log "=== Final Status ==="
if [ $FAILED -gt 0 ] || [ $ERRORS -gt 0 ]; then
    log "SUITE FAILED"
    log "Log file: ${LOG_FILE}"
    log "JUnit XML: ${JUNIT_FILE}"
    # Exit with failure (cleanup will run via trap)
    exit 1
else
    log "SUITE PASSED"
    log "Log file: ${LOG_FILE}"
    log "JUnit XML: ${JUNIT_FILE}"
    exit 0
fi
