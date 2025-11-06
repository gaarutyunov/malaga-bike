# Debugging Webkit-Masked-URL Errors

## Problem

When running the Malaga Bike application in Safari or other webkit-based browsers, you may encounter errors with masked URLs in the stack trace:

```
r@webkit-masked-url://hidden/:27:166011
value@webkit-masked-url://hidden/:27:182883
@webkit-masked-url://hidden/:27:184904
```

This is a Safari privacy feature that masks CDN script URLs in error stack traces, making debugging difficult.

## Solution Implemented

### 1. Global Error Handler (`assets/error-handler.js`)

Added a comprehensive error tracking system that:
- Catches all window errors and unhandled promise rejections
- Logs detailed error information with context
- Tracks error history (up to 50 errors)
- Wraps `fetch` to log network requests and errors

**Usage in browser console:**
```javascript
window.printErrorLog()    // Print all captured errors
window.getErrorLog()      // Get array of error objects
window.clearErrorLog()    // Clear the error log
```

### 2. Enhanced Error Handling in JavaScript

#### draw-bike-lanes.js
- Added validation before turf.lineIntersect calls
- Enhanced error logging with lane context
- Validated MapLibre and proj4 library loading
- Added try-catch around coordinate transformations

#### search.js
- Added proj4 library validation
- Enhanced error logging for coordinate projections
- Better error context for debugging

### 3. Enhanced Logging in Rust Code

Added console logging at key points:
- Map initialization start/completion
- Bike lanes data fetching
- Geolocation tracking
- Error cases with detailed messages

## Debugging Tips

### When webkit-masked-url errors appear:

1. **Open browser console** and check for detailed error logs
2. **Use the error handler** commands:
   ```javascript
   window.printErrorLog()  // See all captured errors with full context
   ```

3. **Look for these error patterns:**
   - `Error in turf.lineIntersect` - Geometry intersection errors
   - `Error in coordinate projection` - proj4 transformation errors
   - `Failed to initialize map` - MapLibre initialization errors

4. **Check library loading:**
   ```javascript
   console.log('MapLibre:', typeof maplibregl !== 'undefined')
   console.log('proj4:', typeof proj4 !== 'undefined')
   console.log('turf:', typeof turf !== 'undefined')
   ```

5. **Enable verbose logging:** All major operations now log to console with emoji prefixes:
   - 🔄 Fetching data
   - ✅ Success
   - ❌ Error
   - ⚠️ Warning
   - 📍 Location/Map operations

## Common Error Sources

1. **CDN Libraries** - The minified libraries from CDN:
   - maplibre-gl@4.7.1
   - proj4js@2.9.2
   - @turf/intersect, @turf/line-intersect, @turf/helpers

2. **Coordinate Transformations** - Converting between EPSG:4326 (WGS84) and EPSG:25830 (UTM)

3. **Geometric Intersections** - turf.lineIntersect processing bike lane geometries

## File Changes

- `assets/error-handler.js` - New global error tracking
- `assets/draw-bike-lanes.js` - Enhanced error handling
- `assets/search.js` - Enhanced error handling
- `src/main.rs` - Enhanced console logging
- `Dioxus.toml` - Unchanged (CDN scripts remain)

## Testing

When testing in Safari/webkit browsers:
1. Open Developer Console (Cmd+Option+I)
2. Keep Console tab visible
3. Perform actions that previously caused errors
4. Check console for detailed error information
5. Use `window.printErrorLog()` to see error history
