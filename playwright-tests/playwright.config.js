// @ts-check
const { defineConfig, devices } = require("@playwright/test");
const path = require("path");

/**
 * @see https://playwright.dev/docs/test-configuration
 */
module.exports = defineConfig({
  testDir: ".",
  /* Run tests in files in parallel */
  fullyParallel: true,
  /* Fail the build on CI if you accidentally left test.only in the source code. */
  forbidOnly: !!process.env.CI,
  /* Retry on CI only */
  retries: process.env.CI ? 2 : 0,
  /* Opt out of parallel tests on CI. */
  workers: process.env.CI ? 1 : undefined,
  /* Reporter to use. See https://playwright.dev/docs/test-reporters */
  reporter: "html",
  /* Shared settings for all the projects below. */
  use: {
    /* Collect trace when retrying the failed test. */
    trace: "retain-on-failure",
    // Reduce navigation timeout to reasonable value
    navigationTimeout: 60 * 1000, // 1 minute
    // Action timeout
    actionTimeout: 30 * 1000, // 30 seconds
    // Grant geolocation permissions globally
    permissions: ['geolocation'],
    // Set default geolocation to Malaga center
    geolocation: { latitude: 36.7213, longitude: -4.4214 },
    // Enable verbose logging
    video: 'retain-on-failure',
    screenshot: 'only-on-failure',
  },

  timeout: 2 * 60 * 1000,

  /* Configure projects for major browsers */
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"] },
    },
  ],

  /* Run your local dev server before starting the tests */
  webServer: {
    cwd: path.join(process.cwd(), ".."),
    command: 'dx serve --port 8080',
    url: 'http://127.0.0.1:8080',
    timeout: 5 * 60 * 1000,
    reuseExistingServer: !process.env.CI,
    stdout: "ignore",
    stderr: "pipe",
    // Use strict URL checking - wait for HTTP 200 response
    ignoreHTTPSErrors: false,
  },
});
