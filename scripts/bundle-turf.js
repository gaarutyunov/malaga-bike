#!/usr/bin/env node

const esbuild = require('esbuild');
const path = require('path');
const fs = require('fs');

// Create assets directory if it doesn't exist
const assetsDir = path.join(__dirname, '..', 'assets');
if (!fs.existsSync(assetsDir)) {
  fs.mkdirSync(assetsDir, { recursive: true });
}

console.log('Bundling Turf.js libraries...');

// Create entry point file
const entryContent = `
import lineIntersect from '@turf/line-intersect';
import intersect from '@turf/intersect';
import * as helpers from '@turf/helpers';

// Export to global window.turf object
window.turf = window.turf || {};
window.turf.lineIntersect = lineIntersect;
window.turf.intersect = intersect;
Object.assign(window.turf, helpers);
`;

const entryPath = path.join(__dirname, 'turf-entry.js');
fs.writeFileSync(entryPath, entryContent);

// Bundle with esbuild
esbuild.build({
  entryPoints: [entryPath],
  bundle: true,
  minify: true,
  format: 'iife',
  globalName: '__turfBundle',
  outfile: path.join(assetsDir, 'turf-bundle.js'),
  platform: 'browser',
  target: 'es2015',
}).then(() => {
  // Clean up entry file
  fs.unlinkSync(entryPath);
  console.log('[OK] Bundled Turf.js to assets/turf-bundle.js');
  console.log('Done!');
}).catch((error) => {
  console.error('Error bundling Turf.js:', error);
  // Clean up entry file even on error
  if (fs.existsSync(entryPath)) {
    fs.unlinkSync(entryPath);
  }
  process.exit(1);
});
