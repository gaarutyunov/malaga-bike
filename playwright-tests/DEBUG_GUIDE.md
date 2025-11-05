# Debug Logging Guide for Playwright Tests

This guide explains how to use the debug logging features to diagnose test freezing and hanging issues.

## Quick Start

To run tests with debug logging enabled:

```bash
cd playwright-tests
DEBUG=1 npm test
```

## What Debug Logging Captures

The debug logging system captures multiple types of events:

### 1. Test Lifecycle Events
- Test start/end with timestamps
- Test duration and status (passed/failed)
- Test names for easy identification

Example:
```
[TEST START] page loads and displays header - 2025-11-05T22:00:00.100Z
[TEST END] page loads and displays header - Status: passed - Duration: 1234ms - 2025-11-05T22:00:00.300Z
```

### 2. Browser Console Messages
All console output from the browser is captured:
- console.log() → `[BROWSER CONSOLE LOG]`
- console.warn() → `[BROWSER CONSOLE WARN]`
- console.error() → `[BROWSER CONSOLE ERROR]`
- console.info() → `[BROWSER CONSOLE INFO]`

Example:
```
[BROWSER CONSOLE LOG] App initialized successfully
[BROWSER CONSOLE WARN] Geolocation permission required
[BROWSER CONSOLE ERROR] Failed to load map tiles
```

### 3. Page Errors
JavaScript runtime errors and crashes:
- Uncaught exceptions
- Promise rejections
- Page crashes

Example:
```
[PAGE ERROR] TypeError: Cannot read property 'map' of undefined
[PAGE ERROR STACK] at Object.loadBikeLanes (app.js:123:45)
[PAGE CRASH] Page crashed! - 2025-11-05T22:00:05.000Z
```

### 4. Network Activity (DEBUG mode only)
When DEBUG=1, all network requests and responses are logged:
- HTTP requests (method + URL)
- HTTP responses (status + URL)
- Failed requests with error messages

Example:
```
[REQUEST] GET http://localhost:8080/
[RESPONSE] 200 http://localhost:8080/
[REQUEST] GET http://localhost:8080/assets/carriles-bici.geojson
[RESPONSE] 200 http://localhost:8080/assets/carriles-bici.geojson
[REQUEST FAILED] http://localhost:8080/api/missing - net::ERR_CONNECTION_REFUSED
```

### 5. Page Lifecycle Events
Key page loading milestones:
- DOMContentLoaded
- Page load complete

Example:
```
[DOM READY] DOM content loaded - 2025-11-05T22:00:00.150Z
[PAGE LOAD] Page loaded - 2025-11-05T22:00:00.250Z
```

### 6. Dialog Events
Browser dialogs (alert, confirm, prompt):

Example:
```
[DIALOG] alert: This is an alert message
[DIALOG] confirm: Are you sure?
```

### 7. Test Progress Messages
Strategic log messages at key points in tests:

Example:
```
[TEST] Navigating to page...
[TEST] Page navigation complete
[TEST] Locating header element...
[TEST] Checking header visibility...
[TEST] Header checks passed
```

## Diagnosing Test Freezing

### Scenario 1: Test Hangs During Navigation

**Symptoms:**
```
[TEST START] page loads and displays header - 2025-11-05T22:00:00.000Z
[TEST] Navigating to page...
[REQUEST] GET http://localhost:8080/
<frozen - no more output>
```

**Diagnosis:** Web server not responding or not started

**Solutions:**
1. Check if `dx serve` is running
2. Verify no compilation errors in stderr
3. Check if port 8080 is available
4. Increase webServer timeout in config

### Scenario 2: Test Hangs Waiting for Element

**Symptoms:**
```
[TEST] Page navigation complete
[TEST] Waiting for map container...
<frozen - no more output>
```

**Diagnosis:** Element selector incorrect or element never appears

**Solutions:**
1. Check `[BROWSER CONSOLE ERROR]` for JavaScript errors
2. Verify the element selector matches the HTML
3. Check if element is conditionally rendered
4. Increase timeout for element visibility

### Scenario 3: Page Loads But Elements Don't Appear

**Symptoms:**
```
[PAGE LOAD] Page loaded - 2025-11-05T22:00:00.200Z
[TEST] Waiting for footer...
<frozen - no more output>
```

**Diagnosis:** App has runtime error after initial load

**Solutions:**
1. Review `[BROWSER CONSOLE ERROR]` messages
2. Check `[PAGE ERROR]` for JavaScript exceptions
3. Verify async data loading completed
4. Check network responses for API errors

### Scenario 4: Stuck Network Request

**Symptoms:**
```
[REQUEST] GET http://localhost:8080/assets/carriles-bici.geojson
[TEST] Waiting for bike lanes...
<frozen - no more output, no [RESPONSE]>
```

**Diagnosis:** Network request never completes

**Solutions:**
1. Check if file exists and is accessible
2. Verify web server can serve static assets
3. Check for CORS issues
4. Look for connection errors in stderr

### Scenario 5: Test Times Out Completely

