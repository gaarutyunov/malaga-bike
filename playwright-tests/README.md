# Playwright Tests for Malaga Bike App

End-to-end tests for the Malaga Bike Lanes application using [Playwright](https://playwright.dev/).

## Test Coverage

The test suite includes 4 essential scenarios:

1. **Map Rendering & Data Loading** - Validates WebGL canvas renders and bike lanes GeoJSON data loads
2. **Zoom Controls** - Tests zoom in/out buttons functionality
3. **Location Following** - Validates map follows user location when enabled
4. **Location Button** - Tests refocusing on user location when button is clicked

## Setup

### Install Dependencies

```bash
cd playwright-tests
npm install
npx playwright install --with-deps chromium
```

## Running Tests

### Run All Tests

```bash
npm test
```

### Run in UI Mode

```bash
npm run test:ui
```

### Run in Headed Mode

```bash
npm run test:headed
```

### Debug Tests

```bash
npm run test:debug
```

## Test Structure

- `bike-app.spec.js` - Main test file with 4 essential test scenarios
- `playwright.config.js` - Test configuration (timeouts, browsers, dev server)

## Key Selectors

- `#webgl-map-container` - WebGL map container
- `#webgl-canvas` - WebGL canvas element
- `.location-button` - Location tracking button
- Zoom buttons - Selected by absolute positioning styles

## API Access

Tests access the WebGL renderer via:
- `window.malagaBikeMap` - Main API object
- `window.updateUserMarker(mapId, lat, lng)` - Update user location
- `window.malagaBikeLocationFollowEnabled` - Location follow state
- `window.malagaBikeUserLocation` - Current user location

## Continuous Integration

Tests run automatically in GitHub Actions CI/CD pipeline on pull requests and pushes to main branch.

## Troubleshooting

**Tests timeout waiting for map:**
- Ensure `dx serve` is running on port 8080
- Check that WebGL is supported in the test browser
- Verify GeoJSON data file exists at `/assets/carriles-bici.geojson`

**Canvas not found:**
- Increase timeout in test
- Check browser console for JavaScript errors
- Verify DOM is rendering correctly

## Browser Support

Tests run on:
- Chromium (headless by default in CI)

## Configuration

The test configuration (`playwright.config.js`) sets:
- 10 minute timeout for navigation (allows time for WASM build)
- Geolocation permissions granted
- Default location set to Málaga, Spain (36.7072, -4.4395)
- Dev server starts automatically on port 8080
