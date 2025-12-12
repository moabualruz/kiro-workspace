# Publishing Retry Strategy

## Overview

The publishing scripts now implement a smart two-pass retry strategy to handle complex crate dependencies automatically.

## How It Works

### Pass 1: Batch Publishing

The script attempts to publish all crates in parallel:

1. Scans all crates
2. Tests each crate (`cargo test --release`, `cargo clippy --release`)
3. Attempts to publish each crate
4. Collects any crates that fail due to missing dependencies

### Pass 2: Individual Retry

If any crates fail with dependency errors, the script automatically retries them individually:

1. Waits 15 seconds for crates.io indexing
2. Publishes each failed crate one-by-one
3. Waits between each publish for indexing
4. Reports final results

## Error Detection

The script detects dependency errors by checking for:
- `no matching package named`
- `not found in registry`

These errors indicate that a dependency hasn't been published yet, triggering the retry mechanism.

## Workflow

```
Start
  ↓
Pass 1: Batch Publish All Crates
  ├─ Success → Add to published list
  ├─ Dependency Error → Add to retry list
  └─ Other Error → Add to failed list
  ↓
Check Retry List
  ├─ Empty → Done
  └─ Has Items → Continue to Pass 2
  ↓
Pass 2: Individual Retry
  ├─ Wait 15 seconds
  ├─ Publish one crate
  ├─ Wait for indexing
  └─ Repeat for each retry crate
  ↓
Report Results
  ├─ Published count
  ├─ Failed count
  └─ Exit code
```

## Usage

### Windows PowerShell

```powershell
# Automatic retry on dependency errors
.\scripts\publish.ps1

# Dry run with retry strategy
.\scripts\publish.ps1 -DryRun

# Custom wait time between retries
.\scripts\publish.ps1 -WaitSeconds 20
```

### Unix/Linux/macOS

```bash
# Automatic retry on dependency errors
./scripts/publish.sh

# Dry run with retry strategy
./scripts/publish.sh --dry-run

# Custom wait time between retries
./scripts/publish.sh --wait 20
```

## Example Output

### Pass 1 (Batch)

```
[Info] First pass: attempting to publish all crates...
[Info] ======================================
[Info] Publishing ricecoder-storage...
[Success] Successfully published ricecoder-storage
[Info] Publishing ricecoder-generation...
[Error] Failed to publish ricecoder-generation
[Warning] Dependency not yet published - will retry individually
[Info] Publishing ricecoder-lsp...
[Error] Failed to publish ricecoder-lsp
[Warning] Dependency not yet published - will retry individually
```

### Pass 2 (Retry)

```
[Info] ======================================
[Warning] Second pass: retrying 2 crates individually...
[Info] ======================================
[Warning] Retry: ricecoder-generation
[Info] Waiting 15 seconds before retry...
[Success] Successfully published ricecoder-generation
[Info] Waiting 10 seconds for crates.io indexing...
[Warning] Retry: ricecoder-lsp
[Info] Waiting 15 seconds before retry...
[Success] Successfully published ricecoder-lsp
```

### Summary

```
[Info] ======================================
[Info] Publishing Summary
[Info] ======================================
[Success] Published: 2
[Success]   [+] ricecoder-storage
[Success]   [+] ricecoder-generation
[Success]   [+] ricecoder-lsp
[Success] All crates published successfully!
```

## Benefits

✅ **Automatic Handling** - No manual intervention needed
✅ **Smart Retry** - Only retries crates with dependency errors
✅ **Efficient** - Batch publishes when possible, individual when needed
✅ **Robust** - Handles complex interdependencies
✅ **Transparent** - Clear logging of what's happening

## Timing

- **Pass 1 Wait**: 10 seconds (default) between crates
- **Pass 2 Wait**: 15 seconds before retry
- **Pass 2 Index Wait**: 10 seconds (default) between retries

Adjust with `--wait` or `-WaitSeconds` parameter if needed.

## Troubleshooting

### All crates fail in Pass 1

**Cause**: Likely a configuration or authentication issue.

**Solution**:
1. Check `cargo login` is configured
2. Run `cargo publish --dry-run` manually on one crate
3. Check error messages for specific issues

### Crates still fail in Pass 2

**Cause**: Actual errors (not dependency-related).

**Solution**:
1. Check error messages
2. Fix the issue in the crate
3. Run script again

### Timeout during publishing

**Cause**: Crate compilation takes too long.

**Solution**:
1. Increase wait time: `--wait 30`
2. Run individual crate: `cd crates/crate-name && cargo publish`

## See Also

- `PUBLISHING.md` - Publishing quick reference
- `scripts/README.md` - Script documentation
- `.kiro/specs/ricecoder-advanced/docs/CARGO_PUBLISHING_GUIDE.md` - Complete guide
