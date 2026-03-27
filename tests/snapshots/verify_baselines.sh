#!/bin/bash
# Visual Regression Baseline Verification Script
# Usage: ./verify_baselines.sh

SNAPSHOT_DIR="tests/snapshots"
ARTIFACTS_DIR=$(find /tmp -maxdepth 1 -type d -name "*1958-31517*" 2>/dev/null | head -1)/assets

echo "=== Visual Regression Baseline Verification ==="
echo ""

# Verify each baseline
for baseline in start_screen header sidebar footer; do
    hash_file="$SNAPSHOT_DIR/${baseline}.sha256"
    if [ -f "$hash_file" ]; then
        stored_hash=$(awk '{print $1}' "$hash_file")
        filename=$(awk '{print $2}' "$hash_file")
        
        # Find the actual file in artifacts
        actual_file=$(find "$ARTIFACTS_DIR" -name "$filename" 2>/dev/null | head -1)
        
        if [ -n "$actual_file" ] && [ -f "$actual_file" ]; then
            actual_hash=$(sha256sum "$actual_file" | cut -d' ' -f1)
            if [ "$stored_hash" = "$actual_hash" ]; then
                echo "✅ $baseline: PASS"
            else
                echo "❌ $baseline: FAIL"
                echo "   Expected: $stored_hash"
                echo "   Actual:   $actual_hash"
            fi
        else
            echo "⚠️  $baseline: File not found in artifacts"
        fi
    else
        echo "⚠️  $baseline: Hash file missing"
    fi
done

echo ""
echo "=== Verification Complete ==="
