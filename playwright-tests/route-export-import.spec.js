// @ts-check
const { test, expect } = require("@playwright/test");
const fs = require("fs");
const path = require("path");

const BASE_URL = "http://localhost:8080";
const DOWNLOADS_PATH = path.join(__dirname, "test-downloads");

test.describe("Route Export/Import - E2E Tests", () => {
  test.beforeEach(async ({ page, context }) => {
    // Set up download directory
    if (!fs.existsSync(DOWNLOADS_PATH)) {
      fs.mkdirSync(DOWNLOADS_PATH, { recursive: true });
    }

    // Clear previous downloads
    const files = fs.readdirSync(DOWNLOADS_PATH);
    files.forEach(file => {
      fs.unlinkSync(path.join(DOWNLOADS_PATH, file));
    });

    await page.goto(BASE_URL);

    // Wait for map to be fully loaded
    const mapContainer = page.locator("#map-container");
    await expect(mapContainer).toBeVisible({ timeout: 30000 });
    await page.waitForTimeout(5000);

    // Clear any existing routes in localStorage
    await page.evaluate(() => {
      localStorage.removeItem('malaga_bike_routes');
    });
  });

  test.afterEach(async () => {
    // Clean up test downloads
    if (fs.existsSync(DOWNLOADS_PATH)) {
      const files = fs.readdirSync(DOWNLOADS_PATH);
      files.forEach(file => {
        fs.unlinkSync(path.join(DOWNLOADS_PATH, file));
      });
      fs.rmdirSync(DOWNLOADS_PATH);
    }
  });

  test("export button is visible in route history modal", async ({ page }) => {
    // Open route history modal
    const historyButton = page.locator("#history-button");
    await expect(historyButton).toBeVisible({ timeout: 10000 });
    await historyButton.click();
    await page.waitForTimeout(500);

    // Verify export button is visible
    const exportButton = page.locator("#export-routes-button");
    await expect(exportButton).toBeVisible({ timeout: 5000 });

    // Verify button text
    const exportButtonText = await exportButton.textContent();
    expect(exportButtonText).toContain("Export");
  });

  test("import button is visible in route history modal", async ({ page }) => {
    // Open route history modal
    const historyButton = page.locator("#history-button");
    await historyButton.click();
    await page.waitForTimeout(500);

    // Verify import button is visible
    const importButton = page.locator("#import-routes-button");
    await expect(importButton).toBeVisible({ timeout: 5000 });

    // Verify button text
    const importButtonText = await importButton.textContent();
    expect(importButtonText).toContain("Import");
  });

  test("export shows alert when no routes exist", async ({ page }) => {
    // Set up dialog handler
    let alertMessage = "";
    page.on("dialog", async (dialog) => {
      alertMessage = dialog.message();
      await dialog.accept();
    });

    // Open route history modal
    const historyButton = page.locator("#history-button");
    await historyButton.click();
    await page.waitForTimeout(500);

    // Click export button
    const exportButton = page.locator("#export-routes-button");
    await exportButton.click();
    await page.waitForTimeout(500);

    // Verify alert message
    expect(alertMessage).toBe("No routes to export");
  });

  test("export creates GeoJSON file with valid structure", async ({ page, context }) => {
    // Create a test route in localStorage
    await page.evaluate(() => {
      const testRoute = {
        id: "test_route_123",
        name: "Test Route",
        startTime: 1234567890000,
        endTime: 1234567950000,
        coordinates: [
          { lng: -4.4214, lat: 36.7213, timestamp: 1234567890000 },
          { lng: -4.4224, lat: 36.7223, timestamp: 1234567920000 },
          { lng: -4.4234, lat: 36.7233, timestamp: 1234567950000 }
        ],
        distance: 2500,
        duration: 60000,
        averageSpeed: 41.67,
        pointCount: 3
      };

      localStorage.setItem('malaga_bike_routes', JSON.stringify([testRoute]));
    });

    // Set up dialog handler
    let alertMessage = "";
    page.on("dialog", async (dialog) => {
      alertMessage = dialog.message();
      await dialog.accept();
    });

    // Open route history modal
    const historyButton = page.locator("#history-button");
    await historyButton.click();
    await page.waitForTimeout(500);

    // Start waiting for download before clicking
    const downloadPromise = page.waitForEvent("download");

    // Click export button
    const exportButton = page.locator("#export-routes-button");
    await exportButton.click();

    // Wait for download
    const download = await downloadPromise;
    const downloadPath = path.join(DOWNLOADS_PATH, await download.suggestedFilename());
    await download.saveAs(downloadPath);

    // Verify file was downloaded
    expect(fs.existsSync(downloadPath)).toBe(true);

    // Verify file content
    const fileContent = fs.readFileSync(downloadPath, "utf8");
    const geojson = JSON.parse(fileContent);

    // Verify GeoJSON structure
    expect(geojson.type).toBe("FeatureCollection");
    expect(geojson.features).toHaveLength(1);

    const feature = geojson.features[0];
    expect(feature.type).toBe("Feature");
    expect(feature.geometry.type).toBe("LineString");
    expect(feature.geometry.coordinates).toHaveLength(3);
    expect(feature.properties.id).toBe("test_route_123");
    expect(feature.properties.name).toBe("Test Route");
    expect(feature.properties.distance).toBe(2500);

    // Verify coordinate format (should be [lng, lat])
    expect(feature.geometry.coordinates[0]).toEqual([-4.4214, 36.7213]);

    // Verify success alert
    expect(alertMessage).toBe("Successfully exported 1 route(s)");
  });

  test("import rejects invalid GeoJSON", async ({ page }) => {
    // Set up dialog handler
    let alertMessage = "";
    page.on("dialog", async (dialog) => {
      alertMessage = dialog.message();
      await dialog.accept();
    });

    // Open route history modal
    const historyButton = page.locator("#history-button");
    await historyButton.click();
    await page.waitForTimeout(500);

    // Set up file chooser handler
    const [fileChooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.locator("#import-routes-button").click()
    ]);

    // Create invalid GeoJSON file
    const invalidGeoJSON = JSON.stringify({ type: "InvalidType", features: [] });
    const tempFile = path.join(DOWNLOADS_PATH, "invalid.json");
    fs.writeFileSync(tempFile, invalidGeoJSON);

    // Select the file
    await fileChooser.setFiles(tempFile);
    await page.waitForTimeout(1000);

    // Verify error alert
    expect(alertMessage).toContain("File must contain a GeoJSON FeatureCollection");
  });

  test("import successfully adds routes from valid GeoJSON", async ({ page }) => {
    // Set up dialog handler
    let alertMessage = "";
    page.on("dialog", async (dialog) => {
      alertMessage = dialog.message();
      await dialog.accept();
    });

    // Create valid GeoJSON file
    const geojson = {
      type: "FeatureCollection",
      features: [
        {
          type: "Feature",
          properties: {
            id: "imported_route_1",
            name: "Imported Test Route",
            distance: 1500,
            duration: 90000,
            averageSpeed: 16.67,
            pointCount: 2
          },
          geometry: {
            type: "LineString",
            coordinates: [
              [-4.4214, 36.7213],
              [-4.4224, 36.7223]
            ]
          }
        }
      ]
    };

    const tempFile = path.join(DOWNLOADS_PATH, "valid-import.json");
    if (!fs.existsSync(DOWNLOADS_PATH)) {
      fs.mkdirSync(DOWNLOADS_PATH, { recursive: true });
    }
    fs.writeFileSync(tempFile, JSON.stringify(geojson));

    // Open route history modal
    const historyButton = page.locator("#history-button");
    await historyButton.click();
    await page.waitForTimeout(500);

    // Set up file chooser handler
    const [fileChooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.locator("#import-routes-button").click()
    ]);

    // Select the file
    await fileChooser.setFiles(tempFile);
    await page.waitForTimeout(1000);

    // Verify success alert
    expect(alertMessage).toBe("Successfully imported 1 route(s)");

    // Verify route was added to localStorage
    const savedRoutes = await page.evaluate(() => {
      const data = localStorage.getItem('malaga_bike_routes');
      return data ? JSON.parse(data) : [];
    });

    expect(savedRoutes).toHaveLength(1);
    expect(savedRoutes[0].id).toBe("imported_route_1");
    expect(savedRoutes[0].name).toBe("Imported Test Route");
    expect(savedRoutes[0].coordinates).toHaveLength(2);
    expect(savedRoutes[0].coordinates[0].lng).toBe(-4.4214);
    expect(savedRoutes[0].coordinates[0].lat).toBe(36.7213);
  });

  test("import skips duplicate routes", async ({ page }) => {
    // Add existing route
    await page.evaluate(() => {
      const existingRoute = {
        id: "existing_route_1",
        name: "Existing Route",
        coordinates: [{ lng: -4.4214, lat: 36.7213 }],
        distance: 1000
      };
      localStorage.setItem('malaga_bike_routes', JSON.stringify([existingRoute]));
    });

    // Set up dialog handler
    let alertMessage = "";
    page.on("dialog", async (dialog) => {
      alertMessage = dialog.message();
      await dialog.accept();
    });

    // Create GeoJSON with duplicate and new route
    const geojson = {
      type: "FeatureCollection",
      features: [
        {
          type: "Feature",
          properties: { id: "existing_route_1", name: "Duplicate" },
          geometry: { type: "LineString", coordinates: [[-4.4214, 36.7213]] }
        },
        {
          type: "Feature",
          properties: { id: "new_route_1", name: "New Route" },
          geometry: { type: "LineString", coordinates: [[-4.4224, 36.7223]] }
        }
      ]
    };

    const tempFile = path.join(DOWNLOADS_PATH, "duplicate-test.json");
    if (!fs.existsSync(DOWNLOADS_PATH)) {
      fs.mkdirSync(DOWNLOADS_PATH, { recursive: true });
    }
    fs.writeFileSync(tempFile, JSON.stringify(geojson));

    // Open route history modal
    const historyButton = page.locator("#history-button");
    await historyButton.click();
    await page.waitForTimeout(500);

    // Import file
    const [fileChooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.locator("#import-routes-button").click()
    ]);
    await fileChooser.setFiles(tempFile);
    await page.waitForTimeout(1000);

    // Verify alert mentions duplicate skip
    expect(alertMessage).toContain("Successfully imported 1 route(s)");
    expect(alertMessage).toContain("1 duplicate(s) skipped");

    // Verify only 2 routes in total (1 existing + 1 new)
    const savedRoutes = await page.evaluate(() => {
      const data = localStorage.getItem('malaga_bike_routes');
      return data ? JSON.parse(data) : [];
    });
    expect(savedRoutes).toHaveLength(2);
  });

  test("export and import workflow (round trip)", async ({ page, context }) => {
    // Create test routes
    await page.evaluate(() => {
      const routes = [
        {
          id: "route_1",
          name: "Test Route 1",
          coordinates: [
            { lng: -4.4214, lat: 36.7213 },
            { lng: -4.4224, lat: 36.7223 }
          ],
          distance: 1500,
          duration: 60000,
          averageSpeed: 25,
          pointCount: 2
        },
        {
          id: "route_2",
          name: "Test Route 2",
          coordinates: [
            { lng: -4.4300, lat: 36.7250 },
            { lng: -4.4310, lat: 36.7260 }
          ],
          distance: 2000,
          duration: 80000,
          averageSpeed: 25,
          pointCount: 2
        }
      ];
      localStorage.setItem('malaga_bike_routes', JSON.stringify(routes));
    });

    // Set up dialog handler
    page.on("dialog", async (dialog) => {
      await dialog.accept();
    });

    // Open route history modal
    const historyButton = page.locator("#history-button");
    await historyButton.click();
    await page.waitForTimeout(500);

    // Export routes
    const downloadPromise = page.waitForEvent("download");
    await page.locator("#export-routes-button").click();
    const download = await downloadPromise;
    const downloadPath = path.join(DOWNLOADS_PATH, await download.suggestedFilename());
    await download.saveAs(downloadPath);

    // Clear localStorage
    await page.evaluate(() => {
      localStorage.removeItem('malaga_bike_routes');
    });

    // Reload page to ensure clean state
    await page.reload();
    await page.waitForTimeout(3000);

    // Re-open route history modal
    await page.locator("#history-button").click();
    await page.waitForTimeout(500);

    // Import the exported file
    const [fileChooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.locator("#import-routes-button").click()
    ]);
    await fileChooser.setFiles(downloadPath);
    await page.waitForTimeout(1000);

    // Verify routes were restored
    const restoredRoutes = await page.evaluate(() => {
      const data = localStorage.getItem('malaga_bike_routes');
      return data ? JSON.parse(data) : [];
    });

    expect(restoredRoutes).toHaveLength(2);
    expect(restoredRoutes[0].id).toBe("route_1");
    expect(restoredRoutes[0].name).toBe("Test Route 1");
    expect(restoredRoutes[1].id).toBe("route_2");
    expect(restoredRoutes[1].name).toBe("Test Route 2");
  });

  test("import handles missing properties with defaults", async ({ page }) => {
    // Set up dialog handler
    page.on("dialog", async (dialog) => {
      await dialog.accept();
    });

    // Create minimal GeoJSON (missing most properties)
    const geojson = {
      type: "FeatureCollection",
      features: [
        {
          type: "Feature",
          geometry: {
            type: "LineString",
            coordinates: [[-4.4214, 36.7213], [-4.4224, 36.7223]]
          }
        }
      ]
    };

    const tempFile = path.join(DOWNLOADS_PATH, "minimal.json");
    if (!fs.existsSync(DOWNLOADS_PATH)) {
      fs.mkdirSync(DOWNLOADS_PATH, { recursive: true });
    }
    fs.writeFileSync(tempFile, JSON.stringify(geojson));

    // Open route history modal
    await page.locator("#history-button").click();
    await page.waitForTimeout(500);

    // Import file
    const [fileChooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.locator("#import-routes-button").click()
    ]);
    await fileChooser.setFiles(tempFile);
    await page.waitForTimeout(1000);

    // Verify route was imported with defaults
    const savedRoutes = await page.evaluate(() => {
      const data = localStorage.getItem('malaga_bike_routes');
      return data ? JSON.parse(data) : [];
    });

    expect(savedRoutes).toHaveLength(1);
    expect(savedRoutes[0].id).toMatch(/^imported_/);
    expect(savedRoutes[0].name).toBe("Imported Route");
    expect(savedRoutes[0].distance).toBe(0);
    expect(savedRoutes[0].coordinates).toHaveLength(2);
  });
});
