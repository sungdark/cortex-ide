# Visual Regression Baselines

This directory contains SHA256 hashes for visual regression testing of Figma-designed components.

## Baseline Files

| Component | Figma Node ID | Hash File | Description |
|-----------|---------------|-----------|-------------|
| Start Screen | 1958:31517 | `start_screen.sha256` | Full 1440x900px canvas |
| Header | 1958:31518 | `header.sha256` | Top navigation bar |
| Sidebar | 1958:31520 | `sidebar.sha256` | Left sidebar with icons |
| Footer | 1958:31525 | `footer.sha256` | Bottom status bar |
| AI Input Banner | 2007:52029 | `ai_banner.sha256` | AI input accent banner |

## Usage

### Verify Baselines

```bash
# Generate current SHA256 hashes
sha256sum tests/snapshots/*.sha256

# Compare with stored baselines
sha256sum -c tests/snapshots/start_screen.sha256
```

### Update Baselines

When Figma designs change, update baselines:

```bash
# Regenerate hash from updated Figma export
sha256sum path/to/new/export.png > tests/snapshots/component.sha256
```

## Hash Format

Each `.sha256` file follows the standard format:

```
<sha256_hash>  <filename>
```

## Source Artifacts

Baseline hashes are generated from Figma exports stored in:
- Path: `/tmp/figma-artifacts-*/assets/`
- Resolution: 1440x900px (Start Screen)
- Format: PNG, scale 2x

## Related Files

- Design tokens: `src-iced/src/theme/tokens.rs`
- Start screen components: `src-iced/src/widgets/start_screen/`
- Icon assets: `src-iced/assets/icons/`

## Test Coverage

Baseline tests verify:
- Visual fidelity to Figma designs
- No unintended visual regressions
- Component dimension accuracy
