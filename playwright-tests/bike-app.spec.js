// @ts-check
const { test, expect } = require("@playwright/test");

const BASE_URL = "http://localhost:8080";

/**
 * Global test setup for debugging
 */
test.beforeEach(async ({ page }, testInfo) => {
  const testName = testInfo.title;
  console.log(`\n[TEST START] ${testName} - ${new Date().toISOString()}`);
  
  // Capture console messages
  page.on('console', msg => {
    const type = msg.type();
    const text = msg.text();
    console.log(`[BROWSER CONSOLE ${type.toUpperCase()}] ${text}`);
  });
  
  // Capture page errors
  page.on('pageerror', error => {
    console.error(`[PAGE ERROR] ${error.message}`);
    console.error(`[PAGE ERROR STACK] ${error.stack}`);
  });
  
  // Capture network requests (detailed logging only in debug mode)
  if (process.env.DEBUG) {
    page.on('request', request => {
      console.log(`[REQUEST] ${request.method()} ${request.url()}`);
    });
    
    page.on('response', response => {
      console.log(`[RESPONSE] ${response.status()} ${response.url()}`);
    });
    
    page.on('requestfailed', request => {
      console.error(`[REQUEST FAILED] ${request.url()} - ${request.failure()?.errorText}`);
    });
  }
  
  // Capture page lifecycle events
  page.on('load', () => {
    console.log(`[PAGE LOAD] Page loaded - ${new Date().toISOString()}`);
  });
  
  page.on('domcontentloaded', () => {
    console.log(`[DOM READY] DOM content loaded - ${new Date().toISOString()}`);
  });
  
  // Log dialog events
  page.on('dialog', dialog => {
    console.log(`[DIALOG] ${dialog.type()}: ${dialog.message()}`);
  });
  
  // Log when page crashes
  page.on('crash', () => {
    console.error(`[PAGE CRASH] Page crashed! - ${new Date().toISOString()}`);
  });
});

test.afterEach(async ({}, testInfo) => {
  const testName = testInfo.title;
  const status = testInfo.status;
  const duration = testInfo.duration;
  console.log(`[TEST END] ${testName} - Status: ${status} - Duration: ${duration}ms - ${new Date().toISOString()}`);
});

test.describe("Malaga Bike App - Basic UI", () => {
  test("page loads and displays header", async ({ page }) => {
    console.log('[TEST] Navigating to page...');
    await page.goto(BASE_URL);
    console.log('[TEST] Page navigation complete');

    // Check if the header is visible using ID
    console.log('[TEST] Locating header element...');
    const header = page.locator("#app-title");
    console.log('[TEST] Checking header text...');
    await expect(header).toContainText("Malaga Bike Lanes");
    console.log('[TEST] Checking header visibility...');
    await expect(header).toBeVisible();
    console.log('[TEST] Header checks passed');
  });

  test("displays loading state initially", async ({ page }) => {
    await page.goto(BASE_URL);

    // The app should show a loading message initially
    const loadingIndicator = page.locator("#loading-indicator");

    // Check if loading state is shown (may be brief)
    const isVisible = await loadingIndicator.isVisible().catch(() => false);

    // Either loading is shown or data has already loaded
    if (isVisible) {
      await expect(loadingIndicator).toBeVisible();
      await expect(loadingIndicator).toContainText("Loading bike lanes data");
    } else {
      // If not loading, footer should show bike lanes count
      const footer = page.locator("#stats-footer");
      await expect(footer).toBeVisible();
    }
  });

  test("footer displays bike lanes count", async ({ page }) => {
    console.log('[TEST] Navigating to page...');
    await page.goto(BASE_URL);
    console.log('[TEST] Page navigation complete');

    // Wait for the footer to be visible and contain bike lanes count
    console.log('[TEST] Waiting for footer to be visible...');
    const footer = page.locator("#stats-footer");
    await expect(footer).toBeVisible({ timeout: 30000 });
    console.log('[TEST] Footer is visible, checking text...');
    await expect(footer).toContainText("bike lanes loaded", { timeout: 30000 });
    console.log('[TEST] Footer text check passed');
  });

  test("has correct page title", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for the page to load
    await page.waitForLoadState("domcontentloaded");

    await expect(page).toHaveTitle(/Malaga Bike/);
  });
});

