# Git Hooks

This directory contains Git hooks to automate code quality checks.

## Available Hooks

### pre-commit

Runs before each commit to ensure code quality standards are met.

**Checks performed:**
- ✅ Rust code formatting (`cargo fmt -- --check`)
- ✅ Clippy lints (`cargo clippy -- -D warnings`)
- ✅ Project build (`cargo build`)
- ✅ JavaScript unit tests (`npm test`)
- ⚠️ Playwright E2E tests (optional, commented out by default)

## Installation

### Option 1: Configure Git to Use .githooks Directory (Recommended)

This automatically uses hooks from this directory for the entire repository:

```bash
git config core.hooksPath .githooks
```

### Option 2: Copy Hook to .git/hooks

Manually copy the hook file:

```bash
cp .githooks/pre-commit .git/hooks/pre-commit
chmod +x .git/hooks/pre-commit
```

**Note**: You'll need to manually copy again if the hook is updated.

## Verifying Installation

Test if the hook is installed correctly:

```bash
# Try making a commit (it should run the checks)
git commit --allow-empty -m "test hook"
```

You should see output like:
```
🚴 Malaga Bike Lanes - Pre-commit checks
==========================================
📝 Checking Rust code formatting...
✓ Rust code is properly formatted
...
```

## Customization

### Enable Playwright Tests

By default, Playwright E2E tests are commented out because they're slower. To enable them:

1. Edit `.githooks/pre-commit`
2. Uncomment these lines:
   ```bash
   #echo ""
   #echo "🎭 Running Playwright E2E tests..."
   #if (cd playwright-tests && npx playwright test > /dev/null 2>&1); then
   #    print_status 0 "Playwright tests passed"
   #else
   #    print_status 1 "Playwright tests failed"
   #    echo -e "${YELLOW}   Run: cd playwright-tests && npx playwright test${NC}"
   #fi
   ```

### Skipping Hooks (Not Recommended)

In rare cases where you need to skip pre-commit checks:

```bash
git commit --no-verify
```

**Warning**: Only use `--no-verify` when absolutely necessary. The checks are there to maintain code quality.

## Troubleshooting

### Hook Not Running

1. Check if the hook is executable:
   ```bash
   ls -la .githooks/pre-commit
   # Should show: -rwxr-xr-x
   ```

2. Make it executable if needed:
   ```bash
   chmod +x .githooks/pre-commit
   ```

3. Verify Git configuration:
   ```bash
   git config core.hooksPath
   # Should output: .githooks
   ```

### Checks Failing

If pre-commit checks fail:

1. Read the error messages carefully
2. Run the suggested commands to see detailed output
3. Fix the issues
4. Try committing again

Example:
```bash
# If formatting check fails
cargo fmt

# If Clippy fails
cargo clippy --all-targets --all-features -- -D warnings

# If tests fail
npm test
```

## CI/CD Integration

These same checks run in the CI/CD pipeline, so passing them locally ensures your PR will pass CI checks.

## See Also

- [CONTRIBUTING.md](../CONTRIBUTING.md) - Full contributing guidelines
- [TESTING.md](../TESTING.md) - Testing documentation
