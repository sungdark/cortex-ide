# Visual Regression Testing

This directory contains the visual regression testing infrastructure for Cortex IDE. The tests capture screenshots of the running application and compare them against Figma design references.

## Overview

Visual tests verify that the rendered UI matches the design specifications. The system captures screenshots from a headless instance of cortex-iced and compares them against isolated Figma component designs using the Figma MCP comparison tool.

The test suite focuses on file-tree components with various interaction states: default, hover, selected, and hover-selected for both folders and files.

## Prerequisites

### Required Software

| Software | Version | Purpose |
|----------|---------|---------|
| Xvfb | any | Virtual X11 display server |
| curl | any | HTTP requests and health checks |
| jq | any | JSON parsing |
| bc | any | Floating-point math for thresholds |
| nc (netcat) | any | Port availability checking |
| Rust | 1.85+ | Building and running cortex-iced |

### Required Environment

- **Mesa llvmpipe**: Software OpenGL renderer for headless GPU rendering
- **Xvfb**: Creates a virtual display for the app to render to

### Installation

**Debian/Ubuntu:**
```bash
sudo apt-get install xvfb mesa-utils curl jq bc netcat-openbsd
```

**Fedora:**
```bash
sudo dnf install xorg-x11-server-Xvfb mesa-libGL curl jq bc nmap-ncat
```

**macOS:**
```bash
brew install xquartz curl jq bc
```

## Quick Start

### Run the Full Test Suite

```bash
cd /root/cortex-ide
./tests/visual/run_all_tests.sh
```

This will:
1. Start Xvfb and cortex-iced in headless mode
2. Run all 8 visual tests
3. Generate a JUnit XML report at `.sisyphus/evidence/visual-tests.xml`
4. Clean up all processes

### Run a Single Test

```bash
# First, start the headless environment
./tests/visual/start_headless.sh

# Run a specific test
./tests/visual/run_test.sh folder-default 903:15969 '{"widget":"file-tree","item_type":"folder","item_index":0,"state":"default"}'

# Stop when done
./tests/visual/stop_headless.sh
```

### Mock Mode (For Development)

To run tests without Figma comparison (useful for testing the test infrastructure itself):

```bash
./tests/visual/run_all_tests.sh --mock
```

Mock mode simulates comparison results with random scores between 95-99%.

## Scripts Reference

### start_headless.sh

Starts the headless visual test environment with Xvfb and cortex-iced.

**Usage:**
```bash
./start_headless.sh [DISPLAY_NUM]
```

**Arguments:**
- `DISPLAY_NUM` — Optional display number (default: 99)

**What it does:**
1. Checks if Xvfb is installed
2. Starts Xvfb on `:99` (or specified display) at 1920x1080x24
3. Configures OpenGL environment variables for software rendering
4. Launches cortex-iced and waits for it to be ready on port 9876
5. Stores PIDs in `/tmp/visual-test-app.pid` and `/tmp/visual-test-xvfb.pid`

**Environment variables set:**
- `DISPLAY=:99`
- `WGPU_BACKEND=gl`
- `MESA_LOADER_DRIVER_OVERRIDE=llvmpipe`

---

### stop_headless.sh

Stops the headless environment and cleans up all processes.

**Usage:**
```bash
./stop_headless.sh
```

**What it does:**
1. Reads PIDs from `/tmp/visual-test-app.pid` and `/tmp/visual-test-xvfb.pid`
2. Gracefully terminates processes (SIGTERM)
3. Waits up to 10 seconds for clean shutdown
4. Force kills if processes don't terminate
5. Removes PID files
6. Verifies cleanup is complete

---

### run_test.sh

Runs a single visual test, capturing a screenshot and comparing it against a Figma node.

**Usage:**
```bash
./run_test.sh <test_name> <node_id> <state_json> [file_key]
```

