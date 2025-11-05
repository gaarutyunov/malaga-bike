(function() {
    'use strict';

    // Helper function to get asset URL with proper base path
    function getAssetUrl(path) {
        // Get base path from <base> tag or document location
        const base = document.querySelector('base');
        const basePath = base ? base.getAttribute('href') : '/';
        // Ensure base path ends with / and path starts with /
        const normalizedBase = basePath.endsWith('/') ? basePath : basePath + '/';
        const normalizedPath = path.startsWith('/') ? path.substring(1) : path;
        return normalizedBase + normalizedPath;
    }

    // Google Places API key - NOTE: Replace with your actual API key
    // For production, use environment variables or server-side proxy
    const GOOGLE_MAPS_API_KEY = 'YOUR_API_KEY_HERE';

    // Initialize Google Places Autocomplete Service
    let autocompleteService = null;
    let placesService = null;
    let sessionToken = null;

    // Local Málaga places database
    let malagaPlaces = null;
    let useLocalDatabase = false;

    // Debounce timer
    let searchTimeout = null;
    const DEBOUNCE_DELAY = 300; // milliseconds

    // Initialize the Google Places API
    window.initGooglePlacesAPI = function() {
        if (typeof google !== 'undefined' && google.maps && google.maps.places) {
            autocompleteService = new google.maps.places.AutocompleteService();
            placesService = new google.maps.places.PlacesService(document.createElement('div'));
            sessionToken = new google.maps.places.AutocompleteSessionToken();
            console.log('Google Places API initialized');
        } else {
            console.error('Google Maps JavaScript API not loaded');
        }
    };

    // Search for places using Málaga City API
    window.searchPlaces = function(query) {
        // Clear existing timeout
        if (searchTimeout) {
            clearTimeout(searchTimeout);
        }

        if (!query || query.trim() === '') {
            // Clear results if query is empty
            const resultsContainer = document.getElementById('search-results');
            if (resultsContainer) {
                resultsContainer.innerHTML = '';
            }
            return;
        }

        // Set new timeout for debounced search
        searchTimeout = setTimeout(function() {
            // Use Málaga City API
            const apiUrl = `https://sig.malaga.eu/territorio/direcciones/geojson/?direccion=${encodeURIComponent(query)}`;

            fetch(apiUrl)
                .then(response => response.json())
                .then(data => {
                    console.log('Málaga API response:', data);
                    if (data.features && data.features.length > 0) {
                        displayMalagaResults(data.features);
                    } else {
                        displayNoResults();
                    }
                })
                .catch(error => {
                    console.error('Error fetching from Málaga API:', error);
                    displayNoResults();
                });
        }, DEBOUNCE_DELAY);
    };

    // Display Málaga API results
    function displayMalagaResults(features) {
        const resultsContainer = document.getElementById('search-results');
        if (!resultsContainer) return;

        resultsContainer.innerHTML = '';

        features.forEach(function(feature) {
            const props = feature.properties;
            const coords = feature.geometry.coordinates;

            const resultItem = document.createElement('button');
            resultItem.className = 'search-result-item';

            const nameDiv = document.createElement('div');
            nameDiv.className = 'search-result-name';
            // Format: abrtipvial nomvial, numero
            const addressParts = [];
            if (props.abrtipvial) addressParts.push(props.abrtipvial);
            if (props.nomvial) addressParts.push(props.nomvial);
            nameDiv.textContent = addressParts.join(' ') || 'Address';

            const addressDiv = document.createElement('div');
            addressDiv.className = 'search-result-address';
            addressDiv.textContent = props.numero ? 'Nº ' + props.numero : 'Málaga';

            resultItem.appendChild(nameDiv);
            resultItem.appendChild(addressDiv);

            resultItem.onclick = function() {
                selectMalagaPlace(feature);
            };

            resultsContainer.appendChild(resultItem);
        });
    }

    // Display no results message
    function displayNoResults() {
        const resultsContainer = document.getElementById('search-results');
        if (!resultsContainer) return;

        resultsContainer.innerHTML = '<div style="padding: 20px; text-align: center; color: rgba(0, 0, 0, 0.6);">No results found</div>';
    }

    // Select a place from Málaga API results
    function selectMalagaPlace(feature) {
        console.log('Select place feature:', feature);
        const props = feature.properties;
        const coords = feature.geometry.coordinates;
        console.log('Coordinates from API (UTM):', coords);

        // Málaga API returns coordinates in EPSG:25830 (ETRS89 / UTM zone 30N)
        // Need to convert to EPSG:4326 (WGS84 lat/lng)
        const utmX = coords[0];
        const utmY = coords[1];

        // Define coordinate systems
        proj4.defs('EPSG:25830', '+proj=utm +zone=30 +ellps=GRS80 +towgs84=0,0,0,0,0,0,0 +units=m +no_defs');
        proj4.defs('EPSG:4326', '+proj=longlat +datum=WGS84 +no_defs');

        // Convert from UTM to WGS84
        const [lng, lat] = proj4('EPSG:25830', 'EPSG:4326', [utmX, utmY]);
        console.log('Converted to WGS84 - lng:', lng, 'lat:', lat);

        // Validate coordinates
        if (!lng || !lat || isNaN(lng) || isNaN(lat)) {
            console.error('Invalid coordinates after conversion:', lng, lat);
            return;
        }
        if (lat < -90 || lat > 90 || lng < -180 || lng > 180) {
            console.error('Coordinates out of range after conversion:', lng, lat);
            return;
        }

        // Format: abrtipvial nomvial
        const nameParts = [];
        if (props.abrtipvial) nameParts.push(props.abrtipvial);
        if (props.nomvial) nameParts.push(props.nomvial);
        const name = nameParts.join(' ') || 'Location';
        const address = props.numero ? 'Nº ' + props.numero : 'Málaga';

        // Focus on the selected location on the map
        const map = window.malagaBikeMap;
        if (map) {
            map.flyTo({
                center: [lng, lat],
                zoom: 17,
                duration: 1500,
                essential: true
            });

            // Remove existing destination marker if it exists
            if (window.malagaDestinationMarker) {
                window.malagaDestinationMarker.remove();
            }

            // Create custom pin marker element with route button
            const el = document.createElement('div');
            el.className = 'custom-destination-marker';
            el.style.position = 'relative';
            el.style.width = '32px';
            el.style.height = '60px';
            el.style.display = 'flex';
            el.style.flexDirection = 'column';
            el.style.alignItems = 'center';
            el.style.cursor = 'pointer';

            // Add route button on top
            const routeButton = document.createElement('button');
            routeButton.className = 'route-to-pin-button';
            routeButton.style.width = '36px';
            routeButton.style.height = '36px';
            routeButton.style.borderRadius = '50%';
            routeButton.style.backgroundColor = 'color-mix(in srgb, #dc2626 45%, transparent)';
            routeButton.style.border = '2px solid rgba(255, 255, 255, 0.8)';
            routeButton.style.boxShadow = '0 2px 8px rgba(0, 0, 0, 0.2), inset 0 1px 2px rgba(255, 255, 255, 0.2)';
            routeButton.style.backdropFilter = 'blur(8px)';
            routeButton.style.WebkitBackdropFilter = 'blur(8px)';
            routeButton.style.display = 'flex';
            routeButton.style.alignItems = 'center';
            routeButton.style.justifyContent = 'center';
            routeButton.style.cursor = 'pointer';
            routeButton.style.transition = 'all 0.3s cubic-bezier(0.4, 0, 0.2, 1)';
            routeButton.style.marginBottom = '-8px';
            routeButton.style.zIndex = '10';

            const bikeIcon = document.createElement('img');
            bikeIcon.src = getAssetUrl('/bicycle.svg');
            bikeIcon.style.width = '20px';
            bikeIcon.style.height = '20px';
            bikeIcon.style.opacity = '0.7';
            bikeIcon.style.filter = 'brightness(0) saturate(100%) invert(100%)';
            bikeIcon.style.pointerEvents = 'none';
            routeButton.appendChild(bikeIcon);

            // Store coordinates for route calculation
            const lngLat = [lng, lat];

            // Route button click handler
            routeButton.onclick = function(e) {
                e.stopPropagation();
                console.log('Route button clicked for:', name, lngLat);

                // Call the bike lane route calculation function
                if (window.calculateBikeLaneRoute) {
                    window.calculateBikeLaneRoute(map, lngLat);
                } else {
                    console.error('calculateBikeLaneRoute function not available');
                }
            };

            // Hover effects for route button
            routeButton.onmouseenter = function() {
                routeButton.style.backgroundColor = 'color-mix(in srgb, #dc2626 65%, transparent)';
                routeButton.style.transform = 'scale(1.1)';
                bikeIcon.style.opacity = '1';
            };

            routeButton.onmouseleave = function() {
                routeButton.style.backgroundColor = 'color-mix(in srgb, #dc2626 45%, transparent)';
                routeButton.style.transform = 'scale(1)';
                bikeIcon.style.opacity = '0.7';
            };

            el.appendChild(routeButton);

            // Add pin icon
            const icon = document.createElement('img');
            icon.src = getAssetUrl('/pin.svg');
            icon.style.width = '32px';
            icon.style.height = '32px';
            // Darker red color #dc2626 matching the blue palette intensity (#3b82f6)
            icon.style.filter = 'brightness(0) saturate(100%) invert(19%) sepia(95%) saturate(7471%) hue-rotate(359deg) brightness(93%) contrast(95%) drop-shadow(0 2px 4px rgba(0, 0, 0, 0.3))';
            icon.style.pointerEvents = 'none';
            el.appendChild(icon);

            // Add a marker for the destination with custom element and store reference
            window.malagaDestinationMarker = new maplibregl.Marker({ element: el, anchor: 'bottom' })
                .setLngLat([lng, lat])
                .setPopup(new maplibregl.Popup().setHTML(
                    '<div><strong>' + name + '</strong><br/>' +
                    '<span style="opacity: 0.85;">' + address + '</span></div>'
                ))
                .addTo(map);
        }

        // Close the search modal
        const modalOverlay = document.getElementById('modal-overlay');
        if (modalOverlay) {
            modalOverlay.click();
        }

        console.log('Selected place:', name, lat, lng);
    }

    // Load Google Maps JavaScript API
    window.loadGoogleMapsAPI = function() {
        if (GOOGLE_MAPS_API_KEY === 'YOUR_API_KEY_HERE') {
            console.warn('Please set a valid Google Maps API key in search.js');
            return;
        }

        const script = document.createElement('script');
        script.src = `https://maps.googleapis.com/maps/api/js?key=${GOOGLE_MAPS_API_KEY}&libraries=places&callback=initGooglePlacesAPI`;
        script.async = true;
        script.defer = true;
        document.head.appendChild(script);
    };

})();
