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

## Troubleshooting

### Tests Timeout

If tests timeout during the first run:
- Increase timeout in `playwright.config.js`
- Wait for Rust compilation to complete (can take 5-10 minutes)
- Set `reuseExistingServer: true` for development

### Map Elements Not Found

- Increase `waitForTimeout` before checking for map elements
- Ensure Leaflet CSS and JS are loaded in `index.html`
- Check browser console for JavaScript errors

### Geolocation Tests Fail

- Verify permissions are granted with `context.grantPermissions()`
- Use `context.setGeolocation()` before navigating to the page
- Check that geolocation feature flags are enabled in `Cargo.toml`

### Port Already in Use

If port 8080 is busy:
- Change port in `playwright.config.js` and test files
- Kill existing processes: `lsof -ti:8080 | xargs kill`
- Use `reuseExistingServer: true` to reuse running instances

### Navigation Freezes or Hangs

If tests hang when navigating to pages:
- Ensure `dx serve` is properly installed and working
- Check that the `webServer.url` property is set in `playwright.config.js`
- The URL check ensures the server responds with HTTP 200 before tests start
- Reduce `navigationTimeout` to fail faster (currently set to 60 seconds)
- Enable debug logging in the first test to see what's happening
- Verify `stdout: "ignore"` is set to prevent buffer overflow from dev server output

The tests use a `navigateToApp()` helper function that:
- Sets `waitUntil: 'domcontentloaded'` for faster page loads
- Has a 60-second timeout per navigation
- Can enable detailed request/response logging for debugging
- Provides consistent error handling across all tests

## Debugging

### Enable Verbose Logging

To see detailed request/response logs during test execution, the first test has logging enabled by default. You can enable it for other tests by modifying the `navigateToApp()` call:

```javascript
// Enable logging for a specific test
await navigateToApp(page, true);
```

This will log:
- All HTTP requests (method and URL)
- All HTTP responses (status and URL)
- Browser console messages
- Page errors
- Failed requests with error details

### Investigate Hanging Tests

If a test hangs:

1. **Run with headed mode** to see what's happening:
   ```bash
   npx playwright test --headed --timeout=120000
   ```

2. **Check the webServer logs**:
   - stderr is piped by default and will show errors
   - stdout is ignored to prevent buffer overflow

3. **Verify server is responding**:
   ```bash
   # In a separate terminal, start the server manually
   cd ..
   dx serve --port 8080
   
   # In another terminal, test the URL
   curl http://127.0.0.1:8080
   ```

4. **Use Playwright trace viewer**:
   - Traces are retained on failure automatically
   - View with: `npx playwright show-trace trace.zip`

### Common Issues and Solutions

| Issue | Solution |
|-------|----------|
| Tests hang at `page.goto()` | Check webServer is starting correctly; ensure URL check is enabled |
| Navigation timeout | Increase `navigationTimeout` in config or check server performance |
| Server buffer overflow | Keep `stdout: "ignore"` in webServer config |
| Server not ready | Use `url` property instead of `port` for HTTP 200 check |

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
