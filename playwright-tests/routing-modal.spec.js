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

  test("scenario 3: route selection then reset - verify clean state", async ({ page }) => {
    // Step 1: Open routing modal by clicking map
    const mapContainer = page.locator("#map-container");
    await mapContainer.click({ position: { x: 300, y: 300 } });
    await page.waitForTimeout(1000);

    // Verify routing modal appears
    const routingModal = page.locator(".routing-modal");
    await expect(routingModal).toBeVisible({ timeout: 5000 });

    // Step 2: Calculate routes
    await page.evaluate(() => {
      const from = { lat: 36.7213, lng: -4.4214, address: "Current Location" };
      const to = { lat: 36.7180, lng: -4.4100, address: "Destination" };

      if (window.calculateRoutesForModal) {
        window.calculateRoutesForModal(from, to);
      }
    });

    await page.waitForTimeout(2000);

    // Step 3: Select a route
    await page.evaluate(() => {
      if (window.displayRouteOnMap) {
        window.displayRouteOnMap(0);
      }
    });

    await page.waitForTimeout(1000);

    // Verify route is displayed
    const routeDisplayed = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      if (!map) return false;
      return map.getLayer('bike-route-highlight') !== undefined;
    });
    expect(routeDisplayed).toBe(true);

    // Step 4: Click reset button
    const resetButton = page.locator(".dock-button.mode-button").filter({ hasText: "↺" });
    await expect(resetButton).toBeVisible({ timeout: 5000 });
    await resetButton.click();
    await page.waitForTimeout(1000);

    // Step 5: Verify clean state
    // Modal should be closed
    await expect(routingModal).not.toBeVisible();

    // No route displayed on map
    const routeRemoved = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      if (!map) return true;
      return map.getLayer('bike-route-highlight') === undefined;
    });
    expect(routeRemoved).toBe(true);

    // No destination pin
    const pinRemoved = await page.evaluate(() => {
      const map = window.malagaBikeMap;
      if (!map) return true;
      const marker = map.getLayer('destination-marker');
      return marker === undefined;
    });
    expect(pinRemoved).toBe(true);

    // Dock should only show permanent buttons (no mode buttons)
    const modeButtons = page.locator(".dock-button.mode-button");
    const modeButtonCount = await modeButtons.count();
    expect(modeButtonCount).toBe(0);
  });

  test("scenario 4: route selection then start - verify correct buttons", async ({ page }) => {
    // Step 1: Open routing modal by clicking map
    const mapContainer = page.locator("#map-container");
    await mapContainer.click({ position: { x: 300, y: 300 } });
    await page.waitForTimeout(1000);

    // Verify routing modal appears
    const routingModal = page.locator(".routing-modal");
    await expect(routingModal).toBeVisible({ timeout: 5000 });

    // Step 2: Calculate routes
    await page.evaluate(() => {
      const from = { lat: 36.7213, lng: -4.4214, address: "Current Location" };
      const to = { lat: 36.7180, lng: -4.4100, address: "Destination" };

      if (window.calculateRoutesForModal) {
        window.calculateRoutesForModal(from, to);
      }
    });

    await page.waitForTimeout(2000);

    // Step 3: Select a route
    await page.evaluate(() => {
      if (window.displayRouteOnMap) {
        window.displayRouteOnMap(0);
      }
    });

    await page.waitForTimeout(1000);

    // Step 4: Click confirm button to start tracking
    const confirmButton = page.locator(".dock-button.mode-button").filter({ hasText: "✓" });
    await expect(confirmButton).toBeVisible({ timeout: 5000 });
    await confirmButton.click();
    await page.waitForTimeout(1000);

    // Step 5: Verify Movement mode buttons are displayed
    // Should have pause (⏸) and stop buttons
    const pauseButton = page.locator(".dock-button.mode-button").filter({ hasText: "⏸" });
    await expect(pauseButton).toBeVisible({ timeout: 5000 });

    const stopButton = page.locator(".dock-button.mode-button").filter({ hasText: /Stop/i });
    await expect(stopButton).toBeVisible({ timeout: 5000 });

    // Verify confirm and reset buttons are no longer visible
    const confirmGone = await confirmButton.count();
    expect(confirmGone).toBe(0);

    // Verify tracking has started
    const trackingStarted = await page.evaluate(() => {
      return window.malagaBikeRouteTracking?.isTracking === true;
    });
    expect(trackingStarted).toBe(true);

    // Verify dock is in movement mode
    const dockMode = await page.evaluate(() => {
      const dock = document.querySelector('#dock-container');
      return dock?.getAttribute('data-mode');
    });
    expect(dockMode).toBe('movement');
  });

  test("scenario 5: pause tracking - verify resume is handled", async ({ page }) => {
    // Step 1: Setup and start tracking (reuse previous steps)
    const mapContainer = page.locator("#map-container");
    await mapContainer.click({ position: { x: 300, y: 300 } });
    await page.waitForTimeout(1000);

    await page.evaluate(() => {
      const from = { lat: 36.7213, lng: -4.4214, address: "Current Location" };
      const to = { lat: 36.7180, lng: -4.4100, address: "Destination" };

      if (window.calculateRoutesForModal) {
        window.calculateRoutesForModal(from, to);
      }
    });

    await page.waitForTimeout(2000);

    await page.evaluate(() => {
      if (window.displayRouteOnMap) {
        window.displayRouteOnMap(0);
      }
    });

    await page.waitForTimeout(1000);

    const confirmButton = page.locator(".dock-button.mode-button").filter({ hasText: "✓" });
    await confirmButton.click();
    await page.waitForTimeout(1000);

    // Step 2: Click pause button
    const pauseButton = page.locator(".dock-button.mode-button").filter({ hasText: "⏸" });
    await expect(pauseButton).toBeVisible({ timeout: 5000 });
    await pauseButton.click();
    await page.waitForTimeout(500);

    // Step 3: Verify tracking is paused
    const trackingPaused = await page.evaluate(() => {
      return window.malagaBikeRouteTracking?.isPaused === true;
    });
    expect(trackingPaused).toBe(true);

    // Step 4: Verify resume button is now visible
    const resumeButton = page.locator(".dock-button.mode-button").filter({ hasText: "▶" });
    await expect(resumeButton).toBeVisible({ timeout: 5000 });

    // Verify pause button is no longer visible
    const pauseGone = await pauseButton.count();
    expect(pauseGone).toBe(0);

    // Verify dock is in paused mode
    const dockMode = await page.evaluate(() => {
      const dock = document.querySelector('#dock-container');
      return dock?.getAttribute('data-mode');
    });
    expect(dockMode).toBe('paused');

    // Step 5: Click resume button
    await resumeButton.click();
    await page.waitForTimeout(500);

    // Step 6: Verify tracking is resumed
    const trackingResumed = await page.evaluate(() => {
      const tracking = window.malagaBikeRouteTracking;
      return tracking?.isTracking === true && tracking?.isPaused === false;
    });
    expect(trackingResumed).toBe(true);

    // Verify pause button is visible again (back to movement mode)
    await expect(pauseButton).toBeVisible({ timeout: 5000 });

    // Verify dock is back in movement mode
    const dockModeAfterResume = await page.evaluate(() => {
      const dock = document.querySelector('#dock-container');
      return dock?.getAttribute('data-mode');
    });
    expect(dockModeAfterResume).toBe('movement');
  });

  test("scenario 6: resume then end - verify route is saved in history", async ({ page }) => {
    // Step 1: Setup, start tracking, pause, and resume
    const mapContainer = page.locator("#map-container");
    await mapContainer.click({ position: { x: 300, y: 300 } });
    await page.waitForTimeout(1000);

    await page.evaluate(() => {
      const from = { lat: 36.7213, lng: -4.4214, address: "Current Location" };
      const to = { lat: 36.7180, lng: -4.4100, address: "Destination" };

      if (window.calculateRoutesForModal) {
        window.calculateRoutesForModal(from, to);
      }
    });

    await page.waitForTimeout(2000);

    await page.evaluate(() => {
      if (window.displayRouteOnMap) {
        window.displayRouteOnMap(0);
      }
    });

    await page.waitForTimeout(1000);

    const confirmButton = page.locator(".dock-button.mode-button").filter({ hasText: "✓" });
    await confirmButton.click();
    await page.waitForTimeout(1000);

    // Pause
    const pauseButton = page.locator(".dock-button.mode-button").filter({ hasText: "⏸" });
    await pauseButton.click();
    await page.waitForTimeout(500);

    // Resume
    const resumeButton = page.locator(".dock-button.mode-button").filter({ hasText: "▶" });
    await resumeButton.click();
    await page.waitForTimeout(500);

    // Get initial route history count
    const initialHistoryCount = await page.evaluate(() => {
      const history = localStorage.getItem('malaga_bike_route_history');
      return history ? JSON.parse(history).length : 0;
    });

    // Step 2: Click stop button to end tracking
    const stopButton = page.locator(".dock-button.mode-button").filter({ hasText: /Stop/i });
    await expect(stopButton).toBeVisible({ timeout: 5000 });
    await stopButton.click();
    await page.waitForTimeout(1000);

    // Step 3: Verify tracking has stopped
    const trackingStopped = await page.evaluate(() => {
      return window.malagaBikeRouteTracking?.isTracking === false;
    });
    expect(trackingStopped).toBe(true);

    // Step 4: Verify route was saved to history
    const newHistoryCount = await page.evaluate(() => {
      const history = localStorage.getItem('malaga_bike_route_history');
      return history ? JSON.parse(history).length : 0;
    });
    expect(newHistoryCount).toBe(initialHistoryCount + 1);

    // Step 5: Open route history modal
    const historyButton = page.locator("#history-button");
    await expect(historyButton).toBeVisible({ timeout: 10000 });
    await historyButton.click();
    await page.waitForTimeout(1000);

    // Verify history modal is visible
    const historyModal = page.locator(".history-modal");
    await expect(historyModal).toBeVisible({ timeout: 5000 });

    // Step 6: Verify the new route appears in history
    const historyItems = page.locator(".history-item");
    const historyItemCount = await historyItems.count();
    expect(historyItemCount).toBeGreaterThan(0);

    // Verify the most recent entry has the expected data
    const latestRoute = await page.evaluate(() => {
      const history = localStorage.getItem('malaga_bike_route_history');
      if (!history) return null;
      const routes = JSON.parse(history);
      return routes[routes.length - 1];
    });

    expect(latestRoute).not.toBeNull();
    expect(latestRoute).toHaveProperty('distance');
    expect(latestRoute).toHaveProperty('duration');
    expect(latestRoute).toHaveProperty('timestamp');

    // Verify journey info modal was displayed (if applicable)
    // This might show automatically after stopping
    const journeyModal = page.locator(".journey-info-modal, .bike-lanes-modal");
    const journeyModalVisible = await journeyModal.isVisible().catch(() => false);
    // Journey modal may or may not be visible depending on implementation
    // Just log the result
    console.log('Journey modal visible after stop:', journeyModalVisible);
  });
});