**Symptoms:**
```
[TEST START] map container is rendered - 2025-11-05T22:00:00.000Z
[TEST] Navigating to page...
[REQUEST] GET http://localhost:8080/
[RESPONSE] 200 http://localhost:8080/
[DOM READY] DOM content loaded - 2025-11-05T22:00:00.100Z
[PAGE LOAD] Page loaded - 2025-11-05T22:00:00.200Z
[TEST] Waiting for map container...
<30 seconds pass>
Error: Test timeout of 30000ms exceeded
```

**Diagnosis:** Element never becomes visible within timeout

**Solutions:**
1. Check if map library loads correctly
2. Verify CSS doesn't hide the element
3. Check for missing dependencies
4. Increase timeout if legitimate slow loading

## Usage Examples

### Basic Usage

Run all tests with debug logging:
```bash
DEBUG=1 npm test
```

### Headed Mode with Debug

See the browser while tests run with debug logging:
```bash
DEBUG=1 npm run test:headed
```

### Single Test with Debug

Run one test file with debug logging:
```bash
DEBUG=1 npx playwright test bike-app.spec.js
```

### Debug with Rust Server Logs

Get detailed logs from both Playwright and Dioxus server:
```bash
DEBUG=1 RUST_LOG=debug npm test
```

### UI Mode with Debug

Use Playwright UI with debug features:
```bash
DEBUG=1 npm run test:ui
```

## Understanding Debug Output

### Successful Test Flow

A successful test will show this pattern:
```
[GLOBAL SETUP] Starting Playwright tests...
[TEST START] page loads and displays header - 2025-11-05T22:00:00.000Z
[TEST] Navigating to page...
[REQUEST] GET http://localhost:8080/
[RESPONSE] 200 http://localhost:8080/
[DOM READY] DOM content loaded - 2025-11-05T22:00:00.100Z
[PAGE LOAD] Page loaded - 2025-11-05T22:00:00.200Z
[BROWSER CONSOLE LOG] App initialized
[TEST] Page navigation complete
[TEST] Locating header element...
[TEST] Checking header visibility...
[TEST] Header checks passed
[TEST END] page loads and displays header - Status: passed - Duration: 1234ms
```

### Failed Test Flow

A failed test will show errors:
```
[TEST START] bike lanes are displayed on map - 2025-11-05T22:00:00.000Z
[TEST] Navigating to page...
[RESPONSE] 200 http://localhost:8080/
[PAGE LOAD] Page loaded
[TEST] Waiting for bike lanes SVG paths...
[PAGE ERROR] Failed to load bike lanes: 404 Not Found
[BROWSER CONSOLE ERROR] Cannot read GeoJSON data
[TEST END] bike lanes are displayed on map - Status: failed - Duration: 3456ms
```

## Analyzing Gaps in Output

The timestamps help identify where delays occur:

```
[TEST] Waiting for map container... - 22:00:00.500Z
[TEST] Map container is visible - 22:00:25.600Z  ← 25 second gap!
```

This 25-second gap indicates:
- Slow map initialization
- Large JavaScript bundle loading
- Slow network response
- Heavy computation

## Tips for Effective Debugging

1. **Always start with DEBUG=1**: Get the full picture of what's happening
2. **Use headed mode**: `DEBUG=1 npm run test:headed` to see visual issues
3. **Check timestamps**: Large gaps indicate where the delay is
4. **Look for missing events**: No `[PAGE LOAD]` means page never loaded
5. **Match REQUEST with RESPONSE**: Unmatched requests indicate network issues
6. **Read browser console**: JavaScript errors often explain UI issues
7. **Check both stdout and stderr**: Server errors appear in stderr

## Disabling Debug Logging

To run tests without debug logging (for cleaner output):
```bash
npm test
```

Or explicitly disable:
```bash
DEBUG=0 npm test
```

## Customizing Debug Output

You can modify the debug logging in these files:

- `playwright.config.js` - Add/remove video, screenshot options
- `global-setup.js` - Modify global setup logging
- `bike-app.spec.js` - Add/remove test-level logging

### Example: Add Custom Log

```javascript
test("my custom test", async ({ page }) => {
  console.log('[CUSTOM] Starting my custom operation...');
  // your test code
  console.log('[CUSTOM] Custom operation complete');
});
```

## Performance Impact

Debug logging has minimal performance impact:
- Test execution time: +2-5%
- Network logging (DEBUG=1): +5-10%
- Video recording (CI): +10-20%

For CI/CD, debug logging is automatically optimized:
- Network logging only when DEBUG=1
- Videos only on failure
- Screenshots only on failure

## Troubleshooting Debug Logging Itself

If debug logging doesn't work:

1. **Check environment variable:**
   ```bash
   echo $DEBUG  # Should output "1" if set
   ```

2. **Verify global setup loads:**
   ```bash
   node -c playwright-tests/global-setup.js
   ```

3. **Check test file syntax:**
   ```bash
   node -c playwright-tests/bike-app.spec.js
   ```

4. **Test with simple example:**
   ```bash
   DEBUG=1 npx playwright test --grep "page loads"
   ```

## Additional Resources

- [Playwright Debugging Docs](https://playwright.dev/docs/debug)
- [Playwright Inspector](https://playwright.dev/docs/inspector)
- [Trace Viewer](https://playwright.dev/docs/trace-viewer)
- [Browser Developer Tools](https://playwright.dev/docs/debug#browser-developer-tools)