**Arguments:**
- `test_name` — Name for the test (e.g., `folder-default`)
- `node_id` — Figma component node ID (e.g., `903:15969`)
- `state_json` — JSON string for widget state injection
- `file_key` — Optional Figma file key (default: `YdhkP877UOSikQVn8rYFdo`)

**Example:**
```bash
./run_test.sh folder-hover 1027:22351 '{"widget":"file-tree","item_type":"folder","item_index":0,"state":"hover"}'
```

**Exit codes:**
- `0` — PASS (matchScore >= 95%)
- `1` — FAIL (matchScore < 95%)
- `2` — ERROR (API unavailable, invalid input, etc.)

**Outputs:**
- Log: `.sisyphus/evidence/visual-{test_name}.log`
- Screenshot: `/tmp/visual-test-screenshot-{test_name}.png`
- Diff image (on failure): `.sisyphus/evidence/diff-{test_name}.png`

---

### run_all_tests.sh

Orchestrates the full test suite with setup, execution, and cleanup.

**Usage:**
```bash
./run_all_tests.sh [--mock]
```

**Options:**
- `--mock` — Run in mock mode with simulated comparison results

**Test Suite (8 tests):**

| Test Name | Node ID | Description |
|-----------|---------|-------------|
| folder-default | 903:15969 | Folder item in default state |
| folder-hover | 1027:22351 | Folder item on hover |
| folder-selected | 954:20174 | Folder item when selected |
| folder-hover-selected | 1027:22473 | Folder item when selected and hovered |
| file-default | 903:16030 | File item in default state |
| file-hover | 903:16356 | File item on hover |
| file-selected | 954:19808 | File item when selected |
| file-hover-selected | 954:19814 | File item when selected and hovered |

**Outputs:**
- Log: `.sisyphus/evidence/visual-test-suite.log`
- JUnit XML: `.sisyphus/evidence/visual-tests.xml`

**Exit codes:**
- `0` — All tests passed
- `1` — One or more tests failed
- `2` — Environment setup failed

---

### update_baselines.sh

Downloads Figma component images and generates SHA256 hashes for baseline comparison.

**Usage:**
```bash
# Update all baselines (interactive)
./update_baselines.sh

# Preview changes without writing
./update_baselines.sh --dry-run

# Overwrite existing baselines
./update_baselines.sh --force
```

**Options:**
- `--dry-run` — Preview changes without writing files
- `--force` — Overwrite existing baseline images
- `-h, --help` — Show help message

