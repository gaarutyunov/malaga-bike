# Playwright Tests for Malaga Bike App

This directory contains end-to-end tests for the Malaga Bike Lanes application using [Playwright](https://playwright.dev/).

## Overview

The test suite covers:
- ✅ Basic UI rendering and layout
- ✅ Map display and interactions
- ✅ Bike lanes data loading and display
- ✅ Geolocation functionality
- ✅ Error handling
- ✅ Responsive design
- ✅ Styling validation

## Prerequisites

Before running the tests, ensure you have:

1. **Node.js** (v18 or higher) and npm installed
2. **Dioxus CLI** installed: `cargo install dioxus-cli`
3. **Rust** toolchain with wasm32 target: `rustup target add wasm32-unknown-unknown`

## Setup

### 1. Install Dependencies

Navigate to the `playwright-tests` directory and install npm packages:

```bash
cd playwright-tests
npm install
```

### 2. Install Playwright Browsers

Install the required browser binaries:

```bash
npx playwright install --with-deps
```

This will download Chromium and install system dependencies needed for browser automation.

## Running Tests

### Run All Tests

```bash
npm test
# or
npx playwright test
```

### Run Tests with UI Mode (Recommended for Development)

UI mode provides a visual interface to run and debug tests:

```bash
npm run test:ui
# or
npx playwright test --ui
```

### Run Tests in Headed Mode

See the browser while tests run:

```bash
npm run test:headed
# or
npx playwright test --headed
```

### Run Specific Test File

```bash
npx playwright test bike-app.spec.js
```

### Run Tests in Debug Mode

Step through tests with debugging tools:

```bash
npm run test:debug
# or
npx playwright test --debug
```

### View Test Report

After running tests, view the HTML report:

```bash
npm run report
# or
npx playwright show-report
```

## Test Structure

### Test Files

- **`bike-app.spec.js`** - Main test suite covering all application features

### Test Suites

The test file is organized into logical suites:

1. **Basic UI** - Header, footer, loading states, page title
2. **Map Display** - Map container, controls, tiles
3. **Bike Lanes** - Data loading, display, count verification
4. **Geolocation** - Location tracking, marker display, coordinates
5. **Error Handling** - Network errors, permission denial
6. **Styling** - CSS, gradients, responsive design
7. **Interactions** - Zoom controls, map panning

### Test IDs

The application uses semantic IDs for reliable test selection:

- `#app-container` - Main application container
- `#app-header` - Application header
- `#app-title` - Main title heading
- `#user-location` - User location display
- `#loading-indicator` - Loading state indicator
- `#error-message` - Error message display
- `#map-container` - Map container div
- `#stats-footer` - Statistics footer

## Configuration

### `playwright.config.js`

Key configuration settings:

```javascript
{
  testDir: ".",                    // Test files location
  fullyParallel: true,             // Run tests in parallel
  timeout: 10 * 60 * 1000,         // 10 minute timeout
  retries: process.env.CI ? 2 : 0, // Retry on CI
  workers: process.env.CI ? 1 : undefined,

  webServer: {
    command: 'dx serve --port 8080',  // Start dev server
    port: 8080,
    timeout: 10 * 60 * 1000,
    reuseExistingServer: !process.env.CI,
  }
}
```

### Timeout Configuration

Tests use generous timeouts to accommodate:
- Rust compilation (first run can be slow)
- Map tile loading
- API data fetching
- WASM initialization

## Writing New Tests

### Best Practices

1. **Use Test IDs**: Prefer `#id` selectors over CSS classes or text
2. **Wait for Elements**: Use `await expect().toBeVisible()` with timeouts
3. **Handle Async Operations**: Allow time for API calls and rendering
4. **Mock Geolocation**: Use `context.setGeolocation()` for consistent tests
5. **Test User Flows**: Simulate real user interactions
6. **Group Related Tests**: Use `test.describe()` blocks

### Example Test

```javascript
test("displays bike lanes on map", async ({ page }) => {
  await page.goto("http://localhost:8080");

  // Wait for data to load
  await page.waitForTimeout(5000);

  // Use specific ID selector
  const footer = page.locator("#stats-footer");
  await expect(footer).toBeVisible({ timeout: 30000 });
  await expect(footer).toContainText("bike lanes loaded");
});
```

### Geolocation Testing

Mock geolocation for predictable tests:

```javascript
test("shows user location", async ({ page, context }) => {
  // Grant permissions
  await context.grantPermissions(["geolocation"]);

  // Set mock location (Malaga center)
  await context.setGeolocation({
    latitude: 36.7213,
    longitude: -4.4214
  });

  await page.goto("http://localhost:8080");

  const location = page.locator("#user-location");
  await expect(location).toBeVisible({ timeout: 10000 });
});
```

## Debug Logging

The test suite includes comprehensive debug logging to help diagnose issues like test freezing or hanging.

### Enable Debug Logging

Run tests with full debug output:

```bash
DEBUG=1 npm test
```

This enables:
- Browser console message capture
- Network request/response logging (detailed)
- Page lifecycle events (load, DOMContentLoaded)
- Page errors and crashes
- Test start/end timestamps with duration
- Request failures and error details

### Debug Output Example

```
[GLOBAL SETUP] Starting Playwright tests...
[GLOBAL SETUP] Timestamp: 2025-11-05T22:00:00.000Z
[TEST START] page loads and displays header - 2025-11-05T22:00:00.100Z
[TEST] Navigating to page...
[REQUEST] GET http://localhost:8080/
[RESPONSE] 200 http://localhost:8080/
[DOM READY] DOM content loaded - 2025-11-05T22:00:00.200Z
[PAGE LOAD] Page loaded - 2025-11-05T22:00:00.300Z
[BROWSER CONSOLE LOG] App initialized
[TEST] Page navigation complete
[TEST] Locating header element...
[TEST] Checking header visibility...
[TEST END] page loads and displays header - Status: passed - Duration: 1234ms
```

### Debugging Hanging/Freezing Tests

If tests hang or freeze:

1. **Run with debug logging and headed mode:**
   ```bash
   DEBUG=1 npm run test:headed
   ```

2. **Check the last log message** to identify where the test stopped

3. **Look for indicators:**
   - Missing page events (no `[PAGE LOAD]` or `[DOM READY]`)
   - Stuck network requests (`[REQUEST]` without matching `[RESPONSE]`)
   - Long gaps between log messages (timestamps show the gap)
   - `[PAGE ERROR]` or `[PAGE CRASH]` messages
   - `[REQUEST FAILED]` for network issues

4. **Check web server output:**
   - stderr is captured from the dev server
   - Look for Rust compilation errors or panics
   - Check for port conflicts

### Additional Debug Options

**Enable Rust/Dioxus server logging:**

```bash
DEBUG=1 RUST_LOG=debug npm test
```

**Use Playwright Inspector for step-by-step debugging:**

```bash
npm run test:debug
```

This opens the Playwright Inspector where you can:
- Step through test actions one at a time
- View page state at each step
- Inspect DOM elements live
- See network requests as they happen
- Set breakpoints in test code

### Debug Log Types

The debug logging captures several event types:

| Event Type | Description | When to Use |
|------------|-------------|-------------|
| `[TEST START]` / `[TEST END]` | Test lifecycle with timestamps | Track test duration and status |
| `[TEST]` | Inline test progress logs | See exact step where test hangs |
| `[BROWSER CONSOLE]` | Browser console.log/warn/error | Debug JavaScript issues |
| `[PAGE ERROR]` | Uncaught JavaScript errors | Find runtime errors |
| `[PAGE CRASH]` | Browser page crashes | Diagnose severe issues |
| `[REQUEST]` / `[RESPONSE]` | Network activity (DEBUG mode only) | Track API calls and resources |
| `[REQUEST FAILED]` | Failed network requests | Find network issues |
| `[PAGE LOAD]` / `[DOM READY]` | Page lifecycle milestones | Verify page loaded correctly |
| `[DIALOG]` | Alert/confirm/prompt dialogs | Handle unexpected popups |

### Troubleshooting with Debug Logs

**Problem: Test hangs after navigation**
```
[TEST] Navigating to page...
[REQUEST] GET http://localhost:8080/
<frozen - no more output>
```
→ Web server not responding. Check if dx serve is running and no compilation errors.

**Problem: Test hangs waiting for element**
```
[TEST] Waiting for map container...
<frozen - no more output>
```
→ Element selector might be wrong or element never appears. Check browser console for JS errors.

**Problem: Page loads but elements don't appear**
```
[PAGE LOAD] Page loaded
[TEST] Waiting for footer...
<frozen - no more output>
```
→ App might have runtime error. Check `[BROWSER CONSOLE ERROR]` and `[PAGE ERROR]` logs.

## Troubleshooting

### Tests Timeout

If tests timeout during the first run:
- Increase timeout in `playwright.config.js`
- Wait for Rust compilation to complete (can take 5-10 minutes)
- Set `reuseExistingServer: true` for development
- Enable debug logging to see where timeout occurs: `DEBUG=1 npm test`

### Map Elements Not Found

- Increase `waitForTimeout` before checking for map elements
- Ensure Leaflet CSS and JS are loaded in `index.html`
- Check browser console for JavaScript errors
- Use debug logging to see if page loads correctly

### Geolocation Tests Fail

- Verify permissions are granted with `context.grantPermissions()`
- Use `context.setGeolocation()` before navigating to the page
- Check that geolocation feature flags are enabled in `Cargo.toml`

### Port Already in Use

If port 8080 is busy:
- Change port in `playwright.config.js` and test files
- Kill existing processes: `lsof -ti:8080 | xargs kill`
- Use `reuseExistingServer: true` to reuse running instances

### Tests Hang or Freeze

1. Run with debug mode: `DEBUG=1 npm run test:headed`
2. Check console output to identify where test stopped
3. Look for missing page events or stuck network requests
4. Review stderr output from the web server
5. Check for JavaScript errors in browser console

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Playwright Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Setup Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
          target: wasm32-unknown-unknown

      - name: Install Dioxus CLI
        run: cargo install dioxus-cli

      - name: Setup Node
        uses: actions/setup-node@v3
        with:
          node-version: '18'

      - name: Install dependencies
        working-directory: playwright-tests
        run: |
          npm ci
          npx playwright install --with-deps

      - name: Run Playwright tests
        working-directory: playwright-tests
        run: npx playwright test

      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v3
        with:
          name: playwright-report
          path: playwright-tests/playwright-report/
```

## Resources

- [Playwright Documentation](https://playwright.dev/docs/intro)
- [Dioxus Testing Guide](https://dioxuslabs.com/learn/0.6/cookbook/testing/)
- [Best Practices](https://playwright.dev/docs/best-practices)
- [Selectors Guide](https://playwright.dev/docs/selectors)
- [Debugging Tests](https://playwright.dev/docs/debug)

## Test Coverage

Current test coverage includes:

- ✅ 20+ test cases
- ✅ UI rendering and layout
- ✅ Map functionality
- ✅ Data loading and display
- ✅ Geolocation with mocking
- ✅ Error scenarios
- ✅ Responsive design
- ✅ User interactions

## Contributing

When adding new features:

1. Add test IDs to new UI elements
2. Write tests covering happy path and error cases
3. Ensure tests pass locally before committing
4. Update this README if adding new test patterns
