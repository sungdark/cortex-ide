#!/bin/bash
# Visual Regression Baseline Update Script
# Fetches Figma node images and generates SHA256 hashes
#
# Usage:
#   ./update_baselines.sh          # Update all baselines
#   ./update_baselines.sh --dry-run # Preview changes without writing
#   ./update_baselines.sh --force   # Overwrite existing baselines
#
# Environment:
#   FIGMA_ACCESS_TOKEN - Required for Figma API access

set -e

# Configuration
FIGMA_FILE="YdhkP877UOSikQVn8rYFdo"
FIGMA_FILE_URL="https://www.figma.com/design/${FIGMA_FILE}/IDE--Copy-"
SNAPSHOTS_DIR="tests/snapshots"
SCALE=2
FORMAT="png"

# Parse arguments
DRY_RUN=false
FORCE=false

for arg in "$@"; do
    case $arg in
        --dry-run)
            DRY_RUN=true
            shift
            ;;
        --force)
            FORCE=true
            shift
            ;;
        -h|--help)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --dry-run    Preview changes without writing files"
            echo "  --force      Overwrite existing baselines"
            echo "  -h, --help   Show this help message"
            exit 0
            ;;
    esac
done

# Check for Figma access token
if [ -z "$FIGMA_ACCESS_TOKEN" ]; then
    echo "ERROR: FIGMA_ACCESS_TOKEN environment variable is required"
    echo "Get your token from: https://www.figma.com/developers/api#access-tokens"
    exit 1
fi

# Node ID to filename mapping
declare -A NODES=(
    ["folder-default"]="903:15969"
    ["folder-hover"]="1027:22351"
    ["folder-selected"]="954:20174"
    ["folder-hover-selected"]="1027:22473"
    ["file-default"]="903:16030"
    ["file-hover"]="903:16356"
    ["file-selected"]="954:19808"
    ["file-hover-selected"]="954:19814"
)

# Ensure snapshots directory exists
if [ "$DRY_RUN" = false ]; then
    mkdir -p "$SNAPSHOTS_DIR"
fi

# Output mode description
if [ "$DRY_RUN" = true ]; then
    echo "=== DRY RUN - No files will be written ==="
else
    echo "=== Updating Visual Baselines ==="
fi
echo ""

# Track success/failure
SUCCESS=0
FAILED=0
SKIPPED=0

# Process each node
for name in "${!NODES[@]}"; do
    node_id="${NODES[$name]}"
    output_file="${SNAPSHOTS_DIR}/${name}.png"
    hash_file="${SNAPSHOTS_DIR}/${name}.sha256"
    
    echo "Processing: $name (node: $node_id)"
    
    # Check if file exists and handle force flag
    if [ -f "$output_file" ] && [ "$FORCE" = false ]; then
        echo "  ⚠️  Skipped: File exists (use --force to overwrite)"
        ((SKIPPED++))
        echo ""
        continue
    fi
    
    # In dry-run mode, just show what would be done
    if [ "$DRY_RUN" = true ]; then
        echo "  [DRY-RUN] Would fetch: $node_id"
        echo "  [DRY-RUN] Would save to: $output_file"
        echo "  [DRY-RUN] Would generate hash: $hash_file"
        ((SUCCESS++))
        echo ""
        continue
    fi
    
    # Fetch image URL from Figma API
    encoded_node_id="${node_id/:/-}"
    api_url="https://api.figma.com/v1/images/${FIGMA_FILE}?ids=${node_id}&format=${FORMAT}&scale=${SCALE}"
    
    echo "  Fetching image URL from Figma API..."
    
    # Call Figma API to get image URL
    response=$(curl -s -w "\n%{http_code}" \
        -H "X-Figma-Token: $FIGMA_ACCESS_TOKEN" \
        "$api_url")
    
    http_code=$(echo "$response" | tail -1)
    body=$(echo "$response" | sed '$d')
    
    if [ "$http_code" != "200" ]; then
        echo "  ❌ Failed: Figma API returned HTTP $http_code"
        echo "     Response: $body"
        ((FAILED++))
        echo ""
        continue
    fi
    
    # Extract image URL from response
    image_url=$(echo "$body" | jq -r ".images[\"$node_id\"]" 2>/dev/null)
    
    if [ -z "$image_url" ] || [ "$image_url" = "null" ]; then
        echo "  ❌ Failed: Could not extract image URL from response"
        echo "     Response: $body"
        ((FAILED++))
        echo ""
        continue
    fi
    
    echo "  Downloading image from: $image_url"
    
    # Download the image
    if curl -s -o "$output_file" "$image_url"; then
        # Verify the file was downloaded successfully
        if [ -f "$output_file" ] && [ -s "$output_file" ]; then
            # Generate SHA256 hash
            # Format: <hash>  <filename> (standard sha256sum format)
            filename="${name}.png"
            hash=$(sha256sum "$output_file" | cut -d' ' -f1)
            echo "$hash  $filename" > "$hash_file"
            
            echo "  ✅ Saved: $output_file"
            echo "  ✅ Hash: $hash_file"
            ((SUCCESS++))
        else
            echo "  ❌ Failed: Downloaded file is empty or missing"
            ((FAILED++))
        fi
    else
        echo "  ❌ Failed: Could not download image"
        ((FAILED++))
    fi
    
    echo ""
done

# Summary
echo "=== Summary ==="
echo "✅ Success: $SUCCESS"
echo "❌ Failed:  $FAILED"
echo "⚠️  Skipped: $SKIPPED"
echo ""

if [ "$DRY_RUN" = true ]; then
    echo "DRY RUN complete. Run without --dry-run to apply changes."
elif [ $FAILED -gt 0 ]; then
    echo "Some baselines failed to update. Check errors above."
    exit 1
else
    echo "All baselines updated successfully."
fi