**Environment:**
- `FIGMA_ACCESS_TOKEN` — Required. Get your token from [Figma Developer Settings](https://www.figma.com/developers/api#access-tokens)

**Outputs:**
- Images: `tests/snapshots/{name}.png`
- Hashes: `tests/snapshots/{name}.sha256`

## Updating Baselines

Baseline images are reference screenshots from Figma. When designs change, update baselines:

### 1. Set your Figma token

```bash
export FIGMA_ACCESS_TOKEN="your-token-here"
```

### 2. Run the update script

```bash
# Preview what will change
./update_baselines.sh --dry-run

# Update all baselines
./update_baselines.sh

# Force update even if files exist
./update_baselines.sh --force
```

### 3. Review changes

```bash
# Check the updated images
ls -la tests/snapshots/

# Verify hashes
sha256sum -c tests/snapshots/*.sha256
```

### 4. Commit changes

```bash
git add tests/snapshots/
git commit -m "chore(visual): update baseline images"
```

## Configuration

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `DISPLAY` | `:99` | X11 display for Xvfb |
| `WGPU_BACKEND` | `gl` | Force OpenGL backend for wgpu |
| `MESA_LOADER_DRIVER_OVERRIDE` | `llvmpipe` | Use software Mesa renderer |
| `VISUAL_TEST_PORT` | `9876` | Port for app's test API |
| `VISUAL_TEST_HOST` | `localhost` | Host for app's test API |
| `FIGMA_ACCESS_TOKEN` | (required) | Figma API token for baseline updates |

### Match Threshold

The default pass threshold is 95%. Tests with matchScore >= 95% pass.

To change the threshold, edit `run_test.sh`:
```bash
THRESHOLD=0.95  # Change this value (0.0 to 1.0)
```

### Display Resolution

The default resolution is 1920x1080x24. To change it, edit `start_headless.sh`:
```bash
RESOLUTION="1920x1080x24"  # Edit this value
```

## Troubleshooting

### App not rendering

**Symptom**: Black screenshots, empty captures, or app fails to start.

**Solutions:**
1. Check Mesa is installed:
   ```bash
   glxinfo | grep "OpenGL renderer"
   # Should show "llvmpipe" or similar software renderer
   ```
2. Verify environment variables are set:
   ```bash
   echo $WGPU_BACKEND $MESA_LOADER_DRIVER_OVERRIDE
   # Should print: gl llvmpipe
   ```
3. Try running with verbose logging:
   ```bash
   RUST_LOG=debug cargo run --package cortex-iced
   ```

---

### Xvfb errors

**Symptom**: "Xvfb is not installed" or "Cannot open display".

**Solutions:**
1. Install Xvfb (see Prerequisites)
2. Check for lock files:
   ```bash
   rm -f /tmp/.X99-lock /tmp/.X11-unix/X99-lock
   ```
3. Try a different display number:
   ```bash
   ./start_headless.sh 100
   ```

---

### Port already in use

**Symptom**: "App did not start within 30s timeout"

**Solutions:**
1. Check what's using port 9876:
   ```bash
   lsof -i :9876
   ```
2. Kill the process or use a different port:
   ```bash
   VISUAL_TEST_PORT=9877 ./tests/visual/start_headless.sh
   ```

---

### Comparison returns 0% match

**Symptom**: Match score is 0 or near-zero even for correct renders.

**Possible causes:**
1. UI scale mismatch between app render and Figma design
2. Entire app screenshot vs. isolated component comparison
3. Different theme or color mode

**Solutions:**
1. Use region cropping to isolate components
2. Ensure app and Figma use same scale factor (2x)
3. Compare theme tokens between app and Figma

---

### Baseline update fails

**Symptom**: "Figma API returned HTTP 403" or "Could not extract image URL"

**Solutions:**
1. Verify your token has correct permissions:
   ```bash
   curl -H "X-Figma-Token: $FIGMA_ACCESS_TOKEN" \
     https://api.figma.com/v1/me
   ```
2. Check the file key is correct:
   ```bash
   echo $FIGMA_FILE
   # Should be: YdhkP877UOSikQVn8rYFdo
   ```
3. Ensure node IDs exist in the Figma file

## Known Limitations

### Region-based comparison works best

Full app screenshots contain many elements unrelated to the component being tested. The comparison is most accurate when:

1. Widget state injection isolates the component visually
2. The screenshot is cropped to the relevant region before comparison
3. Only one component variant is visible at a time

### Figma designs are isolated components

The baseline images from Figma represent components in isolation. Full app screenshots may include:

- Sidebar panels
- Editor tabs
- Status bars
- Other UI chrome

When a test fails, check if the app screenshot differs due to surrounding elements rather than the actual component.

### Match threshold sensitivity

The 95% threshold may be too strict or too lenient depending on:

- Component complexity
- Sub-pixel rendering differences
- Font rendering variations across systems

Adjust the threshold based on your testing needs.

## CI Integration

The test suite outputs a JUnit XML file suitable for CI systems:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<testsuites>
  <testsuite name="visual-tests" tests="8" failures="0" errors="0">
    <testcase classname="visual.file-tree" name="folder-default" time="2.4"/>
    <!-- ... -->
  </testsuite>
</testsuites>
```

Most CI systems (GitHub Actions, GitLab CI, Jenkins) can parse JUnit XML to display test results with pass/fail status and timing.
