/**
 * WebGL Routing Bridge
 * Provides MapLibre-compatible API for WebGL renderer with routing support
 */

// Initialize routing modal state immediately
window.routingModalOpen = false;
window.calculatedRoutes = [];

// Initialize routing graph when bike lanes data is ready
function initializeRoutingGraph() {
    const data = window.malagaBikeLanesData;
    const map = window.malagaBikeMap;

    if (!data || !map) {
        console.warn('Bike lanes data or map not ready yet');
        return;
    }

    // Initialize routing graph if the function exists
    if (typeof window.initBikeLaneGraph === 'function') {
        window.initBikeLaneGraph(map, data);
        console.log('Bike lane routing graph initialized with', data.features.length, 'features');
    } else {
        console.warn('initBikeLaneGraph function not available yet, will retry...');
        setTimeout(initializeRoutingGraph, 500);
    }
}

// Listen for bike lanes data ready event from WebGL map
window.addEventListener('bikeLanesDataReady', function() {
    console.log('Received bikeLanesDataReady event');
    initializeRoutingGraph();
});

// Setup function that will be called after WebGL map loads
function setupWebGLRoutingBridge() {
    if (!window.malagaBikeMap) {
        console.warn('WebGL map not ready, retrying...');
        setTimeout(setupWebGLRoutingBridge, 100);
        return;
    }

    const map = window.malagaBikeMap;

    // If data is already loaded (race condition), initialize now
    if (window.malagaBikeLanesData) {
        console.log('Bike lanes data already loaded, initializing routing graph');
        initializeRoutingGraph();
    }
    // Otherwise, the bikeLanesDataReady event listener will handle it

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
