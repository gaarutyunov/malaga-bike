(function() {
    'use strict';

    // Route tracking state
    window.malagaBikeRouteTracking = {
        isTracking: false,
        isPaused: false,
        currentRoute: null,
        trackedPoints: [],
        startTime: null,
        totalDistance: 0,
        watchId: null,
        pausedTime: 0,
        lastPauseStart: null
    };

    // Route replay state
    window.malagaBikeRouteReplay = {
        isReplaying: false,
        currentRoute: null,
        currentPointIndex: 0,
        replayMarker: null,
        replayInterval: null
    };

    // Storage key for saved routes
    const STORAGE_KEY = 'malaga_bike_routes';
    const MAX_STORED_ROUTES = 50;

    /**
     * Start tracking a new route
     */
    window.startRouteTracking = function() {
        console.log('Starting route tracking...');

        const tracking = window.malagaBikeRouteTracking;

        if (tracking.isTracking) {
            console.warn('Route tracking already in progress');
            return;
        }

        // Check if geolocation is available
        if (!navigator.geolocation) {
            console.error('Geolocation is not supported by this browser');
            window.dispatchEvent(new CustomEvent('trackingError', {
                detail: { message: 'Geolocation not supported' }
            }));
            return;
        }

        // Initialize tracking state
        tracking.isTracking = true;
        tracking.isPaused = false;
        tracking.startTime = Date.now();
        tracking.trackedPoints = [];
        tracking.totalDistance = 0;
        tracking.pausedTime = 0;
        tracking.lastPauseStart = null;
        tracking.currentRoute = {
            id: Date.now().toString(),
            startTime: tracking.startTime,
            coordinates: []
        };

        // Start watching position
        const options = {
            enableHighAccuracy: true,
            timeout: 5000,
            maximumAge: 0
        };

        tracking.watchId = navigator.geolocation.watchPosition(
            function(position) {
                handlePositionUpdate(position);
            },
            function(error) {
                console.error('Geolocation error:', error);
                window.dispatchEvent(new CustomEvent('trackingError', {
                    detail: { message: error.message }
                }));
            },
            options
        );

        console.log('Route tracking started');
        window.dispatchEvent(new CustomEvent('trackingStarted'));
    };

    /**
     * Handle position update during tracking
     */
    function handlePositionUpdate(position) {
        const tracking = window.malagaBikeRouteTracking;

        if (!tracking.isTracking || tracking.isPaused) return;

        const point = {
            lat: position.coords.latitude,
            lng: position.coords.longitude,
            timestamp: position.timestamp,
            speed: position.coords.speed,
            accuracy: position.coords.accuracy
        };

        // Calculate distance from previous point
        if (tracking.trackedPoints.length > 0) {
            const prevPoint = tracking.trackedPoints[tracking.trackedPoints.length - 1];
            const distance = calculateDistanceFromCoords(
                [prevPoint.lng, prevPoint.lat],
                [point.lng, point.lat]
            );

            // Only add point if moved more than 2 meters (reduces noise)
            if (distance > 2) {
                tracking.totalDistance += distance;
                tracking.trackedPoints.push(point);
                tracking.currentRoute.coordinates.push(point);

                // Update the progressive route visualization
                updateProgressiveRoute();

                // Dispatch event for UI updates
                window.dispatchEvent(new CustomEvent('trackingUpdate', {
                    detail: {
                        distance: tracking.totalDistance,
                        duration: Date.now() - tracking.startTime,
                        pointCount: tracking.trackedPoints.length
                    }
                }));
            }
        } else {
            // First point
            tracking.trackedPoints.push(point);
            tracking.currentRoute.coordinates.push(point);
        }
    }

    /**
     * Stop tracking and save the route
     */
    window.stopRouteTracking = function() {
        console.log('Stopping route tracking...');

        const tracking = window.malagaBikeRouteTracking;

        if (!tracking.isTracking) {
            console.warn('No route tracking in progress');
            return null;
        }

        // Stop watching position
        if (tracking.watchId !== null) {
            navigator.geolocation.clearWatch(tracking.watchId);
            tracking.watchId = null;
        }

        // Finalize route data
        const endTime = Date.now();
        // If currently paused, add the current pause duration
        let totalPausedTime = tracking.pausedTime;
        if (tracking.isPaused && tracking.lastPauseStart) {
            totalPausedTime += endTime - tracking.lastPauseStart;
        }
        const duration = endTime - tracking.startTime - totalPausedTime;
        const distance = tracking.totalDistance;
        const averageSpeed = duration > 0 ? (distance / (duration / 1000)) : 0;

        const route = {
            id: tracking.currentRoute.id,
            name: generateRouteName(tracking.startTime),
            startTime: tracking.startTime,
            endTime: endTime,
            coordinates: tracking.currentRoute.coordinates,
            distance: distance,
            duration: duration,
            averageSpeed: averageSpeed,
            pointCount: tracking.trackedPoints.length
        };

        // Save to local storage
        saveRoute(route);

        // Reset tracking state
        tracking.isTracking = false;
        tracking.isPaused = false;
        tracking.currentRoute = null;
        tracking.trackedPoints = [];
        tracking.totalDistance = 0;
        tracking.startTime = null;
        tracking.pausedTime = 0;
        tracking.lastPauseStart = null;

        // Clear progressive route from map
        clearProgressiveRoute();

        console.log('Route saved:', route);
        window.dispatchEvent(new CustomEvent('trackingStopped', { detail: { route } }));

        return route;
    };

    /**
     * Pause route tracking
     */
    window.pauseRouteTracking = function() {
        console.log('Pausing route tracking...');

        const tracking = window.malagaBikeRouteTracking;

        if (!tracking.isTracking) {
            console.warn('No route tracking in progress');
            return;
        }

        if (tracking.isPaused) {
            console.warn('Route tracking already paused');
            return;
        }

        tracking.isPaused = true;
        tracking.lastPauseStart = Date.now();

        console.log('Route tracking paused');
        window.dispatchEvent(new CustomEvent('trackingPaused'));
    };

    /**
     * Resume route tracking
     */
    window.resumeRouteTracking = function() {
        console.log('Resuming route tracking...');

        const tracking = window.malagaBikeRouteTracking;

        if (!tracking.isTracking) {
            console.warn('No route tracking in progress');
            return;
        }

        if (!tracking.isPaused) {
            console.warn('Route tracking not paused');
            return;
        }

        // Add the pause duration to total paused time
        if (tracking.lastPauseStart) {
            tracking.pausedTime += Date.now() - tracking.lastPauseStart;
            tracking.lastPauseStart = null;
        }

        tracking.isPaused = false;

        console.log('Route tracking resumed');
        window.dispatchEvent(new CustomEvent('trackingResumed'));
    };

    /**
     * Update the progressive route visualization on the map
     */
    function updateProgressiveRoute() {
        const map = window.malagaBikeMap;
        if (!map) return;

        const tracking = window.malagaBikeRouteTracking;
        const points = tracking.trackedPoints;

        if (points.length < 2) return;

        // Create GeoJSON LineString from tracked points
        const geojson = {
            type: 'Feature',
            geometry: {
                type: 'LineString',
                coordinates: points.map(p => [p.lng, p.lat])
            }
        };

        // Remove existing layer and source
        if (map.getLayer('tracked-route-glow')) {
            map.removeLayer('tracked-route-glow');
        }
        if (map.getLayer('tracked-route')) {
            map.removeLayer('tracked-route');
        }
        if (map.getSource('tracked-route')) {
            map.removeSource('tracked-route');
        }

        // Add source
        map.addSource('tracked-route', {
            type: 'geojson',
            data: geojson
        });

        // Add glow layer
        map.addLayer({
            id: 'tracked-route-glow',
            type: 'line',
            source: 'tracked-route',
            paint: {
                'line-color': '#60a5fa', // Pale blue
                'line-width': 12,
                'line-opacity': 0.4,
                'line-blur': 4
            }
        });

        // Add main layer
        map.addLayer({
            id: 'tracked-route',
            type: 'line',
            source: 'tracked-route',
            paint: {
                'line-color': '#3b82f6', // Blue
                'line-width': 4,
                'line-opacity': 0.8
            }
        });
    }

    /**
     * Clear the progressive route from the map
     */
    function clearProgressiveRoute() {
        const map = window.malagaBikeMap;
        if (!map) return;

        if (map.getLayer('tracked-route-glow')) {
            map.removeLayer('tracked-route-glow');
        }
        if (map.getLayer('tracked-route')) {
            map.removeLayer('tracked-route');
        }
        if (map.getSource('tracked-route')) {
            map.removeSource('tracked-route');
        }
    }

    /**
     * Save route to local storage
     */
    function saveRoute(route) {
        try {
            const routes = getSavedRoutes();
            routes.unshift(route); // Add to beginning

            // Limit stored routes
            if (routes.length > MAX_STORED_ROUTES) {
                routes.splice(MAX_STORED_ROUTES);
            }

            localStorage.setItem(STORAGE_KEY, JSON.stringify(routes));
            console.log('Route saved to local storage');
        } catch (error) {
            console.error('Error saving route to local storage:', error);
        }
    }

    /**
     * Get all saved routes from local storage
     */
    window.getSavedRoutes = function() {
        try {
            const data = localStorage.getItem(STORAGE_KEY);
            return data ? JSON.parse(data) : [];
        } catch (error) {
            console.error('Error loading routes from local storage:', error);
            return [];
        }
    };

    /**
     * Delete a route by ID
     */
    window.deleteRoute = function(routeId) {
        try {
            const routes = getSavedRoutes();
            const filtered = routes.filter(r => r.id !== routeId);
            localStorage.setItem(STORAGE_KEY, JSON.stringify(filtered));
            console.log('Route deleted:', routeId);
            return true;
        } catch (error) {
            console.error('Error deleting route:', error);
            return false;
        }
    };

    /**
     * Clear all saved routes
     */
    window.clearAllRoutes = function() {
        try {
            localStorage.removeItem(STORAGE_KEY);
            console.log('All routes cleared');
            return true;
        } catch (error) {
            console.error('Error clearing routes:', error);
            return false;
        }
    };

    /**
     * Start replaying a saved route
     */
    window.replayRoute = function(routeId, speed = 1) {
        console.log('Starting route replay:', routeId);

        const routes = getSavedRoutes();
        const route = routes.find(r => r.id === routeId);

        if (!route) {
            console.error('Route not found:', routeId);
            return false;
        }

        if (!route.coordinates || route.coordinates.length === 0) {
            console.error('Route has no coordinates');
            return false;
        }

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized');
            return false;
        }

        // Stop any existing replay
        stopRouteReplay();

        const replay = window.malagaBikeRouteReplay;
        replay.isReplaying = true;
        replay.currentRoute = route;
        replay.currentPointIndex = 0;

        // Display the full route path in pale blue
        displayReplayRoutePath(route);

        // Create replay marker
        const firstPoint = route.coordinates[0];
        const markerEl = document.createElement('div');
        markerEl.className = 'replay-marker';
        markerEl.style.width = '20px';
        markerEl.style.height = '20px';
        markerEl.style.borderRadius = '50%';
        markerEl.style.backgroundColor = '#3b82f6';
        markerEl.style.border = '3px solid white';
        markerEl.style.boxShadow = '0 2px 8px rgba(0,0,0,0.3)';

        replay.replayMarker = new maplibregl.Marker({ element: markerEl })
            .setLngLat([firstPoint.lng, firstPoint.lat])
            .addTo(map);

        // Center map on route
        fitMapToRoute(map, route);

        // Calculate time interval based on speed multiplier
        const baseInterval = 100; // Update every 100ms
        const interval = baseInterval / speed;

        // Start replay animation
        replay.replayInterval = setInterval(function() {
            animateReplayStep(speed);
        }, interval);

        window.dispatchEvent(new CustomEvent('replayStarted', { detail: { route } }));

        return true;
    };

    /**
     * Display the full route path for replay
     */
    function displayReplayRoutePath(route) {
        const map = window.malagaBikeMap;
        if (!map) return;

        const geojson = {
            type: 'Feature',
            geometry: {
                type: 'LineString',
                coordinates: route.coordinates.map(p => [p.lng, p.lat])
            }
        };

        // Remove existing replay layers
        if (map.getLayer('replay-route-glow')) {
            map.removeLayer('replay-route-glow');
        }
        if (map.getLayer('replay-route-base')) {
            map.removeLayer('replay-route-base');
        }
        if (map.getLayer('replay-route-progress')) {
            map.removeLayer('replay-route-progress');
        }
        if (map.getSource('replay-route')) {
            map.removeSource('replay-route');
        }
        if (map.getSource('replay-route-progress')) {
            map.removeSource('replay-route-progress');
        }

        // Add full route source (pale blue)
        map.addSource('replay-route', {
            type: 'geojson',
            data: geojson
        });

        // Add glow layer
        map.addLayer({
            id: 'replay-route-glow',
            type: 'line',
            source: 'replay-route',
            paint: {
                'line-color': '#93c5fd', // Very pale blue
                'line-width': 14,
                'line-opacity': 0.3,
                'line-blur': 6
            }
        });

        // Add base layer (pale blue, unfilled)
        map.addLayer({
            id: 'replay-route-base',
            type: 'line',
            source: 'replay-route',
            paint: {
                'line-color': '#bfdbfe', // Pale blue
                'line-width': 6,
                'line-opacity': 0.6
            }
        });

        // Add progress source (starts empty)
        map.addSource('replay-route-progress', {
            type: 'geojson',
            data: {
                type: 'Feature',
                geometry: {
                    type: 'LineString',
                    coordinates: []
                }
            }
        });

        // Add progress layer (bright blue, shows where we've been)
        map.addLayer({
            id: 'replay-route-progress',
            type: 'line',
            source: 'replay-route-progress',
            paint: {
                'line-color': '#3b82f6', // Bright blue
                'line-width': 6,
                'line-opacity': 0.9
            }
        });
    }

    /**
     * Animate one step of the replay
     */
    function animateReplayStep(speed) {
        const replay = window.malagaBikeRouteReplay;
        const route = replay.currentRoute;

        if (!replay.isReplaying || !route) {
            stopRouteReplay();
            return;
        }

        // Move to next point
        replay.currentPointIndex += speed;

        const index = Math.floor(replay.currentPointIndex);

        if (index >= route.coordinates.length) {
            // Replay finished
            console.log('Replay finished');
            stopRouteReplay();
            window.dispatchEvent(new CustomEvent('replayFinished'));
            return;
        }

        const point = route.coordinates[index];

        // Update marker position
        if (replay.replayMarker) {
            replay.replayMarker.setLngLat([point.lng, point.lat]);
        }

        // Update progress line
        updateReplayProgress(index);

        // Dispatch progress event
        const progress = (index / route.coordinates.length) * 100;
        window.dispatchEvent(new CustomEvent('replayProgress', {
            detail: {
                progress: progress,
                currentPoint: index,
                totalPoints: route.coordinates.length
            }
        }));
    }

    /**
     * Update the replay progress line
     */
    function updateReplayProgress(currentIndex) {
        const map = window.malagaBikeMap;
        if (!map) return;

        const replay = window.malagaBikeRouteReplay;
        const route = replay.currentRoute;

        if (!route || currentIndex < 1) return;

        // Get coordinates up to current point
        const progressCoords = route.coordinates
            .slice(0, currentIndex + 1)
            .map(p => [p.lng, p.lat]);

        const geojson = {
            type: 'Feature',
            geometry: {
                type: 'LineString',
                coordinates: progressCoords
            }
        };

        // Update progress source
        const source = map.getSource('replay-route-progress');
        if (source) {
            source.setData(geojson);
        }
    }

    /**
     * Stop route replay
     */
    window.stopRouteReplay = function() {
        console.log('Stopping route replay...');

        const replay = window.malagaBikeRouteReplay;

        if (!replay.isReplaying) {
            return;
        }

        // Clear interval
        if (replay.replayInterval) {
            clearInterval(replay.replayInterval);
            replay.replayInterval = null;
        }

        // Remove marker
        if (replay.replayMarker) {
            replay.replayMarker.remove();
            replay.replayMarker = null;
        }

        // Remove replay layers from map
        const map = window.malagaBikeMap;
        if (map) {
            if (map.getLayer('replay-route-glow')) {
                map.removeLayer('replay-route-glow');
            }
            if (map.getLayer('replay-route-base')) {
                map.removeLayer('replay-route-base');
            }
            if (map.getLayer('replay-route-progress')) {
                map.removeLayer('replay-route-progress');
            }
            if (map.getSource('replay-route')) {
                map.removeSource('replay-route');
            }
            if (map.getSource('replay-route-progress')) {
                map.removeSource('replay-route-progress');
            }
        }

        // Reset state
        replay.isReplaying = false;
        replay.currentRoute = null;
        replay.currentPointIndex = 0;

        window.dispatchEvent(new CustomEvent('replayStopped'));
    };

    /**
     * Fit map to show entire route
     */
    function fitMapToRoute(map, route) {
        if (!route.coordinates || route.coordinates.length === 0) return;

        const coords = route.coordinates.map(p => [p.lng, p.lat]);

        // Calculate bounds
        const bounds = coords.reduce(function(bounds, coord) {
            return bounds.extend(coord);
        }, new maplibregl.LngLatBounds(coords[0], coords[0]));

        map.fitBounds(bounds, {
            padding: 50,
            maxZoom: 15
        });
    }

    /**
     * Generate a default route name based on timestamp
     */
    function generateRouteName(timestamp) {
        const date = new Date(timestamp);
        const options = {
            month: 'short',
            day: 'numeric',
            hour: '2-digit',
            minute: '2-digit'
        };
        return `Route ${date.toLocaleDateString('en-US', options)}`;
    }

    /**
     * Calculate distance between two coordinates (helper function)
     */
    function calculateDistanceFromCoords(coord1, coord2) {
        const EARTH_RADIUS_M = 6371000;
        const [lng1, lat1] = coord1;
        const [lng2, lat2] = coord2;

        const lat1Rad = lat1 * Math.PI / 180;
        const lat2Rad = lat2 * Math.PI / 180;
        const deltaLat = (lat2 - lat1) * Math.PI / 180;
        const deltaLng = (lng2 - lng1) * Math.PI / 180;

        const a = Math.sin(deltaLat / 2) * Math.sin(deltaLat / 2) +
                  Math.cos(lat1Rad) * Math.cos(lat2Rad) *
                  Math.sin(deltaLng / 2) * Math.sin(deltaLng / 2);
        const c = 2 * Math.atan2(Math.sqrt(a), Math.sqrt(1 - a));

        return EARTH_RADIUS_M * c;
    }

    /**
     * Format distance for display
     */
    window.formatDistance = function(meters) {
        if (meters >= 1000) {
            return (meters / 1000).toFixed(2) + ' km';
        } else {
            return Math.round(meters) + ' m';
        }
    };

    /**
     * Format duration for display
     */
    window.formatDuration = function(milliseconds) {
        const seconds = Math.floor(milliseconds / 1000);
        const minutes = Math.floor(seconds / 60);
        const hours = Math.floor(minutes / 60);

        if (hours > 0) {
            return `${hours}h ${minutes % 60}m`;
        } else if (minutes > 0) {
            return `${minutes}m ${seconds % 60}s`;
        } else {
            return `${seconds}s`;
        }
    };

    /**
     * Format speed for display
     */
    window.formatSpeed = function(metersPerSecond) {
        const kmh = (metersPerSecond * 3.6).toFixed(1);
        return `${kmh} km/h`;
    };

    /**
     * Convert a route to GeoJSON Feature
     */
    function routeToGeoJSON(route) {
        // Convert coordinates array to GeoJSON LineString format [lng, lat]
        const coordinates = route.coordinates.map(coord => [coord.lng, coord.lat]);

        return {
            type: 'Feature',
            properties: {
                id: route.id,
                name: route.name,
                startTime: route.startTime,
                endTime: route.endTime,
                distance: route.distance,
                duration: route.duration,
                averageSpeed: route.averageSpeed,
                pointCount: route.pointCount
            },
            geometry: {
                type: 'LineString',
                coordinates: coordinates
            }
        };
    }

    /**
     * Convert GeoJSON Feature back to route format
     */
    function geoJSONToRoute(feature) {
        // Validate feature structure
        if (!feature || feature.type !== 'Feature') {
            throw new Error('Invalid GeoJSON feature');
        }

        if (!feature.geometry || feature.geometry.type !== 'LineString') {
            throw new Error('Feature must have LineString geometry');
        }

        if (!feature.geometry.coordinates || !Array.isArray(feature.geometry.coordinates)) {
            throw new Error('Feature must have coordinates array');
        }

        // Convert GeoJSON coordinates [lng, lat] back to our format
        const coordinates = feature.geometry.coordinates.map(coord => ({
            lng: coord[0],
            lat: coord[1],
            timestamp: null,
            speed: null,
            accuracy: null
        }));

        const props = feature.properties || {};

        return {
            id: props.id || `imported_${Date.now()}`,
            name: props.name || 'Imported Route',
            startTime: props.startTime || null,
            endTime: props.endTime || null,
            coordinates: coordinates,
            distance: props.distance || 0,
            duration: props.duration || 0,
            averageSpeed: props.averageSpeed || 0,
            pointCount: props.pointCount || coordinates.length
        };
    }

    /**
     * Export all routes as GeoJSON file
     */
    window.exportRoutes = function() {
        try {
            const routes = getSavedRoutes();

            if (routes.length === 0) {
                alert('No routes to export');
                return;
            }

            // Convert routes to GeoJSON FeatureCollection
            const geojson = {
                type: 'FeatureCollection',
                features: routes.map(routeToGeoJSON)
            };

            // Create blob and download
            const blob = new Blob([JSON.stringify(geojson, null, 2)], {
                type: 'application/json'
            });

            const url = URL.createObjectURL(blob);
            const link = document.createElement('a');
            const timestamp = new Date().toISOString().replace(/[:.]/g, '-').slice(0, -5);
            link.href = url;
            link.download = `malaga-bike-routes-${timestamp}.json`;
            document.body.appendChild(link);
            link.click();
            document.body.removeChild(link);
            URL.revokeObjectURL(url);

            console.log(`Exported ${routes.length} route(s)`);
            alert(`Successfully exported ${routes.length} route(s)`);
        } catch (error) {
            console.error('Error exporting routes:', error);
            alert('Error exporting routes: ' + error.message);
        }
    };

    /**
     * Import routes from GeoJSON file
     */
    window.importRoutes = function() {
        // Create hidden file input
        const input = document.createElement('input');
        input.type = 'file';
        input.accept = '.json,.geojson';
        input.style.display = 'none';

        input.onchange = function(e) {
            const file = e.target.files[0];
            if (!file) {
                return;
            }

            const reader = new FileReader();
            reader.onload = function(event) {
                try {
                    const geojson = JSON.parse(event.target.result);

                    // Validate GeoJSON structure
                    if (!geojson || geojson.type !== 'FeatureCollection') {
                        throw new Error('File must contain a GeoJSON FeatureCollection');
                    }

                    if (!geojson.features || !Array.isArray(geojson.features)) {
                        throw new Error('FeatureCollection must have features array');
                    }

                    // Convert features to routes
                    const importedRoutes = geojson.features.map(geoJSONToRoute);

                    if (importedRoutes.length === 0) {
                        alert('No valid routes found in file');
                        return;
                    }

                    // Get existing routes
                    const existingRoutes = getSavedRoutes();
                    const existingIds = new Set(existingRoutes.map(r => r.id));

                    // Filter out duplicates and count them
                    const newRoutes = importedRoutes.filter(r => !existingIds.has(r.id));
                    const duplicateCount = importedRoutes.length - newRoutes.length;

                    if (newRoutes.length === 0) {
                        alert('All routes in the file already exist. No new routes imported.');
                        return;
                    }

                    // Merge and save
                    const mergedRoutes = [...existingRoutes, ...newRoutes];

                    // Respect MAX_STORED_ROUTES limit
                    if (mergedRoutes.length > MAX_STORED_ROUTES) {
                        mergedRoutes.splice(MAX_STORED_ROUTES);
                    }

                    localStorage.setItem(STORAGE_KEY, JSON.stringify(mergedRoutes));

                    // Prepare success message
                    let message = `Successfully imported ${newRoutes.length} route(s)`;
                    if (duplicateCount > 0) {
                        message += `\n${duplicateCount} duplicate(s) skipped`;
                    }
                    if (mergedRoutes.length === MAX_STORED_ROUTES) {
                        message += `\nReached maximum of ${MAX_STORED_ROUTES} routes`;
                    }

                    console.log(message);
                    alert(message);

                    // Trigger route history refresh
                    window.dispatchEvent(new CustomEvent('routesImported'));

                    // Refresh the UI if the route history modal is open
                    if (window.populateRouteHistory) {
                        window.populateRouteHistory();
                    }
                } catch (error) {
                    console.error('Error importing routes:', error);
                    alert('Error importing routes: ' + error.message);
                }
            };

            reader.onerror = function() {
                alert('Error reading file');
            };

            reader.readAsText(file);
        };

        document.body.appendChild(input);
        input.click();
        document.body.removeChild(input);
    };

    console.log('Route tracking module loaded');
})();
