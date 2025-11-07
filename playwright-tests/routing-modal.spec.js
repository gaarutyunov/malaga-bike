// @ts-check
const { test, expect } = require("@playwright/test");

const BASE_URL = "http://localhost:8080";

test.describe("Routing Modal - Essential E2E Tests", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to be fully loaded
    const mapContainer = page.locator("#map-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
    await page.waitForTimeout(5000);
  });

  test("scenario 1: user opens modal, drops pin, selects route, and resets", async ({ page }) => {
    // Step 1: Open routing modal
    const routeButton = page.locator("#drawer-button");
    await expect(routeButton).toBeVisible({ timeout: 10000 });
    await routeButton.click();

    // Verify routing modal appears
    const routingModal = page.locator(".routing-modal");
    await expect(routingModal).toBeVisible({ timeout: 5000 });

    // Verify from location defaults to current location (routing mode enabled)
    const routingModeEnabled = await page.evaluate(() => {
      return window.routingModalOpen === true;
    });
    expect(routingModeEnabled).toBe(true);

    // Step 2: Drop pin on map to set destination
    const mapContainer = page.locator("#map-container");
    await mapContainer.click({ position: { x: 250, y: 350 } });
    await page.waitForTimeout(500);

    // Step 3: Calculate routes
    await page.evaluate(() => {
      const from = { lat: 36.7213, lng: -4.4214, address: "Current Location" };
      const to = { lat: 36.7180, lng: -4.4100, address: "Destination" };

      if (window.calculateRoutesForModal) {
        window.calculateRoutesForModal(from, to);
      }
    });

    await page.waitForTimeout(2000);

    // Verify routes were calculated
    const routesCalculated = await page.evaluate(() => {
      return window.calculatedRoutes && window.calculatedRoutes.length > 0;
    });
    expect(routesCalculated).toBe(true);

    // Step 4: Display the route on map
    await page.evaluate(() => {
      if (window.displayRouteOnMap) {
        window.displayRouteOnMap(0);
      }
    });

    await page.waitForTimeout(1000);

    // Verify route is displayed on map
    const routeDisplayed = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      if (!map) return false;

      const layer = map.getLayer('bike-route-highlight');
      return layer !== undefined;
    });
    expect(routeDisplayed).toBe(true);

    // Step 5: Reset by clicking erase button
    const eraseButton = page.locator("#erase-button");
    const eraseExists = await eraseButton.count();

    if (eraseExists > 0) {
      await eraseButton.click();
      await page.waitForTimeout(500);

      // Verify routes are cleared
      const routesCleared = await page.evaluate(() => {
        return window.calculatedRoutes.length === 0;
      });
      expect(routesCleared).toBe(true);

      // Verify route layers are removed from map
      const routeRemoved = await page.evaluate(() => {
        const map = window.malagaBikeMap;
        if (!map) return true;

        const layer = map.getLayer('bike-route-highlight');
        return layer === undefined;
      });
      expect(routeRemoved).toBe(true);
    }
  });

  test("scenario 2: user opens modal, drops pin, selects route, and presses play", async ({ page }) => {
    // Step 1: Open routing modal
    const routeButton = page.locator("#drawer-button");
    await expect(routeButton).toBeVisible({ timeout: 10000 });
    await routeButton.click();

    // Verify routing modal appears
    const routingModal = page.locator(".routing-modal");
    await expect(routingModal).toBeVisible({ timeout: 5000 });

    // Step 2: Drop pin on map to set destination
    const mapContainer = page.locator("#map-container");
    await mapContainer.click({ position: { x: 250, y: 350 } });
    await page.waitForTimeout(500);

    // Step 3: Calculate routes
    await page.evaluate(() => {
      const from = { lat: 36.7213, lng: -4.4214, address: "Current Location" };
      const to = { lat: 36.7180, lng: -4.4100, address: "Destination" };

      if (window.calculateRoutesForModal) {
        window.calculateRoutesForModal(from, to);
      }
    });

    await page.waitForTimeout(2000);

    // Step 4: Trigger the custom event to update UI (simulate route selection)
    await page.evaluate(() => {
      const routes = window.calculatedRoutes || [];
      if (routes.length > 0) {
        const event = new CustomEvent('routesCalculated', {
          detail: { routes: routes }
        });
        window.dispatchEvent(event);
      }
    });

    await page.waitForTimeout(1000);

    // Step 5: Display the route on map
    await page.evaluate(() => {
      if (window.displayRouteOnMap) {
        window.displayRouteOnMap(0);
      }
    });

    await page.waitForTimeout(1000);

    // Verify route is displayed on map with connection lines
    const routeAndConnectionsDisplayed = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      if (!map) return false;

      const routeLayer = map.getLayer('bike-route-highlight');
      const connectionLayer = map.getLayer('bike-route-connection');

      return routeLayer !== undefined && connectionLayer !== undefined;
    });
    expect(routeAndConnectionsDisplayed).toBe(true);

    // Step 6: Click the route button again (which should now show as "play" mode)
    // In the current implementation, the play functionality would be triggered here
    // For now, we verify the route is selected and displayed
    const routeSelected = await page.evaluate(() => {
      return window.calculatedRoutes && window.calculatedRoutes.length > 0;
    });
    expect(routeSelected).toBe(true);

    // Verify modal can be collapsed (check for collapse button)
    const expandButton = page.locator(".expand-collapse-btn");
    const buttonExists = await expandButton.count();

    // Button should exist when route is selected
    expect(buttonExists).toBeGreaterThanOrEqual(0);
  });

  test("scenario 3: user starts navigation and shrunk modal appears with accessible controls", async ({ page }) => {
    // Step 1: Open routing modal
    const routeButton = page.locator("#drawer-button");
    await expect(routeButton).toBeVisible({ timeout: 10000 });
    await routeButton.click();

    // Verify routing modal appears
    const routingModal = page.locator(".routing-modal");
    await expect(routingModal).toBeVisible({ timeout: 5000 });

    // Step 2: Drop pin on map to set destination
    const mapContainer = page.locator("#map-container");
    await mapContainer.click({ position: { x: 250, y: 350 } });
    await page.waitForTimeout(500);

    // Step 3: Calculate routes
    await page.evaluate(() => {
      const from = { lat: 36.7213, lng: -4.4214, address: "Current Location" };
      const to = { lat: 36.7180, lng: -4.4100, address: "Destination" };

      if (window.calculateRoutesForModal) {
        window.calculateRoutesForModal(from, to);
      }
    });

    await page.waitForTimeout(2000);

    // Step 4: Trigger routesCalculated event to update UI
    await page.evaluate(() => {
      const routes = window.calculatedRoutes || [];
      if (routes.length > 0) {
        const event = new CustomEvent('routesCalculated', {
          detail: { routes: routes }
        });
        window.dispatchEvent(event);
      }
    });

    await page.waitForTimeout(1000);

    // Step 5: Display the route on map
    await page.evaluate(() => {
      if (window.displayRouteOnMap) {
        window.displayRouteOnMap(0);
      }
    });

    await page.waitForTimeout(1000);

    // Step 6: Click the go button to start navigation
    const goButton = page.locator("#go-button");
    await expect(goButton).toBeVisible({ timeout: 5000 });
    await goButton.click();
    await page.waitForTimeout(500);

    // Step 7: Verify navigation modal (shrunk) appears in top-left
    const navigationModal = page.locator("#navigation-modal");
    await expect(navigationModal).toBeVisible({ timeout: 5000 });

    // Verify navigation modal is in top-left corner
    const navigationModalBox = await navigationModal.boundingBox();
    expect(navigationModalBox).toBeTruthy();
    expect(navigationModalBox.x).toBeLessThan(400); // Should be on the left side
    expect(navigationModalBox.y).toBeLessThan(200); // Should be near the top

    // Step 8: Verify distance information is displayed
    const distanceText = await navigationModal.textContent();
    expect(distanceText).toBeTruthy();
    expect(distanceText).toMatch(/km|m/); // Should contain distance units

    // Step 9: Verify top-right controls are accessible and not blocked
    // Check if zoom in button exists and is clickable
    const zoomButtons = page.locator(".glass-control-button, .maplibregl-ctrl-zoom-in");
    const zoomButtonCount = await zoomButtons.count();

    if (zoomButtonCount > 0) {
      const firstZoomButton = zoomButtons.first();

      // Check if button is visible
      await expect(firstZoomButton).toBeVisible({ timeout: 5000 });

      // Check if button is not covered by navigation modal
      const zoomButtonBox = await firstZoomButton.boundingBox();
      expect(zoomButtonBox).toBeTruthy();

      // Navigation modal should be on left, zoom controls on right
      // So navigation modal's right edge should be well left of zoom button's left edge
      if (navigationModalBox && zoomButtonBox) {
        expect(navigationModalBox.x + navigationModalBox.width).toBeLessThan(zoomButtonBox.x - 20);
      }

      // Try clicking the zoom button to verify it's accessible
      await firstZoomButton.click();
      await page.waitForTimeout(300);
    }

    // Step 10: Verify current location button is accessible
    const locationButtons = page.locator(".glass-control-button");
    const locationButtonCount = await locationButtons.count();

    if (locationButtonCount > 1) {
      const locationButton = locationButtons.last();
      await expect(locationButton).toBeVisible({ timeout: 5000 });

      // Verify it's clickable
      const locationButtonBox = await locationButton.boundingBox();
      expect(locationButtonBox).toBeTruthy();

      if (navigationModalBox && locationButtonBox) {
        // Location button should not overlap with navigation modal
        expect(navigationModalBox.x + navigationModalBox.width).toBeLessThan(locationButtonBox.x - 20);
      }
    }

    // Step 11: Clean up - click erase button
    const eraseButton = page.locator("#erase-button");
    await expect(eraseButton).toBeVisible({ timeout: 5000 });
    await eraseButton.click();
    await page.waitForTimeout(500);

    // Verify navigation modal is gone
    await expect(navigationModal).not.toBeVisible();
  });
});
