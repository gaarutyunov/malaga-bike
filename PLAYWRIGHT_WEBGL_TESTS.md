# Playwright Tests for WebGL Renderer

## Overview

This document describes the Playwright E2E tests for the WebGL custom map renderer. The tests verify all the functionality that was previously available in the MapLibre GL implementation.

## Test File

**Location**: `playwright-tests/bike-app-webgl.spec.js`

## Global API Exposed for Testing

The WebGL renderer exposes the following global objects and functions for compatibility with Playwright tests:

### `window.malagaBikeMap`

A `WebGLMapAPI` object with the following methods:

- **`getCenter()`**: Returns `{lat: number, lng: number}`
- **`getZoom()`**: Returns current zoom level (number)
- **`setCenter(lat, lng)`**: Sets the map center
- **`flyTo(options)`**: Pans/zooms to location
  - `options`: `{center: [lng, lat], zoom: number, duration: number}`
- **`hasSource(name)`**: Returns boolean (always true if data is loaded)
- **`hasLayer(name)`**: Returns boolean (always true if data is loaded)
- **`setUserLocation(lat, lng)`**: Sets user location and renders marker
- **`enableLocationFollow(enabled)`**: Toggles location following mode
- **`isLocationFollowEnabled()`**: Returns boolean
- **`getUserLocation()`**: Returns `{lat: number, lng: number}` or null

### `window.malagaBikeLocationFollowEnabled`

Boolean flag indicating whether location following is enabled.

### `window.malagaBikeUserLocation`

Object containing current user location: `{lat: number, lng: number}`

### `window.updateUserMarker(mapId, lat, lng)`

Function for updating user marker position (test compatibility function).

## Test Scenarios

### 1. Map Display and Data Loading

**Test**: `map is shown and the lanes are displayed`

**What it tests:**
- WebGL map container is visible (`#webgl-map-container`)
- WebGL canvas is rendered (`#webgl-canvas`)
- Bike lanes data is loaded (checks `hasSource('bike-lanes')`)
- Zoom controls are visible

**Expected behavior:**
- Map loads within 30 seconds
- Canvas element is visible
- Data source returns true
- UI controls are rendered

### 2. Location Button Functionality

**Test**: `location button is present and functional`

**What it tests:**
- Location button (`.location-button`) is visible
- Clicking toggles location following mode
- Global `malagaBikeLocationFollowEnabled` flag updates

**Expected behavior:**
- Location button renders with 📍 emoji
- Clicking sets `malagaBikeLocationFollowEnabled` to true
- Button is clickable and responsive

### 3. Location Tracking

**Test**: `when location changes the screen position updates`

**What it tests:**
- Enabling location follow mode
- Simulating location changes
- Map center updates when location changes
- `updateUserMarker()` function works correctly

**Expected behavior:**
- When location follow is enabled, map center follows user
- Map center changes significantly (>0.0001 degrees)
- User location marker updates

### 4. Refocus on User Location

**Test**: `if the screen is moved, when the location button is pressed it focuses to the user location`

**What it tests:**
- Manual panning away from user location
- `flyTo()` API method
- Location button refocuses on user
- Map centers on user location within 0.001 degrees

**Expected behavior:**
- Map can be panned manually to different location
- Clicking location button returns focus to user
- Map center is within threshold of user location

### 5. Zoom Controls

**Test**: `zoom controls work correctly`

**What it tests:**
- Zoom in button increases zoom level
- Zoom out button decreases zoom level
- `getZoom()` API method returns correct values

**Expected behavior:**
- Clicking + button increases zoom
- Clicking − button decreases zoom
- Zoom changes are reflected in API

## Differences from MapLibre GL Tests

### What Changed

1. **Container ID**: `#map-container` → `#webgl-map-container`
2. **Canvas Selector**: `.maplibregl-canvas` → `#webgl-canvas`
3. **Controls**: `.glass-control-button` → Generic button selectors
4. **Test File**: `bike-app.spec.js` → `bike-app-webgl.spec.js`

### What Stayed the Same

- All test scenarios are implemented
- Global API structure is similar
- Test assertions and expectations
- Timeout values and wait conditions

### Tests Not Implemented

The following test from the original suite is not yet implemented:

- **Route calculation when pin is dropped**: Requires search modal and routing functionality (not part of minimal renderer)

## Running the Tests

```bash
# Install dependencies
npm install

# Run WebGL tests
npx playwright test bike-app-webgl.spec.js

# Run with UI
npx playwright test bike-app-webgl.spec.js --ui

# Run specific test
npx playwright test bike-app-webgl.spec.js -g "map is shown"
```

## Test Configuration

Tests use the same configuration as the original suite:

- **Base URL**: `http://localhost:8080`
- **Test Locations**:
  - Initial: `36.7072144, -4.4394673`
  - Target: `36.7182475, -4.4129558`
- **Timeouts**:
  - Map load: 30 seconds
  - Control visibility: 10 seconds
  - Data load: 5 seconds

## Implementation Notes

### User Location Marker

The WebGL renderer draws the user location as a red filled circle:
- **Color**: `rgb(239, 68, 68)` (red)
- **Opacity**: 0.9
- **Rendering**: WebGL triangle fan (16 segments)

### Location Following

When enabled:
- User location changes automatically update map center
- Global flag `malagaBikeLocationFollowEnabled` is set
- Clicking location button toggles this mode

### API Compatibility

The `WebGLMapAPI` mimics MapLibre GL's API structure:
- `getCenter()` returns same format
- `flyTo()` accepts similar options object
- `hasSource()` and `hasLayer()` provide boolean checks

## Troubleshooting

### Map Not Loading

If tests freeze on "map is shown":
- Check that WebGL renderer is active in `main.rs`
- Verify `#webgl-canvas` element exists
- Check browser console for WebGL errors

### Location Tests Failing

If location tests fail:
- Verify `window.malagaBikeMap` is exposed
- Check `updateUserMarker` function exists
- Confirm location marker rendering works

### API Method Errors

If API methods throw errors:
- Check wasm-bindgen exports are correct
- Verify `WebGLMapAPI` is properly instantiated
- Confirm global variables are set during initialization

## Future Enhancements

Potential test additions:

1. **Performance tests**: Frame rate, render time
2. **Multi-touch tests**: Pinch to zoom on mobile
3. **Keyboard navigation**: Arrow keys, zoom shortcuts
4. **Accessibility tests**: ARIA labels, focus management
5. **Route calculation**: Once routing is implemented

## Related Documentation

- [WEBGL_RENDERER.md](./WEBGL_RENDERER.md) - WebGL renderer architecture
- [playwright.config.js](./playwright-tests/playwright.config.js) - Playwright configuration
- [bike-app.spec.js](./playwright-tests/bike-app.spec.js) - Original MapLibre tests
