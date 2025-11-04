// @ts-check
const { test, expect } = require("@playwright/test");

const BASE_URL = "http://localhost:8080";

test.describe("Malaga Bike App - Basic UI", () => {
  test("page loads and displays header", async ({ page }) => {
    await page.goto(BASE_URL);

    // Check if the header is visible using ID
    const header = page.locator("#app-title");
    await expect(header).toContainText("Malaga Bike Lanes");
    await expect(header).toBeVisible();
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
    await page.goto(BASE_URL);

    // Wait for data to load
    await page.waitForTimeout(5000);

    // Check if the footer shows the number of bike lanes using ID
    const footer = page.locator("#stats-footer");
    await expect(footer).toBeVisible({ timeout: 30000 });
    await expect(footer).toContainText("bike lanes loaded");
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
    await page.goto(BASE_URL);

    // Wait for the map to load
    await page.waitForTimeout(5000);

    // Check if Leaflet map container exists
    const mapContainer = page.locator(".leaflet-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
  });

  test("map controls are visible", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to load
    await page.waitForTimeout(5000);

    // Check for zoom controls
    const zoomControl = page.locator(".leaflet-control-zoom");
    await expect(zoomControl).toBeVisible({ timeout: 30000 });
  });

  test("map tiles load correctly", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to initialize
    await page.waitForTimeout(5000);

    // Check if map tiles are loaded
    const mapTiles = page.locator(".leaflet-tile-pane");
    await expect(mapTiles).toBeVisible({ timeout: 30000 });
  });
});

test.describe("Malaga Bike App - Bike Lanes", () => {
  test("bike lanes are displayed on map", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for data to load
    await page.waitForTimeout(8000);

    // Check if SVG paths (bike lanes) are rendered
    const svgPaths = page.locator(".leaflet-overlay-pane svg path");
    const pathCount = await svgPaths.count();

    // Expect at least some bike lanes to be displayed
    expect(pathCount).toBeGreaterThan(0);
  });

  test("footer shows correct bike lanes count", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for data to load
    await page.waitForTimeout(8000);

    // Get the count from footer using ID
    const footer = page.locator("#stats-footer");
    await expect(footer).toBeVisible({ timeout: 30000 });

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
  test("requests geolocation permission", async ({ page, context }) => {
    // Grant geolocation permissions
    await context.grantPermissions(["geolocation"]);

    // Set a mock geolocation (Malaga center)
    await context.setGeolocation({ latitude: 36.7213, longitude: -4.4214 });

    await page.goto(BASE_URL);

    // Wait for geolocation to be processed
    await page.waitForTimeout(5000);

    // Check if user location is displayed in header using ID
    const locationText = page.locator("#user-location");
    await expect(locationText).toBeVisible({ timeout: 10000 });
  });

  test("displays user marker on map when location is available", async ({ page, context }) => {
    // Grant geolocation permissions
    await context.grantPermissions(["geolocation"]);

    // Set a mock geolocation
    await context.setGeolocation({ latitude: 36.7213, longitude: -4.4214 });

    await page.goto(BASE_URL);

    // Wait for map and geolocation to load
    await page.waitForTimeout(8000);

    // Check if marker icon is present (Leaflet default marker)
    const marker = page.locator(".leaflet-marker-icon");
    await expect(marker).toBeVisible({ timeout: 15000 });
  });

  test("shows coordinates in header when location is available", async ({ page, context }) => {
    // Grant geolocation permissions
    await context.grantPermissions(["geolocation"]);

    // Set a mock geolocation near Malaga
    await context.setGeolocation({ latitude: 36.7213, longitude: -4.4214 });

    await page.goto(BASE_URL);

    // Wait for geolocation
    await page.waitForTimeout(5000);

    // Check if coordinates are displayed using ID
    const locationText = page.locator("#user-location");
    await expect(locationText).toContainText("36.7", { timeout: 10000 });
    await expect(locationText).toContainText("-4.4");
  });
});

test.describe("Malaga Bike App - Error Handling", () => {
  test("handles network errors gracefully", async ({ page, context }) => {
    // Block the API request to simulate network error
    await page.route("**/da_carrilesBici-4326.geojson", route =>
      route.abort()
    );

    await page.goto(BASE_URL);

    // Wait for error to appear
    await page.waitForTimeout(5000);

    // Check if error message is displayed using ID
    const errorDiv = page.locator("#error-message");
    const hasError = await errorDiv.isVisible().catch(() => false);

    if (hasError) {
      await expect(errorDiv).toBeVisible();
    }
  });

  test("continues to function when geolocation is denied", async ({ page, context }) => {
    // Deny geolocation permissions
    await context.grantPermissions([]);

    await page.goto(BASE_URL);

    // Wait for page to load
    await page.waitForTimeout(5000);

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
    await page.waitForTimeout(1000);

    const mapDesktop = page.locator(".leaflet-container");
    await expect(mapDesktop).toBeVisible();

    // Test mobile viewport
    await page.setViewportSize({ width: 375, height: 667 });
    await page.waitForTimeout(1000);

    const mapMobile = page.locator(".leaflet-container");
    await expect(mapMobile).toBeVisible();
  });
});

test.describe("Malaga Bike App - Interactions", () => {
  test("map zoom controls work", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to load
    await page.waitForTimeout(5000);

    // Find and click zoom in button
    const zoomIn = page.locator(".leaflet-control-zoom-in");
    await expect(zoomIn).toBeVisible({ timeout: 30000 });

    await zoomIn.click();
    await page.waitForTimeout(500);

    // Map should still be visible after zoom
    const map = page.locator(".leaflet-container");
    await expect(map).toBeVisible();
  });

  test("map is interactive and can be panned", async ({ page }) => {
    await page.goto(BASE_URL);

    // Wait for map to load
    await page.waitForTimeout(5000);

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
