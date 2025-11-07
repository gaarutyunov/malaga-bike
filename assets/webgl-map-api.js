/**
 * Initialize WebGL Map API for Playwright tests
 * This creates a MapLibre-compatible API object that wraps the WebGL renderer
 */

// Wait for WASM to load and initialize the API
function initializeWebGLMapAPI() {
    // Create API object with MapLibre-compatible interface
    window.malagaBikeMap = {
        // Renderer state
        _renderer: null,
        _hasData: false,
        _userLocation: { lat: 36.7213, lng: -4.4214 },
        _locationFollowEnabled: false,

        // Get current map center
        getCenter: function() {
            // Access the renderer directly from the canvas or use default
            return this._renderer ? this._renderer.getCenter() : { lat: 36.7213, lng: -4.4214 };
        },

        // Get current zoom level
        getZoom: function() {
            return this._renderer ? this._renderer.getZoom() : 14;
        },

        // Set center
        setCenter: function(lat, lng) {
            if (this._renderer) {
                this._renderer.setCenter(lat, lng);
            }
        },

        // Fly to location with animation
        flyTo: function(options) {
            if (this._renderer && options.center) {
                const [lng, lat] = options.center;
                this._renderer.setCenter(lat, lng);
                if (options.zoom !== undefined) {
                    this._renderer.setZoom(options.zoom);
                }
            }
        },

        // Check if source exists
        hasSource: function(name) {
            return this._hasData;
        },

        // Check if layer exists
        hasLayer: function(name) {
            return this._hasData;
        },

        // Get source (dummy implementation)
        getSource: function(name) {
            return this.hasSource(name) ? { type: 'geojson' } : undefined;
        },

        // Get layer (dummy implementation)
        getLayer: function(name) {
            return this.hasLayer(name) ? { id: name } : undefined;
        },

        // Set user location
        setUserLocation: function(lat, lng) {
            this._userLocation = { lat, lng };
            window.malagaBikeUserLocation = { lat, lng };

            if (this._locationFollowEnabled && this._renderer) {
                this._renderer.setCenter(lat, lng);
            }
        },

        // Enable/disable location following
        enableLocationFollow: function(enabled) {
            this._locationFollowEnabled = enabled;
            window.malagaBikeLocationFollowEnabled = enabled;

            if (enabled && this._renderer) {
                const loc = this._userLocation;
                this._renderer.setCenter(loc.lat, loc.lng);
            }
        },

        // Check if location follow is enabled
        isLocationFollowEnabled: function() {
            return this._locationFollowEnabled;
        },

        // Get user location
        getUserLocation: function() {
            return this._userLocation;
        },

        // Internal: Set renderer reference
        _setRenderer: function(renderer) {
            this._renderer = renderer;
        },

        // Internal: Set has data flag
        _setHasData: function(hasData) {
            this._hasData = hasData;
        }
    };

    // Initialize global variables
    window.malagaBikeLocationFollowEnabled = false;
    window.malagaBikeUserLocation = { lat: 36.7213, lng: -4.4214 };

    // Create global updateUserMarker function
    window.updateUserMarker = function(mapId, lat, lng) {
        if (window.malagaBikeMap) {
            window.malagaBikeMap.setUserLocation(lat, lng);
        }
    };

    console.log('WebGL Map API initialized');
}

// Initialize immediately
initializeWebGLMapAPI();
