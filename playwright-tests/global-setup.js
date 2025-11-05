// @ts-check

/**
 * Global setup for Playwright tests
 * This runs once before all tests start
 */
module.exports = async () => {
  console.log('[GLOBAL SETUP] Starting Playwright tests...');
  console.log('[GLOBAL SETUP] Timestamp:', new Date().toISOString());
  console.log('[GLOBAL SETUP] Node version:', process.version);
  console.log('[GLOBAL SETUP] Platform:', process.platform);
  console.log('[GLOBAL SETUP] Environment:', {
    CI: process.env.CI,
    DEBUG: process.env.DEBUG,
    RUST_LOG: process.env.RUST_LOG,
  });
};
