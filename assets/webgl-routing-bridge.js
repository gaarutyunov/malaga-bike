/**
 * WebGL Routing Bridge
 * Provides MapLibre-compatible API for WebGL renderer with routing support
 */

// Initialize routing modal state immediately
window.routingModalOpen = false;
window.calculatedRoutes = [];

// Load bike lanes data for routing (without rendering - WebGL handles that)
async function loadBikeLanesDataForRouting() {
    try {
        const response = await fetch('/assets/carriles-bici.geojson');
        const data = await response.json();

        console.log('Loaded bike lanes data:', data.features.length, 'features');

        // Store globally for routing
        window.malagaBikeLanesData = data;

        // Initialize routing graph if the function exists
        if (typeof window.initBikeLaneGraph === 'function') {
            window.initBikeLaneGraph(window.malagaBikeMap, data);
            console.log('Bike lane routing graph initialized');
        } else {
            console.warn('initBikeLaneGraph function not available yet, will retry...');
            setTimeout(loadBikeLanesDataForRouting, 500);
        }
    } catch (error) {
        console.error('Failed to load bike lanes data:', error);
    }
}

// Setup function that will be called after WebGL map loads
function setupWebGLRoutingBridge() {
    if (!window.malagaBikeMap) {
        console.warn('WebGL map not ready, retrying...');
        setTimeout(setupWebGLRoutingBridge, 100);
        return;
    }

    const map = window.malagaBikeMap;

    // Load bike lanes data for routing
    loadBikeLanesDataForRouting();

    // Add displayRouteOnMap function
    window.displayRouteOnMap = function(routeIndex) {
        const routes = window.calculatedRoutes;
        if (!routes || routeIndex >= routes.length) return;

        const route = routes[routeIndex];
        if (route && route.coordinates) {
            // Add route layer to WebGL map
            map.addRouteLayer('bike-route-highlight', route.coordinates);

            // Also add connection layer (same as route for WebGL)
            map.addRouteLayer('bike-route-connection', route.coordinates);

            // Dispatch selectRoute event
            const event = new CustomEvent('selectRoute', {
                detail: { index: routeIndex }
            });
            window.dispatchEvent(event);
        }
    };

    // Add clearRouteFromMap function
    window.clearRouteFromMap = function() {
        map.removeLayer('bike-route-highlight');
        map.removeLayer('bike-route-connection');
        map.removeLayer('destination-marker');
    };

    // Add setRoutingMode function
    window.setRoutingMode = function(enabled) {
        window.routingModalOpen = enabled;
        console.log('Routing mode set to:', enabled);
    };

    // Add setupRoutingMapClick function
    window.setupRoutingMapClick = function() {
        // Map click handling will be done in main.rs
        console.log('Routing map click setup complete');
    };

    console.log('WebGL routing bridge fully initialized');
}

// Try to setup immediately, or wait for map
if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', setupWebGLRoutingBridge);
} else {
    setupWebGLRoutingBridge();
}

// Route tracking functions
window.malagaBikeRouteTracking = {
    isTracking: false,
    isPaused: false,
    currentRoute: null,
    startTime: null,
    pauseTime: null,
    totalPausedTime: 0,
    recordedPoints: []
};

window.startRouteTracking = function() {
    const tracking = window.malagaBikeRouteTracking;
    tracking.isTracking = true;
    tracking.isPaused = false;
    tracking.startTime = Date.now();
    tracking.totalPausedTime = 0;
    tracking.recordedPoints = [];

    console.log('Route tracking started');
};

window.pauseRouteTracking = function() {
    const tracking = window.malagaBikeRouteTracking;
    if (tracking.isTracking && !tracking.isPaused) {
        tracking.isPaused = true;
        tracking.pauseTime = Date.now();
        console.log('Route tracking paused');
    }
};

window.resumeRouteTracking = function() {
    const tracking = window.malagaBikeRouteTracking;
    if (tracking.isTracking && tracking.isPaused) {
        tracking.isPaused = false;
        if (tracking.pauseTime) {
            tracking.totalPausedTime += Date.now() - tracking.pauseTime;
        }
        console.log('Route tracking resumed');
    }
};

window.stopRouteTracking = function() {
    const tracking = window.malagaBikeRouteTracking;
    if (tracking.isTracking) {
        const endTime = Date.now();
        const totalTime = endTime - tracking.startTime - tracking.totalPausedTime;

        // Save to localStorage
        const route = {
            startTime: tracking.startTime,
            endTime: endTime,
            duration: totalTime,
            distance: calculateRouteDistance(tracking.recordedPoints),
            points: tracking.recordedPoints
        };

        saveRouteToHistory(route);

        tracking.isTracking = false;
        tracking.isPaused = false;
        tracking.currentRoute = null;

        console.log('Route tracking stopped, saved to history');
    }
};

function calculateRouteDistance(points) {
    if (!points || points.length < 2) return 0;

    let totalDistance = 0;
    for (let i = 0; i < points.length - 1; i++) {
        const p1 = points[i];
        const p2 = points[i + 1];
        totalDistance += haversineDistance(p1.lat, p1.lng, p2.lat, p2.lng);
    }
    return totalDistance;
}

function haversineDistance(lat1, lon1, lat2, lon2) {
    const R = 6371000; // Earth radius in meters
    const dLat = (lat2 - lat1) * Math.PI / 180;
    const dLon = (lon2 - lon1) * Math.PI / 180;
    const a = Math.sin(dLat / 2) * Math.sin(dLat / 2) +
              Math.cos(lat1 * Math.PI / 180) * Math.cos(lat2 * Math.PI / 180) *
              Math.sin(dLon / 2) * Math.sin(dLon / 2);
    const c = 2 * Math.atan2(Math.sqrt(a), Math.sqrt(1 - a));
    return R * c;
}

function saveRouteToHistory(route) {
    const history = JSON.parse(localStorage.getItem('malaga_bike_routes') || '[]');
    history.unshift(route); // Add to beginning

    // Keep only last 50 routes
    if (history.length > 50) {
        history.splice(50);
    }

    localStorage.setItem('malaga_bike_routes', JSON.stringify(history));
}

window.getSavedRoutes = function() {
    return JSON.parse(localStorage.getItem('malaga_bike_routes') || '[]');
};

console.log('WebGL routing bridge loaded');
