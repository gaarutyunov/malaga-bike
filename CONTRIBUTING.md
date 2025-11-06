# Contributing to Malaga Bike Lanes

Thank you for contributing! This guide will help you understand how to contribute effectively to the Malaga Bike Lanes project.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Workflow](#development-workflow)
- [Code Quality Requirements](#code-quality-requirements)
- [Test Requirements](#test-requirements)
- [Pull Request Process](#pull-request-process)
- [Claude PR Review Guidelines](#claude-pr-review-guidelines)

## Code of Conduct

Be respectful, inclusive, and professional in all interactions.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/your-username/malaga-bike.git`
3. **Set up Git hooks** (HIGHLY RECOMMENDED):
   ```bash
   # Configure Git to use the .githooks directory
   git config core.hooksPath .githooks

   # Verify the hook is executable
   chmod +x .githooks/pre-commit
   ```
   This enables automatic code quality checks before each commit.

4. Install dependencies:
   ```bash
   # Install Rust dependencies
   cargo build

   # Install JavaScript test dependencies
   npm install

   # Install Playwright dependencies
   cd playwright-tests && npm install && npx playwright install --with-deps
   ```

### Why Set Up Git Hooks?

The pre-commit hook automatically runs code quality checks before each commit:
- ✅ Formats Rust code with `cargo fmt`
- ✅ Runs Clippy lints
- ✅ Verifies the project builds
- ✅ Runs JavaScript unit tests

This catches issues early and ensures your commits meet project standards. See [.githooks/README.md](.githooks/README.md) for more details.

## Development Workflow

1. Create a feature branch: `git checkout -b feature/your-feature-name`
2. Make your changes
3. **Write tests for new functionality** (see [Test Requirements](#test-requirements))
4. **Run code quality checks** (see [Code Quality Requirements](#code-quality-requirements))
5. Run all tests locally
6. Commit your changes
7. Push to your fork
8. Open a Pull Request

### Before Every Commit

**MANDATORY**: Run these checks before committing:

```bash
# Format Rust code
cargo fmt

# Run Clippy (Rust linter)
cargo clippy -- -D warnings

# Run JavaScript tests
npm test

# Run E2E tests
cd playwright-tests && npx playwright test
```

**All checks must pass** before pushing your changes.

## Code Quality Requirements

### Rust Code Quality

All Rust code **MUST** pass the following checks before being pushed:

#### 1. Code Formatting (`cargo fmt`)

**MANDATORY**: All Rust code must be formatted using `rustfmt`.

```bash
# Check if code is formatted (CI will run this)
cargo fmt -- --check

# Format code automatically
cargo fmt
```

**Why?**: Consistent formatting improves readability and reduces merge conflicts.

#### 2. Clippy Lints (`cargo clippy`)

**MANDATORY**: All Rust code must pass Clippy with no warnings.

```bash
# Run Clippy with warnings as errors
cargo clippy -- -D warnings

# Run Clippy on all targets
cargo clippy --all-targets --all-features -- -D warnings
```

**Required**: Fix all Clippy warnings before pushing. Clippy catches:
- Common mistakes and bugs
- Performance issues
- Non-idiomatic code
- Potential panics

**Common Clippy Categories**:
- `clippy::all` - All default lints (enabled)
- `clippy::correctness` - Code correctness issues (deny)
- `clippy::perf` - Performance issues
- `clippy::style` - Style issues
- `clippy::pedantic` - Extra pedantic lints (optional)

#### 3. Build Verification

Ensure the project builds without errors:

```bash
# Build for development
cargo build

# Build for WASM target (required for this project)
cargo build --target wasm32-unknown-unknown

# Build with all features
cargo build --all-features
```

### JavaScript Code Quality

While we don't currently enforce ESLint, ensure your JavaScript code:
- Follows existing code style
- Passes all Jest tests
- Has no console errors or warnings

### Pre-Push Checklist

**MANDATORY** - Run before every `git push`:

```bash
# 1. Format Rust code
cargo fmt

# 2. Check formatting (verify)
cargo fmt -- --check

# 3. Run Clippy
cargo clippy --all-targets --all-features -- -D warnings

# 4. Build project
cargo build

# 5. Run JavaScript tests
npm test

# 6. Run E2E tests (optional but recommended)
cd playwright-tests && npx playwright test
```

### Setting Up Pre-Commit Hooks (Recommended)

Automate these checks using Git hooks. We provide a pre-commit hook in `.githooks/pre-commit`.

**To enable the pre-commit hook:**

```bash
# Configure Git to use the .githooks directory
git config core.hooksPath .githooks

# Verify the hook is executable
chmod +x .githooks/pre-commit
```

**What the hook does:**
- ✅ Checks Rust code formatting (`cargo fmt -- --check`)
- ✅ Runs Clippy lints (`cargo clippy -- -D warnings`)
- ✅ Verifies project builds (`cargo build`)
- ✅ Runs JavaScript unit tests (`npm test`)

See [.githooks/README.md](.githooks/README.md) for more details and customization options.

### CI/CD Enforcement

The CI pipeline will automatically enforce these requirements:
- ✅ `cargo fmt -- --check` - Verify formatting
- ✅ `cargo clippy -- -D warnings` - No warnings allowed
- ✅ `cargo build` - Project must build
- ✅ `npm test` - All JavaScript tests must pass
- ✅ Playwright tests - E2E tests must pass

**PRs will not be merged if any of these checks fail.**

## Test Requirements

### Testing Philosophy

Every new feature or bug fix **MUST** include appropriate tests. We maintain three types of tests:

1. **JavaScript Unit Tests** - Fast, isolated function testing (Jest)
2. **End-to-End Tests** - Complete user workflow testing (Playwright)
3. **Integration Tests** - Component interaction testing

### When to Add Tests

- **New Features**: Add unit tests for new functions and E2E tests for new user workflows
- **Bug Fixes**: Add regression tests to prevent the bug from reoccurring
- **Refactoring**: Ensure existing tests pass; add missing coverage
- **API Changes**: Update tests to reflect new behavior

### Test Coverage Standards

- Unit tests should cover:
  - ✅ Happy path (normal use cases)
  - ✅ Edge cases (boundary values, empty inputs)
  - ✅ Error cases (null, undefined, invalid inputs)
  - ✅ Integration points (how functions work together)

- E2E tests should cover:
  - ✅ Critical user workflows
  - ✅ UI interactions
  - ✅ Error states visible to users

### Running Tests

```bash
# Run JavaScript unit tests
npm test

# Run unit tests with coverage
npm run test:coverage

# Run E2E tests
cd playwright-tests
npx playwright test

# Run E2E tests with UI
npx playwright test --ui
```

### Test File Organization

- Unit tests: `__tests__/*.test.js`
- E2E tests: `playwright-tests/tests/*.spec.ts`

See [TESTING.md](TESTING.md) for detailed testing documentation.

## Pull Request Process

### Before Submitting

1. ✅ **Run `cargo fmt`** - Format all Rust code
2. ✅ **Run `cargo clippy`** - Fix all Clippy warnings (`cargo clippy -- -D warnings`)
3. ✅ **Run `cargo build`** - Ensure project builds successfully
4. ✅ **Review your own code** - Check for obvious issues
5. ✅ **Run all tests locally** - Ensure they pass (both npm test and Playwright)
6. ✅ **Add/update tests** - For any new functionality or bug fixes
7. ✅ **Update documentation** - README, TESTING.md, or inline comments as needed
8. ✅ **Check test coverage** - Run `npm run test:coverage` and ensure adequate coverage
9. ✅ **Review test cases** - Ensure tests are comprehensive and meaningful

### PR Description

Your PR description should include:

- **Summary**: What does this PR do?
- **Changes**: List of key changes
- **Test Coverage**: Description of new/updated tests
- **Breaking Changes**: Any breaking changes?
- **Related Issues**: Link to related issues

### Test Checklist for PRs

Include this checklist in your PR description:

```markdown
## Test Coverage

- [ ] Added unit tests for new functions
- [ ] Added E2E tests for new user workflows
- [ ] Updated existing tests for modified behavior
- [ ] All tests pass locally
- [ ] Test coverage is adequate (check with `npm run test:coverage`)
- [ ] Tests cover edge cases and error scenarios
- [ ] Test descriptions are clear and descriptive
```

## Claude PR Review Guidelines

**For AI-assisted development with Claude:**

When Claude (or any AI assistant) is reviewing or creating PRs, it **MUST** follow these guidelines:

### 1. Automatic Test Review

For **EVERY PR**, Claude must:

1. **Analyze the changes**:
   - Identify all modified functions, components, and workflows
   - Determine what new functionality has been added
   - Identify what existing behavior has changed

2. **Review existing tests**:
   - Check if tests exist for the modified code
   - Verify if existing tests adequately cover the changes
   - Identify gaps in test coverage

3. **Propose new test cases**:
   - For each new function or feature, propose specific unit tests
   - For new user-facing features, propose E2E test scenarios
   - For bug fixes, propose regression tests

### 2. Test Case Requirements

When proposing or creating test cases, Claude must ensure:

- **Clear test descriptions** - Each test name should clearly state what is being tested
- **Comprehensive coverage**:
  - Normal/happy path scenarios
  - Edge cases (boundary values, empty inputs, etc.)
  - Error cases (null, undefined, invalid data)
  - Integration scenarios (how functions interact)

- **Proper test structure**:
  ```javascript
  describe('Feature/Function Name', () => {
    describe('specificFunction', () => {
      test('should handle normal case', () => { ... });
      test('should handle edge case: empty input', () => { ... });
      test('should handle error case: null input', () => { ... });
    });
  });
  ```

### 3. Test Review Process

Claude's test review process should follow these steps:

#### Step 1: Inventory Changes
```
1. List all modified files
2. Identify new/modified functions
3. Identify new/modified UI components
4. Identify new user workflows
```

#### Step 2: Map to Test Files
```
1. Locate corresponding test files
2. Check if tests exist for modified code
3. Identify which test file(s) need updates
```

#### Step 3: Assess Coverage
```
1. Do tests cover the new functionality?
2. Do tests cover edge cases?
3. Do tests cover error scenarios?
4. Are there integration tests if needed?
```

#### Step 4: Propose Additions
```
1. List specific test cases to add
2. Identify which test file each should go in
3. Provide rationale for each test case
```

#### Step 5: Implement Tests
```
1. Add the proposed test cases
2. Run tests to verify they work
3. Update test documentation if needed
```

### 4. Example Test Review

**Scenario**: PR adds a new function `calculateRouteDistance(route)` to `assets/routing.js`

**Claude's Review Should Include**:

```markdown
## Test Review for PR: Add route distance calculation

### Changes Analysis
- New function: `calculateRouteDistance(route)` in `assets/routing.js`
- Calculates total distance of a bike route
- Used in route summary display

### Existing Test Coverage
- No existing tests found for this function
- Related tests exist in `__tests__/distance-calculations.test.js`

### Required Test Cases

#### Unit Tests (add to `__tests__/distance-calculations.test.js`)

1. **Normal Cases**:
   - ✅ `should calculate distance for route with 2 points`
   - ✅ `should calculate distance for route with multiple points`
   - ✅ `should handle route with many segments`

2. **Edge Cases**:
   - ✅ `should return 0 for route with 1 point`
   - ✅ `should return 0 for empty route`
   - ✅ `should handle route with duplicate consecutive points`

3. **Error Cases**:
   - ✅ `should handle null route gracefully`
   - ✅ `should handle undefined route gracefully`
   - ✅ `should handle route with invalid coordinates`

4. **Integration Cases**:
   - ✅ `should work with GeoJSON LineString format`
   - ✅ `should work with GeoJSON MultiLineString format`

#### E2E Tests (add to `playwright-tests/tests/routing.spec.ts`)

1. ✅ `should display route distance in route summary`
2. ✅ `should update distance when route changes`

### Test Implementation Status
- [ ] Unit tests added
- [ ] E2E tests added
- [ ] Tests pass locally
- [ ] Coverage verified
```

### 5. Mandatory Review Comments

For every PR, Claude must include a **Test Coverage Review** section that includes:

- ✅ Summary of what was changed
- ✅ List of test files reviewed
- ✅ Assessment of current test coverage
- ✅ List of new test cases added (with file locations)
- ✅ Confirmation that tests pass
- ✅ Coverage metrics (if applicable)

### 6. Blocking Issues

Claude should flag these as blocking issues requiring attention:

- ❌ **No tests for new functionality**
- ❌ **Tests are failing**
- ❌ **Coverage decreased significantly**
- ❌ **Missing edge case coverage**
- ❌ **Missing error case coverage**

### 7. Test Documentation

When adding new test files or significant test coverage, Claude must:

1. Update `TESTING.md` with new test descriptions
2. Update test count statistics
3. Add examples of new test patterns if applicable
4. Document any new testing utilities or helpers

## Questions?

If you have questions about contributing or testing requirements, please:

- Review [TESTING.md](TESTING.md) for detailed testing documentation
- Open an issue for discussion
- Contact the maintainers

Thank you for contributing to Malaga Bike Lanes! 🚴
