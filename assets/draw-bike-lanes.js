(function() {
    'use strict';

    // Global user marker reference
    if (!window.malagaBikeUserMarker) {
        window.malagaBikeUserMarker = null;
    }

    // Global map reference
    if (!window.malagaBikeMap) {
        window.malagaBikeMap = null;
    }

    // Global location focus state
    if (!window.malagaBikeLocationFocused) {
        window.malagaBikeLocationFocused = false;
    }

    // Global location button reference
    if (!window.malagaBikeLocationButton) {
        window.malagaBikeLocationButton = null;
    }

    // Global location icon reference
    if (!window.malagaBikeLocationIcon) {
        window.malagaBikeLocationIcon = null;
    }

    // Global control buttons references
    if (!window.malagaBikeZoomInButton) {
        window.malagaBikeZoomInButton = null;
    }
    if (!window.malagaBikeZoomOutButton) {
        window.malagaBikeZoomOutButton = null;
    }
    if (!window.malagaBikeResetButton) {
        window.malagaBikeResetButton = null;
    }

    // Function to set active control button
    window.setActiveControlButton = function(button) {
        // Deactivate all control buttons
        const allButtons = [
            window.malagaBikeZoomInButton,
            window.malagaBikeZoomOutButton,
            window.malagaBikeLocationButton,
            window.malagaBikeResetButton
        ];
        allButtons.forEach(function(btn) {
            if (btn) {
                btn.removeAttribute('data-active');
            }
        });

        // Activate the clicked button
        if (button) {
            button.setAttribute('data-active', 'true');
        }
    };

    // Custom Zoom Control with Liquid Glass Effect
    class CustomZoomControl {
        onAdd(map) {
            this._map = map;

            // Create the outer container (dock)
            this._container = document.createElement('div');
            this._container.className = 'maplibregl-ctrl glass-controls-dock';
            this._container.setAttribute('data-collapsed', 'false');

            // Zoom In Button
            const zoomInButton = document.createElement('button');
            zoomInButton.className = 'glass-control-button zoom-button';
            zoomInButton.type = 'button';
            zoomInButton.setAttribute('aria-label', 'Zoom in');

            const plusIcon = document.createElement('img');
            plusIcon.src = window.assetPaths.plus;
            plusIcon.alt = 'Zoom in';
            plusIcon.style.width = '18px';
            plusIcon.style.height = '18px';
            plusIcon.style.filter = 'invert(0%) sepia(0%) saturate(0%) brightness(0%) contrast(100%) opacity(0.5)';
            plusIcon.style.pointerEvents = 'none';
            zoomInButton.appendChild(plusIcon);

            zoomInButton.onclick = function() {
                map.zoomIn();
                window.setActiveControlButton(zoomInButton);
            };

            // Store button reference globally
            window.malagaBikeZoomInButton = zoomInButton;

            // Zoom Out Button
            const zoomOutButton = document.createElement('button');
            zoomOutButton.className = 'glass-control-button zoom-button';
            zoomOutButton.type = 'button';
            zoomOutButton.setAttribute('aria-label', 'Zoom out');

            const minusIcon = document.createElement('img');
            minusIcon.src = window.assetPaths.minus;
            minusIcon.alt = 'Zoom out';
            minusIcon.style.width = '18px';
            minusIcon.style.height = '18px';
            minusIcon.style.filter = 'invert(0%) sepia(0%) saturate(0%) brightness(0%) contrast(100%) opacity(0.5)';
            minusIcon.style.pointerEvents = 'none';
            zoomOutButton.appendChild(minusIcon);

            zoomOutButton.onclick = function() {
                map.zoomOut();
                window.setActiveControlButton(zoomOutButton);
            };

            // Store button reference globally
            window.malagaBikeZoomOutButton = zoomOutButton;

            // Location Button
            const locationButton = document.createElement('button');
            locationButton.className = 'glass-control-button location-button';
            locationButton.type = 'button';
            locationButton.setAttribute('aria-label', 'Focus on my location');

            // Create img element for the icon
            const locationIcon = document.createElement('img');
            locationIcon.src = window.assetPaths.location;
            locationIcon.alt = 'Location';
            locationIcon.style.width = '18px';
            locationIcon.style.height = '18px';
            locationIcon.style.filter = 'invert(0%) sepia(0%) saturate(0%) brightness(0%) contrast(100%) opacity(0.5)';
            locationIcon.style.pointerEvents = 'none';
            locationButton.appendChild(locationIcon);

            locationButton.onclick = function() {
                window.toggleLocationFocus();
            };

            // Store button and icon references globally
            window.malagaBikeLocationButton = locationButton;
            window.malagaBikeLocationIcon = locationIcon;

            // Reset Button
            const resetButton = document.createElement('button');
            resetButton.className = 'glass-control-button reset-button';
            resetButton.type = 'button';
            resetButton.setAttribute('aria-label', 'Reset route selection');
            resetButton.style.setProperty('display', 'none', 'important'); // Initially hidden

            const resetIcon = document.createElement('img');
            resetIcon.src = window.assetPaths.eraser;
            resetIcon.alt = 'Reset';
            resetIcon.style.width = '18px';
            resetIcon.style.height = '18px';
            resetIcon.style.filter = 'invert(0%) sepia(0%) saturate(0%) brightness(0%) contrast(100%) opacity(0.5)';
            resetIcon.style.pointerEvents = 'none';
            resetButton.appendChild(resetIcon);

            resetButton.onclick = function() {
                window.resetRouteSelection();
            };

            // Store button reference globally
            window.malagaBikeResetButton = resetButton;

            this._container.appendChild(zoomInButton);
            this._container.appendChild(zoomOutButton);
            this._container.appendChild(locationButton);
            this._container.appendChild(resetButton);

            // Store container reference globally
            window.malagaBikeControlsDock = this._container;

            return this._container;
        }

        onRemove() {
            this._container.parentNode.removeChild(this._container);
            this._map = undefined;
        }
    }

    // Calculate distance between two [lng, lat] points using Haversine formula (returns meters)
    function calculateDistance(coord1, coord2) {
        const EARTH_RADIUS_M = 6371000; // Earth's radius in meters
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

    // Calculate total length from geometry coordinates
    function calculateGeometryLength(geometry) {
        let totalLength = 0;

        if (geometry.type === 'LineString') {
            const coords = geometry.coordinates;
            for (let i = 0; i < coords.length - 1; i++) {
                totalLength += calculateDistance(coords[i], coords[i + 1]);
            }
        } else if (geometry.type === 'MultiLineString') {
            geometry.coordinates.forEach(function(line) {
                for (let i = 0; i < line.length - 1; i++) {
                    totalLength += calculateDistance(line[i], line[i + 1]);
                }
            });
        }

        return totalLength;
    }

    // Format length for display
    function formatLength(meters) {
        if (meters >= 1000) {
            return (meters / 1000).toFixed(2) + ' km';
        } else {
            return Math.round(meters) + ' m';
        }
    }

    // Initialize the map with MapLibre GL JS
    window.initMalagaBikeMap = function(containerId) {
        console.log('Initializing MapLibre map in container:', containerId);

        // Check if MapLibre GL is loaded
        if (typeof maplibregl === 'undefined') {
            console.error('MapLibre GL JS not loaded! Check if the CDN link is correct.');
            return null;
        }

        const container = document.getElementById(containerId);
        if (!container) {
            console.error('Container not found:', containerId);
            return null;
        }

        try {
            // Create the MapLibre map
            const map = new maplibregl.Map({
            container: containerId,
            style: {
                version: 8,
                sources: {
                    'osm': {
                        type: 'raster',
                        tiles: [
                            'https://a.tile.openstreetmap.org/{z}/{x}/{y}.png',
                            'https://b.tile.openstreetmap.org/{z}/{x}/{y}.png',
                            'https://c.tile.openstreetmap.org/{z}/{x}/{y}.png'
                        ],
                        tileSize: 256,
                        attribution: '© OpenStreetMap contributors | Bike lanes data: Ayuntamiento de Málaga'
                    }
                },
                layers: [
                    {
                        id: 'osm',
                        type: 'raster',
                        source: 'osm',
                        minzoom: 0,
                        maxzoom: 19
                    }
                ]
            },
            center: [-4.4214, 36.7213],
            zoom: 13,
            attributionControl: false
        });

            // Add custom liquid glass controls
            map.addControl(new CustomZoomControl(), 'top-right');

            // Add event listeners to disable auto-follow when user interacts with map
            map.on('dragstart', function() {
                if (window.malagaBikeLocationFollowEnabled) {
                    console.log('User dragged map, disabling auto-follow');
                    window.malagaBikeLocationFollowEnabled = false;
                    window.malagaBikeLocationFocused = false;
                    // Clear previous location to reset bearing calculation
                    window.malagaBikePreviousLocation = null;
                    // Reset location button appearance
                    const icon = window.malagaBikeLocationIcon;
                    if (icon) {
                        icon.src = window.assetPaths.location;
                        icon.alt = 'Location';
                        icon.parentElement.setAttribute('aria-label', 'Focus on my location');
                    }
                    window.setActiveControlButton(null);
                }
            });

            window.malagaBikeMap = map;
            console.log('MapLibre map initialized successfully');
            return map;
        } catch (error) {
            console.error('Error initializing MapLibre map:', error);
            return null;
        }
    };

    // Function to draw bike lanes on the MapLibre map
    window.drawBikeLanes = function(mapId, geojsonUrl) {
        console.log('drawBikeLanes called with:', mapId, geojsonUrl);

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized yet');
            return;
        }

        // Function to load and display bike lanes
        const loadBikeLanes = function() {
            console.log('Map loaded, fetching bike lanes from:', geojsonUrl);

            // Fetch and display the bike lanes
            fetch(geojsonUrl)
                .then(response => {
                    console.log('Fetch response: ' + response.status + ' ' + response.statusText);
                    return response.json();
                })
                .then(data => {
                    console.log('GeoJSON data loaded with ' + data.features.length + ' features');
                    console.log('Number of features: ' + data.features.length);

                    // Store the data globally for focusOnLane function
                    window.malagaBikeLanesData = data;

                    // Initialize bike lane graph for routing FIRST (adds laneIndex to properties)
                    initBikeLaneGraph(map, data);

                    // Remove existing source and layer if they exist
                    if (map.getLayer('bike-lanes-layer')) {
                        map.removeLayer('bike-lanes-layer');
                    }
                    if (map.getSource('bike-lanes')) {
                        map.removeSource('bike-lanes');
                    }

                    // Add the GeoJSON source (after graph initialization so laneIndex is present)
                    map.addSource('bike-lanes', {
                        type: 'geojson',
                        data: data
                    });

                    // Add a layer to display the bike lanes
                    map.addLayer({
                        id: 'bike-lanes-layer',
                        type: 'line',
                        source: 'bike-lanes',
                        layout: {
                            'line-join': 'round',
                            'line-cap': 'round'
                        },
                        paint: {
                            'line-color': '#10b981',
                            'line-width': 10,
                            'line-opacity': 0.8
                        }
                    });

                    console.log('Bike lanes layer added to map');

                    // Add click handler for popups and highlighting
                    map.on('click', 'bike-lanes-layer', function(e) {
                        const coordinates = e.lngLat;
                        const feature = e.features[0];
                        const props = feature.properties;
                        const geometry = feature.geometry;

                        // Handle lane selection for routing
                        if (window.malagaBikeGraph && props.laneIndex !== undefined) {
                            const laneIndex = props.laneIndex;
                            const laneName = props.DESCRIPCION || 'Unnamed Lane';

                            // Clear any existing location-to-pin route first
                            if (map.getLayer('bike-route-connection-glow')) {
                                map.removeLayer('bike-route-connection-glow');
                            }
                            if (map.getLayer('bike-route-connection')) {
                                map.removeLayer('bike-route-connection');
                            }
                            if (map.getLayer('bike-route-highlight-glow')) {
                                map.removeLayer('bike-route-highlight-glow');
                            }
                            if (map.getLayer('bike-route-highlight')) {
                                map.removeLayer('bike-route-highlight');
                            }
                            if (map.getSource('bike-route-connection')) {
                                map.removeSource('bike-route-connection');
                            }
                            if (map.getSource('bike-route')) {
                                map.removeSource('bike-route');
                            }

                            // Clear any existing lane-to-lane route highlights
                            if (map.getLayer('lane-route-highlight-glow')) {
                                map.removeLayer('lane-route-highlight-glow');
                            }
                            if (map.getLayer('lane-route-highlight')) {
                                map.removeLayer('lane-route-highlight');
                            }
                            if (map.getSource('lane-route-highlight')) {
                                map.removeSource('lane-route-highlight');
                            }

                            // If no start lane selected, set this as start
                            if (!window.selectedStartLane) {
                                window.selectedStartLane = {
                                    index: laneIndex,
                                    feature: feature,
                                    name: laneName
                                };
                                // Highlight the start lane in blue
                                highlightSelectedLanes(map, [feature]);
                                console.log(`\n🟢 START LANE SELECTED: Lane ${laneIndex} - ${laneName}`);
                                console.log('Click another lane to calculate route...\n');
                            }
                            // If start lane already selected, use this as end and calculate route
                            else if (laneIndex !== window.selectedStartLane.index) {
                                console.log(`🔴 END LANE SELECTED: Lane ${laneIndex} - ${laneName}\n`);

                                // Highlight both start and end lanes in blue
                                highlightSelectedLanes(map, [window.selectedStartLane.feature, feature]);

                                // Calculate route
                                const startLane = window.selectedStartLane;
                                const endLane = {
                                    index: laneIndex,
                                    feature: feature,
                                    name: laneName
                                };

                                console.log(`Calculating route from Lane ${startLane.index} to Lane ${endLane.index}...`);

                                const routeLanes = findRouteLanes(startLane, endLane, window.malagaBikeGraph.features);

                                if (routeLanes && routeLanes.length > 0) {
                                    // Display the route on the map
                                    displayLaneRoute(map, routeLanes);

                                    // Show reset button with animation
                                    if (window.malagaBikeResetButton) {
                                        // Remove animation class first to reset
                                        window.malagaBikeResetButton.classList.remove('reset-button-animate');

                                        // Show button
                                        window.malagaBikeResetButton.style.setProperty('display', 'flex', 'important');

                                        // Trigger reflow to restart animation
                                        void window.malagaBikeResetButton.offsetWidth;

                                        // Add animation class
                                        window.malagaBikeResetButton.classList.add('reset-button-animate');
                                    }
                                } else {
                                    console.warn('No route found between selected lanes');
                                }

                                // Reset selection
                                window.selectedStartLane = null;
                            } else {
                                console.log('⚠️  Same lane clicked - select a different end lane');
                            }

                            // Log detailed lane info
                            const endpoints = getLaneEndpoints(feature);
                            const connections = window.malagaBikeGraph.laneConnections[laneIndex] || [];

                            console.log('=== CLICKED LANE INFO ===');
                            console.log(`Lane ${laneIndex}: ${laneName}`);
                            console.log('Endpoints:');
                            endpoints.forEach((endpoint, idx) => {
                                const vKey = vertexKey(endpoint[0], endpoint[1]);
                                console.log(`  Endpoint ${idx}: [${endpoint[0].toFixed(6)}, ${endpoint[1].toFixed(6)}] (vertex: ${vKey})`);
                            });

                            console.log(`\nConnected to ${connections.length} lane(s):`);
                            connections.forEach(conn => {
                                const connectedFeature = window.malagaBikeGraph.features[conn.toLane];
                                if (connectedFeature) {
                                    const connectedName = connectedFeature.properties.DESCRIPCION || 'Unnamed';
                                    const connEndpoints = getLaneEndpoints(connectedFeature);
                                    console.log(`  → Lane ${conn.toLane}: ${connectedName}`);
                                    console.log(`    Shared vertex: ${conn.sharedVertex}`);
                                    console.log(`    Endpoints: [${connEndpoints[0][0].toFixed(6)}, ${connEndpoints[0][1].toFixed(6)}] - [${connEndpoints[1][0].toFixed(6)}, ${connEndpoints[1][1].toFixed(6)}]`);
                                }
                            });
                            console.log('=== END CLICKED LANE INFO ===\n');
                        }

                        // Calculate length from geometry
                        const lengthMeters = calculateGeometryLength(geometry);
                        const lengthFormatted = formatLength(lengthMeters);

                        const popupContent = `
                            <div>
                                <strong>${props.DESCRIPCION || 'Bike Lane'}</strong><br/>
                                ${props.DIRECCION ? '<span style="opacity: 0.85;">' + props.DIRECCION + '</span><br/>' : ''}
                                <strong>Length:</strong> <span style="opacity: 0.9;">${lengthFormatted}</span>
                            </div>
                        `;

                        new maplibregl.Popup()
                            .setLngLat(coordinates)
                            .setHTML(popupContent)
                            .addTo(map);
                    });

                    // Change cursor on hover
                    map.on('mouseenter', 'bike-lanes-layer', function() {
                        map.getCanvas().style.cursor = 'pointer';
                    });

                    map.on('mouseleave', 'bike-lanes-layer', function() {
                        map.getCanvas().style.cursor = '';
                    });

                    // Add click handler on the map to place a pin
                    map.on('click', function(e) {
                        // Don't place pin if clicking on a bike lane
                        const features = map.queryRenderedFeatures(e.point, { layers: ['bike-lanes-layer'] });
                        if (features.length > 0) {
                            return; // Let the bike lane click handler handle this
                        }

                        const lngLat = e.lngLat;
                        console.log(`Map clicked at: [${lngLat.lng}, ${lngLat.lat}]`);

                        // Convert WGS84 to UTM for API call
                        proj4.defs('EPSG:25830', '+proj=utm +zone=30 +ellps=GRS80 +towgs84=0,0,0,0,0,0,0 +units=m +no_defs');
                        proj4.defs('EPSG:4326', '+proj=longlat +datum=WGS84 +no_defs');
                        const [utmX, utmY] = proj4('EPSG:4326', 'EPSG:25830', [lngLat.lng, lngLat.lat]);

                        console.log(`Converted to UTM: x=${utmX}, y=${utmY}`);

                        // Call Málaga API to get address
                        const apiUrl = `https://sig.malaga.eu/territorio/direcciones/geojson/?longitud=${Math.round(utmX)}&latitud=${Math.round(utmY)}`;

                        fetch(apiUrl)
                            .then(response => response.json())
                            .then(data => {
                                console.log('Reverse geocode response: ' + JSON.stringify(data));

                                // Remove existing destination marker if it exists
                                if (window.malagaDestinationMarker) {
                                    window.malagaDestinationMarker.remove();
                                }

                                // Create custom pin marker element
                                const el = document.createElement('div');
                                el.className = 'custom-map-pin-marker';
                                el.style.position = 'relative';
                                el.style.width = '32px';
                                el.style.height = '32px';
                                el.style.display = 'flex';
                                el.style.alignItems = 'center';
                                el.style.justifyContent = 'center';
                                el.style.cursor = 'pointer';

                                // Add pin icon
                                const icon = document.createElement('img');
                                icon.src = window.assetPaths.pin;
                                icon.style.width = '32px';
                                icon.style.height = '32px';
                                icon.style.filter = 'brightness(0) saturate(100%) invert(19%) sepia(95%) saturate(7471%) hue-rotate(359deg) brightness(93%) contrast(95%) drop-shadow(0 2px 4px rgba(0, 0, 0, 0.3))';
                                el.appendChild(icon);

                                // Create popup content with places list
                                let popupContent = '<div style="min-width: 200px; max-width: 300px;">';

                                if (data.features && data.features.length > 0) {
                                    popupContent += '<div style="margin-bottom: 12px;">';
                                    popupContent += '<strong style="display: block; margin-bottom: 8px; font-size: 14px;">Places Found:</strong>';
                                    popupContent += '<div style="max-height: 200px; overflow-y: auto;" class="scroll-area">';

                                    data.features.forEach((feature, index) => {
                                        const props = feature.properties;
                                        const nameParts = [];
                                        if (props.abrtipvial) nameParts.push(props.abrtipvial);
                                        if (props.nomvial) nameParts.push(props.nomvial);
                                        const name = nameParts.join(' ') || 'Address';
                                        const number = props.numero ? 'Nº ' + props.numero : '';

                                        popupContent += `
                                            <div style="
                                                padding: 8px 12px;
                                                margin-bottom: 6px;
                                                background: color-mix(in srgb, white 20%, transparent);
                                                border-radius: 8px;
                                                font-size: 13px;
                                                line-height: 1.4;
                                            ">
                                                <div style="font-weight: 600; color: rgba(0, 0, 0, 0.9);">${name}</div>
                                                ${number ? '<div style="opacity: 0.75; font-size: 12px; margin-top: 2px;">' + number + '</div>' : ''}
                                            </div>
                                        `;
                                    });

                                    popupContent += '</div>';
                                    popupContent += '</div>';
                                } else {
                                    popupContent += '<div style="margin-bottom: 12px; opacity: 0.8;">Location</div>';
                                }

                                // Add bicycle route button
                                popupContent += `
                                    <button id="bike-route-btn" style="
                                        width: 100%;
                                        padding: 10px 16px;
                                        border: none;
                                        border-radius: 12px;
                                        background: color-mix(in srgb, #3b82f6 45%, transparent);
                                        backdrop-filter: blur(30px) saturate(150%) brightness(105%);
                                        -webkit-backdrop-filter: blur(30px) saturate(150%) brightness(105%);
                                        box-shadow:
                                            0 4px 16px rgba(59, 130, 246, 0.3),
                                            0 2px 8px rgba(0, 0, 0, 0.15),
                                            inset 0 1px 0 rgba(255, 255, 255, 0.3);
                                        cursor: pointer;
                                        display: flex;
                                        align-items: center;
                                        justify-content: center;
                                        gap: 8px;
                                        font-weight: 600;
                                        font-size: 14px;
                                        color: rgba(255, 255, 255, 0.95);
                                        transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
                                    ">
                                        <img src="${window.assetPaths.bicycle}" style="
                                            width: 18px;
                                            height: 18px;
                                            filter: brightness(0) invert(1);
                                            opacity: 0.95;
                                        " />
                                        <span>Find Route</span>
                                    </button>
                                `;

                                popupContent += '</div>';

                                // Create and add the marker with popup
                                const popup = new maplibregl.Popup({
                                    offset: 25,
                                    closeButton: true,
                                    closeOnClick: false
                                })
                                    .setHTML(popupContent);

                                window.malagaDestinationMarker = new maplibregl.Marker({ element: el, anchor: 'bottom' })
                                    .setLngLat(lngLat)
                                    .setPopup(popup)
                                    .addTo(map);

                                // Open the popup immediately
                                popup.addTo(map);

                                // Automatically construct route to the dropped pin
                                calculateBikeLaneRoute(map, lngLat);

                                // Add event listener to the route button after popup is added
                                setTimeout(() => {
                                    const routeBtn = document.getElementById('bike-route-btn');
                                    if (routeBtn) {
                                        routeBtn.addEventListener('mouseenter', function() {
                                            this.style.background = 'color-mix(in srgb, #3b82f6 60%, transparent)';
                                            this.style.transform = 'translateY(-1px)';
                                            this.style.boxShadow = '0 6px 20px rgba(59, 130, 246, 0.4), 0 2px 8px rgba(0, 0, 0, 0.2), inset 0 1px 0 rgba(255, 255, 255, 0.3)';
                                        });
                                        routeBtn.addEventListener('mouseleave', function() {
                                            this.style.background = 'color-mix(in srgb, #3b82f6 45%, transparent)';
                                            this.style.transform = 'translateY(0)';
                                            this.style.boxShadow = '0 4px 16px rgba(59, 130, 246, 0.3), 0 2px 8px rgba(0, 0, 0, 0.15), inset 0 1px 0 rgba(255, 255, 255, 0.3)';
                                        });
                                        routeBtn.addEventListener('click', function() {
                                            calculateBikeLaneRoute(map, lngLat);
                                        });
                                    }
                                }, 50);
                            })
                            .catch(error => {
                                console.error('Error fetching address:', error);

                                // Remove existing destination marker if it exists
                                if (window.malagaDestinationMarker) {
                                    window.malagaDestinationMarker.remove();
                                }

                                // Create custom pin marker element
                                const el = document.createElement('div');
                                el.className = 'custom-map-pin-marker';
                                el.style.position = 'relative';
                                el.style.width = '32px';
                                el.style.height = '32px';
                                el.style.display = 'flex';
                                el.style.alignItems = 'center';
                                el.style.justifyContent = 'center';
                                el.style.cursor = 'pointer';

                                const icon = document.createElement('img');
                                icon.src = window.assetPaths.pin;
                                icon.style.width = '32px';
                                icon.style.height = '32px';
                                icon.style.filter = 'brightness(0) saturate(100%) invert(19%) sepia(95%) saturate(7471%) hue-rotate(359deg) brightness(93%) contrast(95%) drop-shadow(0 2px 4px rgba(0, 0, 0, 0.3))';
                                el.appendChild(icon);

                                // Create popup content with bicycle button
                                let popupContent = '<div style="min-width: 200px; max-width: 300px;">';
                                popupContent += '<div style="margin-bottom: 12px; opacity: 0.8;">Selected Location</div>';

                                // Add bicycle route button
                                popupContent += `
                                    <button id="bike-route-btn-fallback" style="
                                        width: 100%;
                                        padding: 10px 16px;
                                        border: none;
                                        border-radius: 12px;
                                        background: color-mix(in srgb, #3b82f6 45%, transparent);
                                        backdrop-filter: blur(30px) saturate(150%) brightness(105%);
                                        -webkit-backdrop-filter: blur(30px) saturate(150%) brightness(105%);
                                        box-shadow:
                                            0 4px 16px rgba(59, 130, 246, 0.3),
                                            0 2px 8px rgba(0, 0, 0, 0.15),
                                            inset 0 1px 0 rgba(255, 255, 255, 0.3);
                                        cursor: pointer;
                                        display: flex;
                                        align-items: center;
                                        justify-content: center;
                                        gap: 8px;
                                        font-weight: 600;
                                        font-size: 14px;
                                        color: rgba(255, 255, 255, 0.95);
                                        transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
                                    ">
                                        <img src="${window.assetPaths.bicycle}" style="
                                            width: 18px;
                                            height: 18px;
                                            filter: brightness(0) invert(1);
                                            opacity: 0.95;
                                        " />
                                        <span>Find Route</span>
                                    </button>
                                `;

                                popupContent += '</div>';

                                // Create and add the marker with popup
                                const popup = new maplibregl.Popup({
                                    offset: 25,
                                    closeButton: true,
                                    closeOnClick: false
                                })
                                    .setHTML(popupContent);

                                window.malagaDestinationMarker = new maplibregl.Marker({ element: el, anchor: 'bottom' })
                                    .setLngLat(lngLat)
                                    .setPopup(popup)
                                    .addTo(map);

                                // Open the popup immediately
                                popup.addTo(map);

                                // Automatically construct route to the dropped pin
                                calculateBikeLaneRoute(map, lngLat);

                                // Add event listener to the route button after popup is added
                                setTimeout(() => {
                                    const routeBtn = document.getElementById('bike-route-btn-fallback');
                                    if (routeBtn) {
                                        routeBtn.addEventListener('mouseenter', function() {
                                            this.style.background = 'color-mix(in srgb, #3b82f6 60%, transparent)';
                                            this.style.transform = 'translateY(-1px)';
                                            this.style.boxShadow = '0 6px 20px rgba(59, 130, 246, 0.4), 0 2px 8px rgba(0, 0, 0, 0.2), inset 0 1px 0 rgba(255, 255, 255, 0.3)';
                                        });
                                        routeBtn.addEventListener('mouseleave', function() {
                                            this.style.background = 'color-mix(in srgb, #3b82f6 45%, transparent)';
                                            this.style.transform = 'translateY(0)';
                                            this.style.boxShadow = '0 4px 16px rgba(59, 130, 246, 0.3), 0 2px 8px rgba(0, 0, 0, 0.15), inset 0 1px 0 rgba(255, 255, 255, 0.3)';
                                        });
                                        routeBtn.addEventListener('click', function() {
                                            calculateBikeLaneRoute(map, lngLat);
                                        });
                                    }
                                }, 50);
                            });
                    });

                    // Fit map to bike lanes bounds
                    const bounds = new maplibregl.LngLatBounds();
                    data.features.forEach(function(feature) {
                        if (feature.geometry.type === 'LineString') {
                            feature.geometry.coordinates.forEach(function(coord) {
                                bounds.extend(coord);
                            });
                        } else if (feature.geometry.type === 'MultiLineString') {
                            feature.geometry.coordinates.forEach(function(line) {
                                line.forEach(function(coord) {
                                    bounds.extend(coord);
                                });
                            });
                        }
                    });
                    map.fitBounds(bounds, { padding: 50 });
                })
                .catch(error => {
                    console.error('Error loading bike lanes:', error);
                });
        };

        // Check if map is already loaded, otherwise wait for load event
        if (map.loaded()) {
            console.log('Map already loaded, loading bike lanes immediately');
            loadBikeLanes();
        } else {
            console.log('Map not loaded yet, waiting for load event');
            map.on('load', loadBikeLanes);
        }
    };

    // Global bike lanes data reference
    if (!window.malagaBikeLanesData) {
        window.malagaBikeLanesData = null;
    }

    // Global reference to the destination pin marker
    if (!window.malagaDestinationMarker) {
        window.malagaDestinationMarker = null;
    }

    // Helper function to highlight a bike lane feature
    function highlightBikeLane(map, feature, color) {
        color = color || '#3b82f6'; // Default to blue if no color specified

        // Remove existing highlight layers if they exist
        if (map.getLayer('bike-lane-highlight-glow')) {
            map.removeLayer('bike-lane-highlight-glow');
        }
        if (map.getLayer('bike-lane-highlight')) {
            map.removeLayer('bike-lane-highlight');
        }
        if (map.getSource('bike-lane-highlight')) {
            map.removeSource('bike-lane-highlight');
        }

        // Create a GeoJSON with just the selected feature
        const highlightData = {
            type: 'FeatureCollection',
            features: [feature]
        };

        // Add source for the highlighted lane
        map.addSource('bike-lane-highlight', {
            type: 'geojson',
            data: highlightData
        });

        // Add glow layer (wider, semi-transparent)
        map.addLayer({
            id: 'bike-lane-highlight-glow',
            type: 'line',
            source: 'bike-lane-highlight',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': color,
                'line-width': 14,
                'line-opacity': 0.4,
                'line-blur': 8
            }
        });

        // Add highlight layer (main line)
        map.addLayer({
            id: 'bike-lane-highlight',
            type: 'line',
            source: 'bike-lane-highlight',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': color,
                'line-width': 8,
                'line-opacity': 0.9
            }
        });

        // Remove highlight after 5 seconds
        setTimeout(function() {
            if (map.getLayer('bike-lane-highlight-glow')) {
                map.removeLayer('bike-lane-highlight-glow');
            }
            if (map.getLayer('bike-lane-highlight')) {
                map.removeLayer('bike-lane-highlight');
            }
            if (map.getSource('bike-lane-highlight')) {
                map.removeSource('bike-lane-highlight');
            }
        }, 5000);
    }

    // Helper function to highlight selected lanes in blue (for routing)
    function highlightSelectedLanes(map, features) {
        // Remove existing selection highlight layers if they exist
        if (map.getLayer('lane-selection-highlight-glow')) {
            map.removeLayer('lane-selection-highlight-glow');
        }
        if (map.getLayer('lane-selection-highlight')) {
            map.removeLayer('lane-selection-highlight');
        }
        if (map.getSource('lane-selection-highlight')) {
            map.removeSource('lane-selection-highlight');
        }

        // Create a GeoJSON with the selected features
        const highlightData = {
            type: 'FeatureCollection',
            features: features
        };

        // Add source for the highlighted lanes
        map.addSource('lane-selection-highlight', {
            type: 'geojson',
            data: highlightData
        });

        // Add glow layer (wider, semi-transparent)
        map.addLayer({
            id: 'lane-selection-highlight-glow',
            type: 'line',
            source: 'lane-selection-highlight',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6', // Blue color for selection
                'line-width': 16,
                'line-opacity': 0.4,
                'line-blur': 8
            }
        });

        // Add highlight layer (main line)
        map.addLayer({
            id: 'lane-selection-highlight',
            type: 'line',
            source: 'lane-selection-highlight',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6', // Blue color for selection
                'line-width': 10,
                'line-opacity': 0.9
            }
        });
    }

    // Function to focus on a specific bike lane
    window.focusOnLane = function(laneIndex) {
        console.log('focusOnLane called with index:', laneIndex);

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized yet for focusing');
            return;
        }

        const data = window.malagaBikeLanesData;
        if (!data || !data.features || laneIndex >= data.features.length) {
            console.error('Invalid lane index or no data:', laneIndex);
            return;
        }

        const feature = data.features[laneIndex];
        const props = feature.properties;
        const geometry = feature.geometry;

        // Calculate bounds for this specific lane
        const bounds = new maplibregl.LngLatBounds();
        let centerCoord = null;

        if (feature.geometry.type === 'LineString') {
            feature.geometry.coordinates.forEach(function(coord) {
                bounds.extend(coord);
            });
            // Get the middle coordinate for popup placement
            const midIndex = Math.floor(feature.geometry.coordinates.length / 2);
            centerCoord = feature.geometry.coordinates[midIndex];
        } else if (feature.geometry.type === 'MultiLineString') {
            feature.geometry.coordinates.forEach(function(line) {
                line.forEach(function(coord) {
                    bounds.extend(coord);
                });
            });
            // Get the middle coordinate of the first line for popup placement
            if (feature.geometry.coordinates[0] && feature.geometry.coordinates[0].length > 0) {
                const firstLine = feature.geometry.coordinates[0];
                const midIndex = Math.floor(firstLine.length / 2);
                centerCoord = firstLine[midIndex];
            }
        }

        // Fly to the bounds with padding
        map.fitBounds(bounds, {
            padding: 100,
            duration: 1500,
            maxZoom: 16
        });

        // Highlight the selected lane
        highlightBikeLane(map, feature);

        // Show popup with lane information after a short delay
        if (centerCoord) {
            setTimeout(function() {
                // Calculate length from geometry
                const lengthMeters = calculateGeometryLength(geometry);
                const lengthFormatted = formatLength(lengthMeters);

                const popupContent = `
                    <div>
                        <strong>${props.DESCRIPCION || 'Bike Lane'}</strong><br/>
                        ${props.DIRECCION ? '<span style="opacity: 0.85;">' + props.DIRECCION + '</span><br/>' : ''}
                        <strong>Length:</strong> <span style="opacity: 0.9;">${lengthFormatted}</span>
                    </div>
                `;

                new maplibregl.Popup()
                    .setLngLat(centerCoord)
                    .setHTML(popupContent)
                    .addTo(map);
            }, 1600); // Show popup after the fly animation completes
        }
    };

    // Function to update user location marker
    window.updateUserMarker = function(mapId, lat, lng) {
        console.log(`updateUserMarker called with: lat=${lat}, lng=${lng}`);

        const map = window.malagaBikeMap;
        if (!map) {
            console.log('Map not initialized yet for user marker');
            return;
        }

        // Store previous location for comparison
        const previousLocation = window.malagaBikeUserLocation;

        // Store user location globally for routing
        window.malagaBikeUserLocation = { lat: lat, lng: lng };
        console.log('User location stored: ' + JSON.stringify(window.malagaBikeUserLocation));

        if (window.malagaBikeUserMarker) {
            // Update existing marker position
            console.log('Updating existing marker position');
            window.malagaBikeUserMarker.setLngLat([lng, lat]);
        } else {
            // Create new marker with custom element
            console.log('Creating new user marker');

            // Create custom user location marker element with liquid glass styling
            const el = document.createElement('div');
            el.className = 'custom-user-marker';
            el.style.width = '40px';
            el.style.height = '40px';
            el.style.borderRadius = '50%';
            el.style.backgroundColor = 'color-mix(in srgb, #3b82f6 45%, transparent)';
            el.style.backdropFilter = 'blur(30px) saturate(150%) brightness(105%)';
            el.style.WebkitBackdropFilter = 'blur(30px) saturate(150%) brightness(105%)';
            el.style.border = '1px solid color-mix(in srgb, white 30%, transparent)';
            el.style.display = 'flex';
            el.style.alignItems = 'center';
            el.style.justifyContent = 'center';
            el.style.boxShadow = '0 4px 16px rgba(59, 130, 246, 0.3), 0 2px 8px rgba(0, 0, 0, 0.15)';
            el.style.cursor = 'pointer';

            // Add direction icon
            const icon = document.createElement('img');
            icon.src = window.assetPaths.direction;
            icon.style.width = '24px';
            icon.style.height = '24px';
            icon.style.opacity = '0.7';
            el.appendChild(icon);

            window.malagaBikeUserMarker = new maplibregl.Marker({
                element: el,
                anchor: 'center'
            })
            .setLngLat([lng, lat])
            .setPopup(new maplibregl.Popup().setHTML('📍 Your Location'))
            .addTo(map);
            console.log('User marker created successfully');
        }

        // Auto-follow user location if enabled
        if (window.malagaBikeLocationFollowEnabled) {
            console.log('Auto-following user location');

            // Calculate bearing if we have a previous location
            let bearing = map.getBearing(); // Keep current bearing by default
            if (window.malagaBikePreviousLocation && previousLocation) {
                const newBearing = window.calculateBearing(previousLocation, { lat, lng });

                // Only update bearing if we've moved significantly (more than 5 meters)
                // This prevents jittery rotation from GPS noise
                const distanceMoved = calculateDistance(
                    [previousLocation.lng, previousLocation.lat],
                    [lng, lat]
                );

                if (distanceMoved > 5) {
                    bearing = newBearing;
                    console.log('Calculated bearing:', bearing.toFixed(1) + '°', 'Distance moved:', distanceMoved.toFixed(1) + 'm');
                }
            }

            // Smoothly pan to the new location and rotate to follow direction
            map.easeTo({
                center: [lng, lat],
                bearing: bearing,
                duration: 1000,
                essential: true
            });
        }

        // Store current location as previous for next update
        window.malagaBikePreviousLocation = { lat, lng };

        // Recalculate route if destination exists and user has moved
        if (window.malagaDestinationMarker && previousLocation) {
            // Check if user has moved significantly (more than ~10 meters)
            const distanceMoved = calculateDistance(
                [previousLocation.lng, previousLocation.lat],
                [lng, lat]
            );

            if (distanceMoved > 10) { // More than 10 meters
                console.log('User has moved ' + distanceMoved.toFixed(1) + 'm, recalculating route');
                const destLngLat = window.malagaDestinationMarker.getLngLat();
                window.calculateBikeLaneRoute(map, { lng: destLngLat.lng, lat: destLngLat.lat });
            }
        }
    };

    // Global variable to store user location
    if (!window.malagaBikeUserLocation) {
        window.malagaBikeUserLocation = null;
    }

    // Global variable to store previous user location for bearing calculation
    if (!window.malagaBikePreviousLocation) {
        window.malagaBikePreviousLocation = null;
    }

    // Global flag to enable/disable auto-follow of user location
    if (typeof window.malagaBikeLocationFollowEnabled === 'undefined') {
        window.malagaBikeLocationFollowEnabled = false;
    }

    // Function to calculate bearing between two GPS coordinates
    // Returns bearing in degrees (0-360) where 0 is north, 90 is east, 180 is south, 270 is west
    window.calculateBearing = function(from, to) {
        const fromLat = from.lat * Math.PI / 180;
        const fromLng = from.lng * Math.PI / 180;
        const toLat = to.lat * Math.PI / 180;
        const toLng = to.lng * Math.PI / 180;

        const dLng = toLng - fromLng;

        const y = Math.sin(dLng) * Math.cos(toLat);
        const x = Math.cos(fromLat) * Math.sin(toLat) -
                  Math.sin(fromLat) * Math.cos(toLat) * Math.cos(dLng);

        const bearing = Math.atan2(y, x) * 180 / Math.PI;

        // Normalize to 0-360
        return (bearing + 360) % 360;
    };

    // Function to focus on user's current location
    window.focusOnUserLocation = function() {
        console.log('focusOnUserLocation called');

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized yet for focusing on user location');
            return;
        }

        const userMarker = window.malagaBikeUserMarker;
        if (!userMarker) {
            console.log('User location not available yet');
            return;
        }

        // Get the user's location from the marker
        const userLngLat = userMarker.getLngLat();

        // Fly to the user's location
        map.flyTo({
            center: [userLngLat.lng, userLngLat.lat],
            zoom: 16,
            duration: 1500,
            essential: true
        });
    };

    // Function to collapse/expand the controls dock
    window.setControlsCollapsed = function(collapsed) {
        const dock = window.malagaBikeControlsDock;
        if (dock) {
            dock.setAttribute('data-collapsed', collapsed ? 'true' : 'false');
        }
    };

    // Toggle function for location button (location focus -> compass reset)
    window.toggleLocationFocus = function() {
        console.log('toggleLocationFocus called, current state:', window.malagaBikeLocationFocused);

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized yet');
            return;
        }

        const icon = window.malagaBikeLocationIcon;
        const button = window.malagaBikeLocationButton;

        if (!window.malagaBikeLocationFocused) {
            // First press: Focus on user location and enable auto-follow
            const userMarker = window.malagaBikeUserMarker;
            if (!userMarker) {
                console.log('User location not available yet');
                return;
            }

            const userLngLat = userMarker.getLngLat();
            map.flyTo({
                center: [userLngLat.lng, userLngLat.lat],
                zoom: 16,
                duration: 1500,
                essential: true
            });

            // Enable auto-follow mode
            window.malagaBikeLocationFollowEnabled = true;
            console.log('Location follow mode enabled');

            // Update state and button icon
            window.malagaBikeLocationFocused = true;
            if (icon) {
                icon.src = window.assetPaths.compass;
                icon.alt = 'Compass';
                icon.parentElement.setAttribute('aria-label', 'Reset compass to north');
            }
            // Set button as active
            window.setActiveControlButton(button);
        } else {
            // Second press: Reset compass bearing to north and disable auto-follow
            map.resetNorth();

            // Disable auto-follow mode
            window.malagaBikeLocationFollowEnabled = false;
            console.log('Location follow mode disabled');

            // Clear previous location to reset bearing calculation
            window.malagaBikePreviousLocation = null;

            // Reset state and button icon
            window.malagaBikeLocationFocused = false;
            if (icon) {
                icon.src = window.assetPaths.location;
                icon.alt = 'Location';
                icon.parentElement.setAttribute('aria-label', 'Focus on my location');
            }
            // Deactivate all buttons
            window.setActiveControlButton(null);
        }
    };

    // Function to reset route selection
    window.resetRouteSelection = function() {
        console.log('Resetting route selection...');

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized yet');
            return;
        }

        // Animate reset button out before hiding
        if (window.malagaBikeResetButton) {
            window.malagaBikeResetButton.classList.remove('reset-button-animate');
            window.malagaBikeResetButton.classList.add('reset-button-hide');

            // Wait for animation to complete before hiding
            setTimeout(function() {
                if (window.malagaBikeResetButton) {
                    window.malagaBikeResetButton.classList.remove('reset-button-hide');
                    window.malagaBikeResetButton.style.setProperty('display', 'none', 'important');
                }
            }, 300); // Match animation duration
        }

        // Clear selected start lane
        window.selectedStartLane = null;

        // Remove lane-to-lane route highlight layers
        if (map.getLayer('lane-route-highlight-glow')) {
            map.removeLayer('lane-route-highlight-glow');
        }
        if (map.getLayer('lane-route-highlight')) {
            map.removeLayer('lane-route-highlight');
        }
        if (map.getSource('lane-route-highlight')) {
            map.removeSource('lane-route-highlight');
        }

        // Remove location-to-pin route layers
        if (map.getLayer('bike-route-connection-glow')) {
            map.removeLayer('bike-route-connection-glow');
        }
        if (map.getLayer('bike-route-connection')) {
            map.removeLayer('bike-route-connection');
        }
        if (map.getLayer('bike-route-highlight-glow')) {
            map.removeLayer('bike-route-highlight-glow');
        }
        if (map.getLayer('bike-route-highlight')) {
            map.removeLayer('bike-route-highlight');
        }
        if (map.getSource('bike-route-connection')) {
            map.removeSource('bike-route-connection');
        }
        if (map.getSource('bike-route')) {
            map.removeSource('bike-route');
        }

        // Remove bike lane highlight layers
        if (map.getLayer('bike-lane-highlight-glow')) {
            map.removeLayer('bike-lane-highlight-glow');
        }
        if (map.getLayer('bike-lane-highlight')) {
            map.removeLayer('bike-lane-highlight');
        }
        if (map.getSource('bike-lane-highlight')) {
            map.removeSource('bike-lane-highlight');
        }

        // Remove lane selection highlight layers (blue)
        if (map.getLayer('lane-selection-highlight-glow')) {
            map.removeLayer('lane-selection-highlight-glow');
        }
        if (map.getLayer('lane-selection-highlight')) {
            map.removeLayer('lane-selection-highlight');
        }
        if (map.getSource('lane-selection-highlight')) {
            map.removeSource('lane-selection-highlight');
        }

        // Deactivate reset button
        window.setActiveControlButton(null);

        console.log('✅ Route selection reset');
    };

    // Function to calculate and display a bike lane route
    window.calculateBikeLaneRoute = function(map, destination) {
        console.log('Calculating route to: ' + JSON.stringify(destination));

        // Clear any existing lane-to-lane route first
        window.selectedStartLane = null;
        if (map.getLayer('lane-route-highlight-glow')) {
            map.removeLayer('lane-route-highlight-glow');
        }
        if (map.getLayer('lane-route-highlight')) {
            map.removeLayer('lane-route-highlight');
        }
        if (map.getSource('lane-route-highlight')) {
            map.removeSource('lane-route-highlight');
        }

        // Get user location
        const userLocation = window.malagaBikeUserLocation;
        if (!userLocation) {
            alert('Unable to get your location. Please enable location services.');
            return;
        }

        const start = { lng: userLocation.lng, lat: userLocation.lat };
        const end = { lng: destination.lng, lat: destination.lat };

        console.log('Route from ' + JSON.stringify(start) + ' to ' + JSON.stringify(end));

        // Get bike lanes data
        const data = window.malagaBikeLanesData;
        if (!data || !data.features) {
            alert('Bike lanes data not loaded yet.');
            return;
        }

        // Find nearest bike lanes to start and end
        const startLaneInfo = findNearestLane(start, data);
        const endLaneInfo = findNearestLane(end, data);

        if (!startLaneInfo || !endLaneInfo) {
            alert('Unable to find a route through bike lanes.');
            return;
        }

        // Find bike lanes to use for the route
        const routeLanes = findRouteLanes(startLaneInfo, endLaneInfo, data);

        // Find the nearest point on the start lane to the user's position
        const startLanePoint = findNearestPointOnLane(start, startLaneInfo.feature);

        // Find the nearest point on the end lane to the destination
        const endLanePoint = findNearestPointOnLane(end, endLaneInfo.feature);

        // Remove existing route if any
        if (map.getLayer('bike-route-connection-glow')) {
            map.removeLayer('bike-route-connection-glow');
        }
        if (map.getLayer('bike-route-connection')) {
            map.removeLayer('bike-route-connection');
        }
        if (map.getLayer('bike-route-highlight-glow')) {
            map.removeLayer('bike-route-highlight-glow');
        }
        if (map.getLayer('bike-route-highlight')) {
            map.removeLayer('bike-route-highlight');
        }
        if (map.getSource('bike-route-connection')) {
            map.removeSource('bike-route-connection');
        }
        if (map.getSource('bike-route')) {
            map.removeSource('bike-route');
        }

        // Create GeoJSON with route lanes
        const routeFeatures = routeLanes.map(lane => lane.feature);
        const routeData = {
            type: 'FeatureCollection',
            features: routeFeatures
        };

        // Create connection lines (from start to first lane, from last lane to end)
        const connectionData = {
            type: 'FeatureCollection',
            features: [
                {
                    type: 'Feature',
                    geometry: {
                        type: 'LineString',
                        coordinates: [
                            [start.lng, start.lat],
                            [startLanePoint.lng, startLanePoint.lat]
                        ]
                    },
                    properties: { connection: 'start' }
                },
                {
                    type: 'Feature',
                    geometry: {
                        type: 'LineString',
                        coordinates: [
                            [endLanePoint.lng, endLanePoint.lat],
                            [end.lng, end.lat]
                        ]
                    },
                    properties: { connection: 'end' }
                }
            ]
        };

        // Add connection lines source
        map.addSource('bike-route-connection', {
            type: 'geojson',
            data: connectionData
        });

        // Add glow layer for connection lines (dashed style)
        map.addLayer({
            id: 'bike-route-connection-glow',
            type: 'line',
            source: 'bike-route-connection',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#9ca3af',
                'line-width': 8,
                'line-opacity': 0.3,
                'line-blur': 4,
                'line-dasharray': [2, 2]
            }
        });

        // Add main connection lines layer (dashed)
        map.addLayer({
            id: 'bike-route-connection',
            type: 'line',
            source: 'bike-route-connection',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#6b7280',
                'line-width': 3,
                'line-opacity': 0.7,
                'line-dasharray': [2, 2]
            }
        });

        // Add route source
        map.addSource('bike-route', {
            type: 'geojson',
            data: routeData
        });

        // Add glow layer for route
        map.addLayer({
            id: 'bike-route-highlight-glow',
            type: 'line',
            source: 'bike-route',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6',
                'line-width': 12,
                'line-opacity': 0.4,
                'line-blur': 6
            }
        });

        // Add main route highlight layer
        map.addLayer({
            id: 'bike-route-highlight',
            type: 'line',
            source: 'bike-route',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6',
                'line-width': 6,
                'line-opacity': 0.9
            }
        });

        // Calculate total distance including connection segments
        let totalDistance = 0;

        // Add distance from start to first lane
        totalDistance += calculateDistance([start.lng, start.lat], [startLanePoint.lng, startLanePoint.lat]);

        // Add bike lanes distance (use the accurate distance from Dijkstra if available)
        if (routeLanes.totalPathDistance !== undefined) {
            totalDistance += routeLanes.totalPathDistance;
        } else {
            // Fallback: calculate from geometries
            routeLanes.forEach(lane => {
                totalDistance += calculateGeometryLength(lane.feature.geometry);
            });
        }

        // Add distance from last lane to end
        totalDistance += calculateDistance([endLanePoint.lng, endLanePoint.lat], [end.lng, end.lat]);

        const distanceFormatted = formatLength(totalDistance);

        // Close previous route popup if it exists
        if (window.malagaCurrentRoutePopup) {
            window.malagaCurrentRoutePopup.remove();
        }

        // Show route info popup at destination
        window.malagaCurrentRoutePopup = new maplibregl.Popup()
            .setLngLat([end.lng, end.lat])
            .setHTML(`<div><strong>Route</strong><br/>Distance: ${distanceFormatted}</div>`)
            .addTo(map);

        // Show reset button with animation
        if (window.malagaBikeResetButton) {
            // Remove animation class first to reset
            window.malagaBikeResetButton.classList.remove('reset-button-animate');

            // Show button
            window.malagaBikeResetButton.style.setProperty('display', 'flex', 'important');

            // Trigger reflow to restart animation
            void window.malagaBikeResetButton.offsetWidth;

            // Add animation class
            window.malagaBikeResetButton.classList.add('reset-button-animate');
        }

        console.log('Route displayed, total distance:', distanceFormatted);
    };

    // Find nearest bike lane to a given location
    function findNearestLane(location, data) {
        let nearestLane = null;
        let minDistance = Infinity;

        data.features.forEach(function(feature, index) {
            const coords = feature.geometry.coordinates;
            const coordsArray = feature.geometry.type === 'LineString' ? coords : coords.flat();

            coordsArray.forEach(function(coord) {
                const dist = Math.sqrt(
                    Math.pow(coord[0] - location.lng, 2) +
                    Math.pow(coord[1] - location.lat, 2)
                );

                if (dist < minDistance) {
                    minDistance = dist;
                    nearestLane = { feature: feature, index: index, distance: dist };
                }
            });
        });

        return nearestLane;
    }

    // Get all endpoints of a lane feature
    function getLaneEndpoints(feature) {
        const endpoints = [];
        if (feature.geometry.type === 'LineString') {
            const coords = feature.geometry.coordinates;
            endpoints.push(coords[0], coords[coords.length - 1]);
        } else if (feature.geometry.type === 'MultiLineString') {
            feature.geometry.coordinates.forEach(function(lineCoords) {
                endpoints.push(lineCoords[0], lineCoords[lineCoords.length - 1]);
            });
        }
        return endpoints;
    }

    // Check if two lanes are connected (share an endpoint)
    function lanesAreConnected(lane1, lane2) {
        const endpoints1 = getLaneEndpoints(lane1);
        const endpoints2 = getLaneEndpoints(lane2);
        const connectionThreshold = 0.0001; // About 10 meters

        for (const ep1 of endpoints1) {
            for (const ep2 of endpoints2) {
                const dist = Math.sqrt(
                    Math.pow(ep1[0] - ep2[0], 2) +
                    Math.pow(ep1[1] - ep2[1], 2)
                );
                if (dist < connectionThreshold) {
                    return true;
                }
            }
        }
        return false;
    }

    // Create a unique vertex key from coordinates
    function vertexKey(lng, lat) {
        // Round to 4 decimal places (~10 meter precision)
        return Math.round(lng * 10000) + ',' + Math.round(lat * 10000);
    }

    // Find or create a vertex near a given coordinate
    function findNearVertex(lng, lat, vertices, threshold) {
        // Check if there's already a vertex very close to this point
        for (const key in vertices) {
            const vertex = vertices[key];
            const dist = Math.sqrt(
                Math.pow(vertex.lng - lng, 2) +
                Math.pow(vertex.lat - lat, 2)
            );
            if (dist < threshold) {
                return key;
            }
        }
        return null;
    }

    // Initialize bike lane graph for routing
    function initBikeLaneGraph(map, data) {
        const graph = buildLaneGraph(data);

        // Store graph globally for routing
        window.malagaBikeGraph = graph;
    }

    // Build graph where nodes are lanes and edges are connections between lanes
    function buildLaneGraph(data) {
        const lanesByVertex = {}; // vertex key -> array of lane indices using this vertex
        const laneConnections = {}; // lane index -> array of { toLane, sharedVertex, intersectionPoint }

        // First pass: group lanes by their endpoints and add lane index to properties
        data.features.forEach(function(feature, laneIndex) {
            // Add lane index to feature properties for later lookup
            feature.properties.laneIndex = laneIndex;

            const endpoints = getLaneEndpoints(feature);

            endpoints.forEach(function(endpoint) {
                const key = vertexKey(endpoint[0], endpoint[1]);

                if (!lanesByVertex[key]) {
                    lanesByVertex[key] = [];
                }

                lanesByVertex[key].push(laneIndex);
            });
        });

        // Second pass: build lane-to-lane connections based on shared endpoints
        data.features.forEach(function(feature, laneIndex) {
            laneConnections[laneIndex] = [];
            const endpoints = getLaneEndpoints(feature);
            const laneLength = calculateGeometryLength(feature.geometry);

            endpoints.forEach(function(endpoint) {
                const key = vertexKey(endpoint[0], endpoint[1]);
                const connectedLanes = lanesByVertex[key] || [];

                // Add all lanes that share this vertex (except self)
                connectedLanes.forEach(function(otherLaneIndex) {
                    if (otherLaneIndex !== laneIndex) {
                        // Check if this connection already exists
                        const exists = laneConnections[laneIndex].find(c => c.toLane === otherLaneIndex);
                        if (!exists) {
                            laneConnections[laneIndex].push({
                                toLane: otherLaneIndex,
                                sharedVertex: key,
                                type: 'endpoint'
                            });
                        }
                    }
                });
            });
        });

        // Third pass: use turf.lineIntersect to find geometric intersections
        let geometricIntersections = 0;

        // Check if turf is available
        if (typeof turf !== 'undefined' && turf.lineIntersect) {
            console.log('Using turf.lineIntersect to find lane intersections...');

            // Compare each lane with every other lane
            for (let i = 0; i < data.features.length; i++) {
                const feature1 = data.features[i];

                for (let j = i + 1; j < data.features.length; j++) {
                    const feature2 = data.features[j];

                    try {
                        // Use turf.lineIntersect to find intersection points
                        const intersections = turf.lineIntersect(feature1, feature2);

                        if (intersections && intersections.features && intersections.features.length > 0) {
                            // Found geometric intersection(s) between these lanes
                            intersections.features.forEach(function(intersectionPoint) {
                                const coords = intersectionPoint.geometry.coordinates;
                                const key = vertexKey(coords[0], coords[1]);

                                // Add connection from lane i to lane j
                                const exists1 = laneConnections[i].find(c => c.toLane === j);
                                if (!exists1) {
                                    laneConnections[i].push({
                                        toLane: j,
                                        intersectionPoint: coords,
                                        type: 'geometric'
                                    });
                                    geometricIntersections++;
                                }

                                // Add connection from lane j to lane i (bidirectional)
                                const exists2 = laneConnections[j].find(c => c.toLane === i);
                                if (!exists2) {
                                    laneConnections[j].push({
                                        toLane: i,
                                        intersectionPoint: coords,
                                        type: 'geometric'
                                    });
                                    geometricIntersections++;
                                }
                            });
                        }
                    } catch (error) {
                        // Silently skip if there's an error with this pair
                        // (e.g., invalid geometry)
                    }
                }
            }
        } else {
            console.warn('turf.lineIntersect not available - using endpoint connections only');
        }

        // Log connection statistics
        let totalConnections = 0;
        let endpointConnections = 0;
        let connectedLanes = 0;
        let isolatedLanes = 0;

        for (const laneIndex in laneConnections) {
            const numConnections = laneConnections[laneIndex].length;
            totalConnections += numConnections;

            // Count connection types
            laneConnections[laneIndex].forEach(function(conn) {
                if (conn.type === 'endpoint') {
                    endpointConnections++;
                }
            });

            if (numConnections > 0) {
                connectedLanes++;
            } else {
                isolatedLanes++;
            }
        }

        console.log('\n=== BIKE LANE GRAPH INITIALIZED ===');
        console.log(`Total lanes: ${data.features.length}`);
        console.log(`Connected lanes: ${connectedLanes}`);
        console.log(`Isolated lanes: ${isolatedLanes}`);
        console.log(`Total connections: ${totalConnections}`);
        console.log(`  - Endpoint connections: ${endpointConnections}`);
        console.log(`  - Geometric intersections: ${geometricIntersections}`);
        console.log(`Average connections per lane: ${(totalConnections / data.features.length).toFixed(1)}`);
        console.log('===================================\n');

        return { laneConnections, lanesByVertex, features: data.features };
    }

    // Find nearest vertex to a given location
    function findNearestVertex(location, vertices) {
        let nearestKey = null;
        let minDistance = Infinity;

        for (const key in vertices) {
            const vertex = vertices[key];
            const dist = Math.sqrt(
                Math.pow(vertex.lng - location.lng, 2) +
                Math.pow(vertex.lat - location.lat, 2)
            );

            if (dist < minDistance) {
                minDistance = dist;
                nearestKey = key;
            }
        }

        return nearestKey;
    }

    // Dijkstra's shortest path algorithm (vertex-based)
    function dijkstraShortestPath(vertices, startVertexKey, endVertexKey) {
        const distances = {};
        const previous = {};
        const visited = new Set();
        const queue = [];

        // Initialize distances
        for (const key in vertices) {
            distances[key] = Infinity;
        }
        distances[startVertexKey] = 0;

        // Priority queue
        queue.push({ vertexKey: startVertexKey, distance: 0 });

        while (queue.length > 0) {
            // Get vertex with smallest distance
            queue.sort((a, b) => a.distance - b.distance);
            const current = queue.shift();

            if (visited.has(current.vertexKey)) {
                continue;
            }

            visited.add(current.vertexKey);

            // Found destination
            if (current.vertexKey === endVertexKey) {
                break;
            }

            // Check all neighbors
            const vertex = vertices[current.vertexKey];
            if (!vertex) {
                console.error('Vertex not found:', current.vertexKey);
                continue;
            }

            for (const edge of vertex.edges) {
                if (visited.has(edge.toVertex)) {
                    continue;
                }

                const newDistance = distances[current.vertexKey] + edge.distance;

                if (newDistance < distances[edge.toVertex]) {
                    distances[edge.toVertex] = newDistance;
                    previous[edge.toVertex] = {
                        vertexKey: current.vertexKey,
                        laneIndex: edge.laneIndex,
                        edgeDistance: edge.distance
                    };
                    queue.push({ vertexKey: edge.toVertex, distance: newDistance });
                }
            }
        }

        // Reconstruct path (as lane indices with distances)
        const lanePath = [];
        let currentKey = endVertexKey;
        let totalDistance = distances[endVertexKey];

        if (previous[endVertexKey] === undefined && startVertexKey !== endVertexKey) {
            // No path found
            return null;
        }

        while (previous[currentKey] !== undefined) {
            const prevInfo = previous[currentKey];
            // Only add actual lane edges (not walking connections)
            if (prevInfo.laneIndex !== -1) {
                lanePath.unshift({
                    laneIndex: prevInfo.laneIndex,
                    distance: prevInfo.edgeDistance
                });
            }
            currentKey = prevInfo.vertexKey;
        }

        return { path: lanePath, distance: totalDistance };
    }

    // Find bike lanes that form the shortest route using Dijkstra's algorithm
    function findRouteLanes(startLane, endLane, data) {
        // If start and end are the same lane, just return that
        if (startLane.index === endLane.index) {
            return [startLane];
        }

        console.log('Finding route from lane', startLane.index, 'to lane', endLane.index);

        // Use the global graph if available
        const graph = window.malagaBikeGraph;
        if (!graph || !graph.laneConnections) {
            console.warn('Lane graph not initialized');
            return [startLane, endLane];
        }

        // Run Dijkstra's algorithm on the lane graph
        const pathResult = dijkstraLanePath(graph, startLane.index, endLane.index);

        if (!pathResult) {
            console.warn('No connected path found, using fallback (direct route)');
            return [startLane, endLane];
        }

        // Convert lane indices to lane objects
        const routeLanes = pathResult.path.map(function(laneIndex) {
            return {
                feature: graph.features[laneIndex],
                index: laneIndex
            };
        });

        console.log('Found complete path with', routeLanes.length, 'lanes (distance:', Math.round(pathResult.distance), 'm)');

        // Store the actual distance for use in the route display
        routeLanes.totalPathDistance = pathResult.distance;

        return routeLanes;
    }

    // BFS to find any connected path between lanes
    function dijkstraLanePath(graph, startLaneIndex, endLaneIndex) {
        const visited = new Set();
        const previous = {};
        const queue = [];

        // Start BFS from the start lane
        queue.push(startLaneIndex);
        visited.add(startLaneIndex);

        while (queue.length > 0) {
            const current = queue.shift();

            // Found the destination
            if (current === endLaneIndex) {
                break;
            }

            // Check all connected lanes
            const connections = graph.laneConnections[current] || [];
            for (const conn of connections) {
                if (!visited.has(conn.toLane)) {
                    visited.add(conn.toLane);
                    previous[conn.toLane] = current;
                    queue.push(conn.toLane);
                }
            }
        }

        // Reconstruct path
        if (previous[endLaneIndex] === undefined && startLaneIndex !== endLaneIndex) {
            console.log('No path found between lanes');
            return null;
        }

        const path = [];
        let currentLane = endLaneIndex;

        while (currentLane !== undefined) {
            path.unshift(currentLane);
            currentLane = previous[currentLane];
        }

        // Calculate total distance and log path details
        let totalDistance = 0;
        console.log('\n=== COMPLETE PATH FOUND ===');
        console.log(`Path from Lane ${startLaneIndex} to Lane ${endLaneIndex}:`);
        console.log(`Contains ${path.length} lane(s):\n`);

        path.forEach((laneIndex, idx) => {
            const feature = graph.features[laneIndex];
            const laneName = feature.properties.DESCRIPCION || 'Unnamed';
            const laneLength = calculateGeometryLength(feature.geometry);
            totalDistance += laneLength;

            console.log(`${idx + 1}. Lane ${laneIndex}: ${laneName}`);
            console.log(`   Length: ${laneLength.toFixed(1)}m`);
        });

        console.log(`\nTotal distance: ${totalDistance.toFixed(1)}m`);
        console.log('=== END PATH ===\n');

        return { path, distance: totalDistance };
    }

    // Display lane route on the map
    function displayLaneRoute(map, routeLanes) {
        // Remove existing route layers
        if (map.getLayer('lane-route-highlight-glow')) {
            map.removeLayer('lane-route-highlight-glow');
        }
        if (map.getLayer('lane-route-highlight')) {
            map.removeLayer('lane-route-highlight');
        }
        if (map.getSource('lane-route-highlight')) {
            map.removeSource('lane-route-highlight');
        }

        // Remove blue selection highlights (route will be blue anyway)
        if (map.getLayer('lane-selection-highlight-glow')) {
            map.removeLayer('lane-selection-highlight-glow');
        }
        if (map.getLayer('lane-selection-highlight')) {
            map.removeLayer('lane-selection-highlight');
        }
        if (map.getSource('lane-selection-highlight')) {
            map.removeSource('lane-selection-highlight');
        }

        // Create GeoJSON with all route lanes
        const routeFeatures = routeLanes.map(lane => lane.feature);

        // Add source with route lanes
        map.addSource('lane-route-highlight', {
            type: 'geojson',
            data: {
                type: 'FeatureCollection',
                features: routeFeatures
            }
        });

        // Add glow layer for the route (wider, semi-transparent) - blue for lane-to-lane routing
        map.addLayer({
            id: 'lane-route-highlight-glow',
            type: 'line',
            source: 'lane-route-highlight',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6', // Blue for route glow
                'line-width': 18,
                'line-opacity': 0.4,
                'line-blur': 10
            }
        });

        // Add main layer to highlight the route - blue for lane-to-lane routing
        map.addLayer({
            id: 'lane-route-highlight',
            type: 'line',
            source: 'lane-route-highlight',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6', // Blue for route
                'line-width': 10,
                'line-opacity': 0.95
            }
        });

        console.log(`✅ Route displayed on map with ${routeLanes.length} lane(s)`);
    }

    // Get first coordinate of a feature
    function getFirstCoord(feature) {
        if (feature.geometry.type === 'LineString') {
            return feature.geometry.coordinates[0];
        } else if (feature.geometry.type === 'MultiLineString') {
            return feature.geometry.coordinates[0][0];
        }
        return [0, 0];
    }

    // Find the nearest point on a bike lane to a given location
    function findNearestPointOnLane(location, feature) {
        let nearestPoint = null;
        let minDistance = Infinity;

        const coords = feature.geometry.coordinates;
        const coordsArray = feature.geometry.type === 'LineString' ? coords : coords.flat();

        // Check each coordinate in the lane
        coordsArray.forEach(function(coord) {
            const dist = Math.sqrt(
                Math.pow(coord[0] - location.lng, 2) +
                Math.pow(coord[1] - location.lat, 2)
            );

            if (dist < minDistance) {
                minDistance = dist;
                nearestPoint = { lng: coord[0], lat: coord[1] };
            }
        });

        return nearestPoint || { lng: location.lng, lat: location.lat };
    }

    // Calculate route distance
    function calculateRouteDistance(coords) {
        let totalDistance = 0;
        for (let i = 0; i < coords.length - 1; i++) {
            totalDistance += calculateDistance(coords[i], coords[i + 1]);
        }
        return totalDistance;
    }

    // Store calculated routes globally
    window.calculatedRoutes = [];

    // Routing modal state
    window.routingModalOpen = false;

    // Calculate routes for the routing modal
    window.calculateRoutesForModal = function(from, to) {
        console.log('Calculating routes from', from, 'to', to);

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized');
            return;
        }

        const data = window.malagaBikeLanesData;
        if (!data || !data.features) {
            console.error('Bike lanes data not loaded');
            return;
        }

        const start = { lng: from.lng, lat: from.lat };
        const end = { lng: to.lng, lat: to.lat };

        // Find nearest bike lanes to start and end
        const startLaneInfo = findNearestLane(start, data);
        const endLaneInfo = findNearestLane(end, data);

        if (!startLaneInfo || !endLaneInfo) {
            console.error('Unable to find route through bike lanes');
            return;
        }

        console.log('Start lane:', startLaneInfo.feature.properties.DESCRIPCION);
        console.log('End lane:', endLaneInfo.feature.properties.DESCRIPCION);

        // Find the shortest route
        const routeLanes = findRouteLanes(startLaneInfo, endLaneInfo, data);

        if (!routeLanes || routeLanes.length === 0) {
            console.error('No route found');
            return;
        }

        // Calculate total distance
        let totalDistance = 0;

        // Add distance from start to first lane
        const startLanePoint = findNearestPointOnLane(start, startLaneInfo.feature);
        totalDistance += calculateDistance([start.lng, start.lat], [startLanePoint.lng, startLanePoint.lat]);

        // Add distance for all lanes
        for (const laneInfo of routeLanes) {
            const laneLength = calculateGeometryLength(laneInfo.feature.geometry);
            totalDistance += laneLength;
        }

        // Add distance from last lane to end
        const endLanePoint = findNearestPointOnLane(end, endLaneInfo.feature);
        totalDistance += calculateDistance([endLanePoint.lng, endLanePoint.lat], [end.lng, end.lat]);

        // Calculate estimated duration (assuming average bike speed of 15 km/h)
        const durationMinutes = (totalDistance / 1000) / 15 * 60;

        // Store the route
        window.calculatedRoutes = [{
            distance: totalDistance,
            duration_minutes: durationMinutes,
            lanes: routeLanes,
            startPoint: start,
            endPoint: end,
            startLanePoint: startLanePoint,
            endLanePoint: endLanePoint
        }];

        console.log('Route calculated:', {
            distance: totalDistance.toFixed(2) + 'm',
            duration: durationMinutes.toFixed(1) + 'min',
            lanes: routeLanes.length
        });

        // Notify Rust/Dioxus about the calculated routes
        // We'll use a custom event to pass the data back
        const event = new CustomEvent('routesCalculated', {
            detail: {
                routes: [{
                    distance: totalDistance,
                    duration_minutes: durationMinutes
                }]
            }
        });
        window.dispatchEvent(event);
    };

    // Helper function to extract coordinates from GeoJSON geometry
    function extractCoordinates(geometry) {
        if (geometry.type === 'LineString') {
            return geometry.coordinates;
        } else if (geometry.type === 'MultiLineString') {
            // Flatten array of arrays into single array of coordinates
            return geometry.coordinates.flat();
        }
        return [];
    }

    // Display a specific route on the map
    window.displayRouteOnMap = function(routeIndex) {
        console.log('Displaying route', routeIndex);

        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized');
            return;
        }

        const route = window.calculatedRoutes[routeIndex];
        if (!route) {
            console.error('Route not found');
            return;
        }

        // Remove existing route layers
        if (map.getLayer('bike-route-connection-glow')) {
            map.removeLayer('bike-route-connection-glow');
        }
        if (map.getLayer('bike-route-connection')) {
            map.removeLayer('bike-route-connection');
        }
        if (map.getLayer('bike-route-highlight-glow')) {
            map.removeLayer('bike-route-highlight-glow');
        }
        if (map.getLayer('bike-route-highlight')) {
            map.removeLayer('bike-route-highlight');
        }
        if (map.getSource('bike-route-connection')) {
            map.removeSource('bike-route-connection');
        }
        if (map.getSource('bike-route')) {
            map.removeSource('bike-route');
        }

        // Create GeoJSON with route lanes
        const routeFeatures = route.lanes.map(lane => lane.feature);
        const routeData = {
            type: 'FeatureCollection',
            features: routeFeatures
        };

        // Create connection lines
        const connectionData = {
            type: 'FeatureCollection',
            features: [
                {
                    type: 'Feature',
                    geometry: {
                        type: 'LineString',
                        coordinates: [
                            [route.startPoint.lng, route.startPoint.lat],
                            [route.startLanePoint.lng, route.startLanePoint.lat]
                        ]
                    }
                },
                {
                    type: 'Feature',
                    geometry: {
                        type: 'LineString',
                        coordinates: [
                            [route.endLanePoint.lng, route.endLanePoint.lat],
                            [route.endPoint.lng, route.endPoint.lat]
                        ]
                    }
                }
            ]
        };

        // Add route layers with glow effect
        map.addSource('bike-route', {
            type: 'geojson',
            data: routeData
        });

        // Add glow layer
        map.addLayer({
            id: 'bike-route-highlight-glow',
            type: 'line',
            source: 'bike-route',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6',
                'line-width': 12,
                'line-blur': 8,
                'line-opacity': 0.4
            }
        });

        // Add main route layer
        map.addLayer({
            id: 'bike-route-highlight',
            type: 'line',
            source: 'bike-route',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#3b82f6',
                'line-width': 6,
                'line-opacity': 0.8
            }
        });

        // Add connection lines
        map.addSource('bike-route-connection', {
            type: 'geojson',
            data: connectionData
        });

        // Add connection glow layer
        map.addLayer({
            id: 'bike-route-connection-glow',
            type: 'line',
            source: 'bike-route-connection',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#6366f1',
                'line-width': 10,
                'line-blur': 6,
                'line-opacity': 0.3,
                'line-dasharray': [2, 2]
            }
        });

        // Add connection lines
        map.addLayer({
            id: 'bike-route-connection',
            type: 'line',
            source: 'bike-route-connection',
            layout: {
                'line-join': 'round',
                'line-cap': 'round'
            },
            paint: {
                'line-color': '#6366f1',
                'line-width': 4,
                'line-opacity': 0.6,
                'line-dasharray': [2, 2]
            }
        });

        // Fit map to route bounds
        const coordinates = [];
        coordinates.push([route.startPoint.lng, route.startPoint.lat]);
        coordinates.push([route.endPoint.lng, route.endPoint.lat]);

        for (const laneInfo of route.lanes) {
            const coords = extractCoordinates(laneInfo.feature.geometry);
            coordinates.push(...coords);
        }

        const bounds = coordinates.reduce((bounds, coord) => {
            return bounds.extend(coord);
        }, new maplibregl.LngLatBounds(coordinates[0], coordinates[0]));

        map.fitBounds(bounds, {
            padding: { top: 100, bottom: 200, left: 50, right: 50 },
            duration: 1000
        });

        console.log('Route displayed on map');
    };

    // Clear route from map
    window.clearRouteFromMap = function() {
        const map = window.malagaBikeMap;
        if (!map) {
            return;
        }

        // Remove all route layers
        if (map.getLayer('bike-route-connection-glow')) {
            map.removeLayer('bike-route-connection-glow');
        }
        if (map.getLayer('bike-route-connection')) {
            map.removeLayer('bike-route-connection');
        }
        if (map.getLayer('bike-route-highlight-glow')) {
            map.removeLayer('bike-route-highlight-glow');
        }
        if (map.getLayer('bike-route-highlight')) {
            map.removeLayer('bike-route-highlight');
        }
        if (map.getSource('bike-route-connection')) {
            map.removeSource('bike-route-connection');
        }
        if (map.getSource('bike-route')) {
            map.removeSource('bike-route');
        }

        // Clear calculated routes
        window.calculatedRoutes = [];

        console.log('Route cleared from map');
    };

    // Enable/disable routing mode (map clicks set destination)
    window.setRoutingMode = function(enabled) {
        window.routingModalOpen = enabled;
        console.log('Routing mode:', enabled ? 'enabled' : 'disabled');
    };

    // Add map click handler for setting routing destination
    window.setupRoutingMapClick = function() {
        const map = window.malagaBikeMap;
        if (!map) {
            console.error('Map not initialized');
            return;
        }

        map.on('click', function(e) {
            if (window.routingModalOpen) {
                const lngLat = e.lngLat;
                console.log('Map clicked for routing:', lngLat);

                // Dispatch event to Rust with the clicked location
                const event = new CustomEvent('mapClickedForRouting', {
                    detail: {
                        lng: lngLat.lng,
                        lat: lngLat.lat
                    }
                });
                window.dispatchEvent(event);
            }
        });

        console.log('Routing map click handler set up');
    };

})();
