# JavaScript Unit Tests

This directory contains comprehensive unit tests for the JavaScript functions in the Malaga Bike Lanes application.

## Overview

The test suite uses **Jest** as the testing framework and covers the following areas:

- **Distance Calculations** - Haversine distance formula and geometry calculations
- **Search Functions** - Place search, coordinate validation, and address formatting
- **Graph & Routing** - Bike lane graph construction and routing algorithms
- **UI Functions** - DOM manipulation and user interface components

## Test Files

### `__tests__/distance-calculations.test.js`

Tests for pure mathematical and geometry functions from `assets/draw-bike-lanes.js`:

- **`calculateDistance(coord1, coord2)`** - Haversine formula for calculating distance between coordinates
  - Basic distance calculations
  - Symmetric property verification
  - Edge cases (zero distance, long distances, equator/meridian crossing)

- **`calculateGeometryLength(geometry)`** - Calculate total length of GeoJSON geometries
  - LineString geometries
  - MultiLineString geometries
  - Empty geometries

- **`formatLength(meters)`** - Format distances for display
  - Meter formatting (< 1000m)
  - Kilometer formatting (>= 1000m)
  - Rounding behavior

**Test Count:** 27 tests

---

### `__tests__/search-functions.test.js`

Tests for search and place selection functionality from `assets/search.js`:

- **`displayMalagaResults(features)`** - Display search results in the UI
  - Correct DOM structure creation
  - Multiple results handling
  - Missing properties handling

- **`displayNoResults()`** - Show "no results" message
  - Container clearing
  - Message display

- **`validateCoordinates(lng, lat)`** - Validate geographic coordinates
  - Valid coordinate ranges (-180 to 180, -90 to 90)
  - NaN/undefined/null rejection
  - Boundary value testing

- **`formatAddress(properties)`** - Format addresses from API data
  - Complete address formatting
  - Missing field handling
  - Whitespace handling

- **Debounce functionality** - Ensures search is debounced properly

**Test Count:** 25+ tests

---

### `__tests__/graph-routing.test.js`

Tests for graph construction and routing algorithms from `assets/draw-bike-lanes.js`:

- **`getLaneEndpoints(feature)`** - Extract endpoints from GeoJSON features
  - LineString endpoint extraction
  - MultiLineString endpoint extraction
  - Single-point and two-point handling

- **`lanesAreConnected(lane1, lane2)`** - Detect if two lanes are connected
  - Shared endpoint detection
  - Threshold-based connection detection
  - Various connection scenarios (start-to-start, end-to-end, etc.)

- **`vertexKey(lng, lat)`** - Create unique vertex identifiers
  - Coordinate rounding (4 decimal places ≈ 10m precision)
  - Consistency and uniqueness
  - Edge cases (zeros, negatives, large values)

- **`findNearVertex(lng, lat, vertices, threshold)`** - Find nearby vertices
  - Exact match finding
  - Threshold-based matching
  - Empty vertex set handling

- **`euclideanDistance(coord1, coord2)`** - Calculate Euclidean distance
  - Basic calculations
  - Symmetric property
  - Small distance accuracy

**Test Count:** 35+ tests

---

### `__tests__/ui-functions.test.js`

Tests for UI components and DOM manipulation:

- **`setActiveControlButton(button)`** - Manage active control button state
  - Button activation
  - Deactivation of other buttons
  - Null/undefined handling

- **`CustomZoomControl` class** - Map control widget
  - Container creation
  - Map reference storage
  - Proper cleanup on remove

- **`createControlButton(ariaLabel, iconSrc)`** - Create control button elements
  - Correct DOM structure
  - Accessibility attributes
  - Icon configuration

- **Search result creation** - DOM element generation
  - Result item structure
  - Special character handling
  - Empty string handling

- **Modal interactions** - Modal closing behavior

**Test Count:** 25+ tests

---

## Running Tests

### Install Dependencies

```bash
npm install
```

### Run All Tests

```bash
npm test
```

### Run Tests in Watch Mode

```bash
npm run test:watch
```

### Run Tests with Coverage

```bash
npm run test:coverage
```

### Run Tests in Verbose Mode

```bash
npm run test:verbose
```

## Test Coverage

The test suite provides comprehensive coverage of:

- ✅ **Pure utility functions** (distance calculations, formatting)
- ✅ **Coordinate validation** (range checking, type validation)
- ✅ **Graph algorithms** (endpoint detection, connectivity, vertex management)
- ✅ **DOM manipulation** (element creation, attribute setting)
- ✅ **Edge cases** (empty inputs, null/undefined, boundary values)

### Coverage Reports

After running `npm run test:coverage`, you can view detailed coverage reports:

- **Terminal output** - Summary statistics
- **HTML report** - Open `coverage/index.html` in a browser
- **LCOV report** - Available in `coverage/lcov.info`

## Test Structure

Each test file follows this structure:

```javascript
/**
 * @jest-environment jsdom
 */

const { describe, test, expect, beforeEach } = require('@jest/globals');

// Function implementations for testing
function functionToTest() { ... }

describe('Feature Area', () => {
    beforeEach(() => {
        // Setup code
    });

    describe('functionToTest', () => {
        test('should handle basic case', () => {
            const result = functionToTest(input);
            expect(result).toBe(expectedOutput);
        });

        test('should handle edge case', () => {
            // Edge case testing
        });
    });
});
```

## Key Testing Principles

1. **Pure Function Testing** - Functions are extracted and tested in isolation
2. **Edge Case Coverage** - Null, undefined, empty, boundary values
3. **DOM Testing** - Uses jsdom environment for browser API simulation
4. **Clear Descriptions** - Test names clearly describe what is being tested
5. **Comprehensive Assertions** - Multiple assertions per function behavior

## Integration with E2E Tests

These unit tests complement the existing Playwright E2E tests in `playwright-tests/`:

- **Unit Tests** - Fast, isolated function testing
- **E2E Tests** - Full application workflow testing with real browser

Both test suites work together to provide comprehensive test coverage:

- Unit tests catch logic errors early
- E2E tests verify complete user workflows

## CI/CD Integration

### GitHub Actions Workflow

The project includes an automated GitHub Actions workflow that runs on every push and pull request.

**Workflow file:** `.github/workflows/javascript-tests.yml`

**Features:**
- ✅ Runs tests on multiple Node.js versions (18.x, 20.x)
- ✅ Generates and uploads coverage reports
- ✅ Displays coverage summary in workflow results
- ✅ Caches npm dependencies for faster builds
- ✅ Provides clear pass/fail status with emojis

**Triggers:**
- Push to `main`, `master`, or `develop` branches
- Pull requests targeting these branches
- Manual workflow dispatch

**Viewing Results:**
1. Navigate to the **Actions** tab in GitHub
2. Select **JavaScript Unit Tests** workflow
3. View test results and coverage reports
4. Download coverage artifacts (retained for 30 days)

**Status Badge:**
Add to your README to show test status:
```markdown
![JavaScript Tests](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml/badge.svg)
```

### Local CI Simulation

Test locally to match CI environment:

```bash
# Clean install (matches CI)
npm ci

# Run tests
npm test

# Generate coverage reports
npm run test:coverage
```

### Exit Codes

- `0` - All tests passed
- `1` - One or more tests failed

## Best Practices

When adding new tests:

1. **Test pure functions first** - Easier to test and maintain
2. **Mock external dependencies** - MapLibre, fetch, etc.
3. **Use descriptive test names** - Clearly state what is being tested
4. **Test edge cases** - Empty, null, undefined, boundary values
5. **Keep tests focused** - One behavior per test
6. **Use beforeEach for setup** - Keep tests independent

## Contributing Tests

When contributing to this project, **all PRs must include appropriate test coverage** for new features and bug fixes.

### Test Requirements for PRs

- ✅ New features must include both unit tests and E2E tests
- ✅ Bug fixes must include regression tests
- ✅ Tests must cover happy path, edge cases, and error scenarios
- ✅ All tests must pass before PR approval
- ✅ Test coverage should not decrease

### For Contributors and AI Reviewers

See [CONTRIBUTING.md](CONTRIBUTING.md) for comprehensive guidelines on:
- Test requirements for PRs
- Test review process
- **Claude/AI test review guidelines** - Specific instructions for automated test review
- Test coverage standards
- Test documentation requirements

**Important**: If using Claude or other AI assistants for development, ensure they follow the [Claude PR Review Guidelines](CONTRIBUTING.md#claude-pr-review-guidelines) which require:
- Automatic test review for every PR
- Identification of test coverage gaps
- Proposal and implementation of new test cases
- Comprehensive test documentation

## Mocking Guidelines

### DOM Mocking

```javascript
beforeEach(() => {
    document.body.innerHTML = '<div id="container"></div>';
});
```

### Global Object Mocking

```javascript
global.window.someGlobalVar = null;
global.maplibregl = { ... };
```

### Function Mocking

```javascript
const mockFunction = jest.fn();
mockFunction.mockReturnValue('result');
```

## Debugging Tests

### Run Single Test File

```bash
npx jest __tests__/distance-calculations.test.js
```

### Run Single Test

```bash
npx jest -t "calculates distance between two points correctly"
```

### Debug Mode

```bash
node --inspect-brk node_modules/.bin/jest --runInBand
```

## Future Improvements

Potential areas for expansion:

- [ ] Add tests for async functions (fetch, API calls)
- [ ] Mock MapLibre GL JS for map initialization tests
- [ ] Add snapshot tests for complex DOM structures
- [ ] Add performance benchmarks for routing algorithms
- [ ] Increase coverage to 100%

## Resources

- [Jest Documentation](https://jestjs.io/docs/getting-started)
- [Testing Best Practices](https://github.com/goldbergyoni/javascript-testing-best-practices)
- [jsdom Documentation](https://github.com/jsdom/jsdom)

## Questions?

For questions about the test suite, please open an issue or contact the development team.