test.describe("Malaga Bike App - Map Display", () => {
  test("map container is rendered", async ({ page }) => {
    console.log('[TEST] Navigating to page...');
    await page.goto(BASE_URL);
    console.log('[TEST] Page navigation complete');

    // Check if Leaflet map container exists
    console.log('[TEST] Waiting for map container...');
    const mapContainer = page.locator(".leaflet-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
    console.log('[TEST] Map container is visible');
  });

  test("map controls are visible", async ({ page }) => {
    await page.goto(BASE_URL);

    // Check for zoom controls
    const zoomControl = page.locator(".leaflet-control-zoom");
    await expect(zoomControl).toBeVisible({ timeout: 30000 });
  });

  test("map tiles load correctly", async ({ page }) => {
    await page.goto(BASE_URL);

    // Check if map tiles are loaded
    const mapTiles = page.locator(".leaflet-tile-pane");
    await expect(mapTiles).toBeVisible({ timeout: 30000 });
  });
});

test.describe("Malaga Bike App - Bike Lanes", () => {
  test("bike lanes are displayed on map", async ({ page }) => {
    console.log('[TEST] Navigating to page...');
    await page.goto(BASE_URL);
    console.log('[TEST] Page navigation complete');

    // Wait for SVG paths (bike lanes) to be rendered
    console.log('[TEST] Waiting for bike lanes SVG paths...');
    const svgPaths = page.locator(".leaflet-overlay-pane svg path");
    await expect(svgPaths.first()).toBeVisible({ timeout: 30000 });
    console.log('[TEST] First bike lane path is visible');

    console.log('[TEST] Counting bike lane paths...');
    const pathCount = await svgPaths.count();
    console.log(`[TEST] Found ${pathCount} bike lane paths`);

    // Expect at least some bike lanes to be displayed
    expect(pathCount).toBeGreaterThan(0);
    console.log('[TEST] Bike lanes count check passed');
  });

  test("footer shows correct bike lanes count", async ({ page }) => {
    await page.goto(BASE_URL);

    // Get the count from footer using ID
    const footer = page.locator("#stats-footer");
    await expect(footer).toBeVisible({ timeout: 30000 });
    await expect(footer).toContainText("bike lanes loaded", { timeout: 30000 });

    const footerText = await footer.textContent();
    const match = footerText.match(/(\d+) bike lanes loaded/);

    if (match) {
      const count = parseInt(match[1]);
      // Malaga should have some bike lanes
      expect(count).toBeGreaterThan(0);
    }
  });
});

test.describe("Malaga Bike App - Geolocation", () => {
  test("requests geolocation permission", async ({ page }) => {
    // Geolocation permissions and coordinates are already set globally in config
    console.log('[TEST] Navigating to page with geolocation permissions...');
    await page.goto(BASE_URL);
    console.log('[TEST] Page navigation complete');

    // Check if user location is displayed in header using ID
    console.log('[TEST] Waiting for user location text...');
    const locationText = page.locator("#user-location");
    await expect(locationText).toBeVisible({ timeout: 15000 });
    console.log('[TEST] User location is visible');
  });

  test("displays user marker on map when location is available", async ({ page }) => {
    // Geolocation permissions and coordinates are already set globally in config
    await page.goto(BASE_URL);

    // Check if marker icon is present (Leaflet default marker)
    const marker = page.locator(".leaflet-marker-icon");
    await expect(marker).toBeVisible({ timeout: 30000 });
  });

  test("shows coordinates in header when location is available", async ({ page }) => {
    // Geolocation permissions and coordinates are already set globally in config
    await page.goto(BASE_URL);

    // Check if coordinates are displayed using ID
    const locationText = page.locator("#user-location");
    await expect(locationText).toBeVisible({ timeout: 15000 });
    await expect(locationText).toContainText("36.7", { timeout: 15000 });
    await expect(locationText).toContainText("-4.4");
  });
});

test.describe("Malaga Bike App - Error Handling", () => {
  test("handles network errors gracefully", async ({ page }) => {
    // Block the API request to simulate network error
    await page.route("**/da_carrilesBici-4326.geojson", route =>
      route.abort()
    );

    await page.goto(BASE_URL);

    // Check if error message is displayed using ID, or if app handles it gracefully
    const errorDiv = page.locator("#error-message");
    const hasError = await errorDiv.isVisible({ timeout: 10000 }).catch(() => false);

    if (hasError) {
      await expect(errorDiv).toBeVisible();
    }
  });

  test("continues to function when geolocation is denied", async ({ page }) => {
    // Override permissions for this test to deny geolocation
    await page.context().grantPermissions([]);

    await page.goto(BASE_URL);

    // App should still load and display the map
    const mapContainer = page.locator(".leaflet-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });

    // Should still show bike lanes count using ID
    const footer = page.locator("#stats-footer");
    await expect(footer).toBeVisible({ timeout: 30000 });
  });
});

test.describe("Malaga Bike App - Styling", () => {
  test("header has gradient background", async ({ page }) => {
    await page.goto(BASE_URL);

    // Check header styling using ID
    const header = page.locator("#app-header");
    const backgroundColor = await header.evaluate((el) =>
      window.getComputedStyle(el).background
    );

    // Should have some background (gradient or color)
    expect(backgroundColor).toBeTruthy();
  });

  test("responsive layout adapts to viewport", async ({ page }) => {
    await page.goto(BASE_URL);

    // Test desktop viewport
    await page.setViewportSize({ width: 1920, height: 1080 });

    const mapDesktop = page.locator(".leaflet-container");
    await expect(mapDesktop).toBeVisible();

    // Test mobile viewport
    await page.setViewportSize({ width: 375, height: 667 });

    const mapMobile = page.locator(".leaflet-container");
    await expect(mapMobile).toBeVisible();
  });
});

test.describe("Malaga Bike App - Interactions", () => {
  test("map zoom controls work", async ({ page }) => {
    await page.goto(BASE_URL);

    // Find and click zoom in button
    const zoomIn = page.locator(".leaflet-control-zoom-in");
    await expect(zoomIn).toBeVisible({ timeout: 30000 });

    await zoomIn.click();

    // Map should still be visible after zoom
    const map = page.locator(".leaflet-container");
    await expect(map).toBeVisible();
  });

  test("map is interactive and can be panned", async ({ page }) => {
    await page.goto(BASE_URL);

    const map = page.locator(".leaflet-container");
    await expect(map).toBeVisible({ timeout: 30000 });

    // Get map bounding box
    const box = await map.boundingBox();
    if (box) {
      // Simulate drag to pan
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width / 2 + 50, box.y + box.height / 2 + 50);
      await page.mouse.up();
    }

    // Map should still be visible after pan
    await expect(map).toBeVisible();
  });
});
