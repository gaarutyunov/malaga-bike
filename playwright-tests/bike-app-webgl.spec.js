// @ts-check
const { test, expect } = require("@playwright/test");

const BASE_URL = "http://localhost:8080";
const INITIAL_LOCATION = { lat: 36.7072144, lng: -4.4394673 };
const TARGET_LOCATION = { lat: 36.7182475, lng: -4.4129558 };

test.describe("Malaga Bike App - WebGL Renderer E2E Tests", () => {
  test("map is shown and the lanes are displayed", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for the WebGL map container to be visible
    const mapContainer = page.locator("#webgl-map-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });

    // Check that WebGL canvas is rendered
    const mapCanvas = page.locator("#webgl-canvas");
    await expect(mapCanvas).toBeVisible({ timeout: 30000 });

    // Wait for bike lanes data to load
    await page.waitForTimeout(5000);

    // Verify bike lanes are displayed by checking for data source
    const bikeLanesPresent = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      if (!map) return false;

      // Check if bike lanes source exists (hasSource method)
      return map.hasSource('bike-lanes');
    });

    expect(bikeLanesPresent).toBe(true);

    // Verify zoom controls are present
    const zoomControls = page.locator("div[style*='position: absolute'][style*='top: 10px'][style*='right: 10px'] button");
    await expect(zoomControls.first()).toBeVisible({ timeout: 10000 });
  });

  test("location button is present and functional", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to be fully loaded
    const mapContainer = page.locator("#webgl-map-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
    await page.waitForTimeout(5000);

    // Find location button
    const locationButton = page.locator(".location-button");
    await expect(locationButton).toBeVisible({ timeout: 10000 });

    // Click location button to enable location following
    await locationButton.click();
    await page.waitForTimeout(500);

    // Verify location follow is enabled
    const autoFollowEnabled = await page.evaluate(() => {
      return window.malagaBikeLocationFollowEnabled === true;
    });
    expect(autoFollowEnabled).toBe(true);
  });

  test("when location changes the screen position updates", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to be fully loaded
    const mapContainer = page.locator("#webgl-map-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
    await page.waitForTimeout(5000);

    // Enable location follow mode by clicking location button
    const locationButton = page.locator(".location-button");
    await expect(locationButton).toBeVisible({ timeout: 10000 });
    await locationButton.click();

    // Wait for auto-follow to be enabled
    await page.waitForTimeout(1000);

    // Verify auto-follow is enabled
    const autoFollowEnabled = await page.evaluate(() => {
      return window.malagaBikeLocationFollowEnabled === true;
    });
    expect(autoFollowEnabled).toBe(true);

    // Get initial map center
    const initialCenter = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      const center = map.getCenter();
      return { lng: center.lng, lat: center.lat };
    });

    // Simulate location change
    const newLocation = {
      lat: INITIAL_LOCATION.lat + 0.001,
      lng: INITIAL_LOCATION.lng + 0.001
    };

    await page.evaluate((loc) => {
      window.updateUserMarker('malaga-bike-map', loc.lat, loc.lng);
    }, newLocation);

    // Wait for map to update
    await page.waitForTimeout(1500);

    // Verify map center has moved
    const updatedCenter = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      const center = map.getCenter();
      return { lng: center.lng, lat: center.lat };
    });

    // Check that the center has changed significantly
    const centerChanged =
      Math.abs(updatedCenter.lat - initialCenter.lat) > 0.0001 ||
      Math.abs(updatedCenter.lng - initialCenter.lng) > 0.0001;

    expect(centerChanged).toBe(true);
  });

  test("if the screen is moved, when the location button is pressed it focuses to the user location", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to be fully loaded
    const mapContainer = page.locator("#webgl-map-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
    await page.waitForTimeout(5000);

    // Get initial user location
    const userLocation = await page.evaluate(() => {
      return window.malagaBikeUserLocation;
    });

    // Pan the map away from user location
    await page.evaluate((targetLoc) => {
      const map = window.malagaBikeMap;
      // Pan map to a different location
      map.flyTo({
        center: [targetLoc.lng, targetLoc.lat],
        zoom: 14,
        duration: 1000
      });
    }, TARGET_LOCATION);

    // Wait for pan to complete
    await page.waitForTimeout(1500);

    // Verify map is not centered on user location
    const centerAfterPan = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      const center = map.getCenter();
      return { lng: center.lng, lat: center.lat };
    });

    const notCenteredOnUser =
      Math.abs(centerAfterPan.lat - userLocation.lat) > 0.01 ||
      Math.abs(centerAfterPan.lng - userLocation.lng) > 0.01;

    expect(notCenteredOnUser).toBe(true);

    // Click location button to refocus on user location
    const locationButton = page.locator(".location-button");
    await expect(locationButton).toBeVisible({ timeout: 10000 });
    await locationButton.click();

    // Wait for animation to complete
    await page.waitForTimeout(1000);

    // Verify map is now centered on user location
    const centerAfterRefocus = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      const center = map.getCenter();
      return { lng: center.lng, lat: center.lat };
    });

    // Check that map is now close to user location
    const centeredOnUser =
      Math.abs(centerAfterRefocus.lat - userLocation.lat) < 0.001 &&
      Math.abs(centerAfterRefocus.lng - userLocation.lng) < 0.001;

    expect(centeredOnUser).toBe(true);
  });

  test("zoom controls work correctly", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to be fully loaded
    const mapContainer = page.locator("#webgl-map-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
    await page.waitForTimeout(5000);

    // Get initial zoom level
    const initialZoom = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      return map.getZoom();
    });

    // Find and click zoom in button
    const zoomInButton = page.locator("div[style*='position: absolute'][style*='top: 10px'][style*='right: 10px'] button").first();
    await zoomInButton.click();
    await page.waitForTimeout(500);

    // Verify zoom increased
    const zoomAfterIn = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      return map.getZoom();
    });

    expect(zoomAfterIn).toBeGreaterThan(initialZoom);

    // Find and click zoom out button (second button)
    const zoomOutButton = page.locator("div[style*='position: absolute'][style*='top: 10px'][style*='right: 10px'] button").nth(1);
    await zoomOutButton.click();
    await page.waitForTimeout(500);

    // Verify zoom decreased
    const zoomAfterOut = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      return map.getZoom();
    });

    expect(zoomAfterOut).toBeLessThan(zoomAfterIn);
  });
});
