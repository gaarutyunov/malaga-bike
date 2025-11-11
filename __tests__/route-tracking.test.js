/**
 * @jest-environment jsdom
 */

// Mock localStorage
const localStorageMock = (() => {
    let store = {};
    return {
        getItem: (key) => store[key] || null,
        setItem: (key, value) => { store[key] = value.toString(); },
        removeItem: (key) => { delete store[key]; },
        clear: () => { store = {}; }
    };
})();

global.localStorage = localStorageMock;

// Mock navigator.geolocation
const mockGeolocation = {
    watchPosition: jest.fn(),
    clearWatch: jest.fn(),
    getCurrentPosition: jest.fn()
};

global.navigator.geolocation = mockGeolocation;

// Mock maplibregl
global.maplibregl = {
    Marker: jest.fn().mockImplementation(() => ({
        setLngLat: jest.fn().mockReturnThis(),
        addTo: jest.fn().mockReturnThis(),
        remove: jest.fn()
    })),
    LngLatBounds: jest.fn().mockImplementation(() => ({
        extend: jest.fn().mockReturnThis()
    }))
};

// Load the route tracking module
const fs = require('fs');
const path = require('path');
const routeTrackingCode = fs.readFileSync(
    path.join(__dirname, '../assets/route-tracking.js'),
    'utf8'
);

describe('Route Tracking Module', () => {
    beforeEach(() => {
        // Clear localStorage
        localStorage.clear();

        // Reset window globals
        window.malagaBikeRouteTracking = {
            isTracking: false,
            currentRoute: null,
            trackedPoints: [],
            startTime: null,
            totalDistance: 0,
            watchId: null
        };

        window.malagaBikeRouteReplay = {
            isReplaying: false,
            currentRoute: null,
            currentPointIndex: 0,
            replayMarker: null,
            replayInterval: null
        };

        window.malagaBikeMap = null;

        // Reset geolocation mocks
        mockGeolocation.watchPosition.mockClear();
        mockGeolocation.clearWatch.mockClear();

        // Evaluate the code to set up functions
        eval(routeTrackingCode);
    });

    describe('Local Storage Functions', () => {
        test('getSavedRoutes returns empty array when no routes exist', () => {
            const routes = window.getSavedRoutes();
            expect(routes).toEqual([]);
        });

        test('getSavedRoutes returns parsed routes from localStorage', () => {
            const mockRoutes = [
                {
                    id: '1234567890',
                    name: 'Test Route',
                    distance: 1000,
                    duration: 60000
                }
            ];
            localStorage.setItem('malaga_bike_routes', JSON.stringify(mockRoutes));

            const routes = window.getSavedRoutes();
            expect(routes).toEqual(mockRoutes);
        });

        test('deleteRoute removes specific route by ID', () => {
            const mockRoutes = [
                { id: '1', name: 'Route 1' },
                { id: '2', name: 'Route 2' },
                { id: '3', name: 'Route 3' }
            ];
            localStorage.setItem('malaga_bike_routes', JSON.stringify(mockRoutes));

            const success = window.deleteRoute('2');
            expect(success).toBe(true);

            const routes = window.getSavedRoutes();
            expect(routes).toHaveLength(2);
            expect(routes.find(r => r.id === '2')).toBeUndefined();
        });

        test('clearAllRoutes removes all routes from storage', () => {
            const mockRoutes = [
                { id: '1', name: 'Route 1' },
                { id: '2', name: 'Route 2' }
            ];
            localStorage.setItem('malaga_bike_routes', JSON.stringify(mockRoutes));

            const success = window.clearAllRoutes();
            expect(success).toBe(true);

            const routes = window.getSavedRoutes();
            expect(routes).toEqual([]);
        });

        test('handles corrupted localStorage data gracefully', () => {
            localStorage.setItem('malaga_bike_routes', 'invalid json{');

            const routes = window.getSavedRoutes();
            expect(routes).toEqual([]);
        });
    });

    describe('Format Functions', () => {
        test('formatDistance formats meters correctly', () => {
            expect(window.formatDistance(500)).toBe('500 m');
            expect(window.formatDistance(999)).toBe('999 m');
        });

        test('formatDistance formats kilometers correctly', () => {
            expect(window.formatDistance(1000)).toBe('1.00 km');
            expect(window.formatDistance(5500)).toBe('5.50 km');
            expect(window.formatDistance(12345)).toBe('12.35 km');
        });

        test('formatDuration formats seconds correctly', () => {
            expect(window.formatDuration(5000)).toBe('5s');
            expect(window.formatDuration(45000)).toBe('45s');
        });

        test('formatDuration formats minutes and seconds correctly', () => {
            expect(window.formatDuration(60000)).toBe('1m 0s');
            expect(window.formatDuration(125000)).toBe('2m 5s');
        });

        test('formatDuration formats hours and minutes correctly', () => {
            expect(window.formatDuration(3600000)).toBe('1h 0m');
            expect(window.formatDuration(5400000)).toBe('1h 30m');
            expect(window.formatDuration(7265000)).toBe('2h 1m');
        });

        test('formatSpeed converts m/s to km/h correctly', () => {
            expect(window.formatSpeed(0)).toBe('0.0 km/h');
            expect(window.formatSpeed(5)).toBe('18.0 km/h'); // 5 m/s = 18 km/h
            expect(window.formatSpeed(10)).toBe('36.0 km/h'); // 10 m/s = 36 km/h
            expect(window.formatSpeed(2.78)).toBe('10.0 km/h'); // ~2.78 m/s = ~10 km/h
        });
    });

    describe('Route Tracking', () => {
        test('startRouteTracking initializes tracking state', () => {
            window.startRouteTracking();

            const tracking = window.malagaBikeRouteTracking;
            expect(tracking.isTracking).toBe(true);
            expect(tracking.trackedPoints).toEqual([]);
            expect(tracking.totalDistance).toBe(0);
            expect(tracking.startTime).toBeDefined();
            expect(tracking.currentRoute).toBeDefined();
            expect(tracking.currentRoute.id).toBeDefined();
        });

        test('startRouteTracking starts geolocation watch', () => {
            window.startRouteTracking();

            expect(mockGeolocation.watchPosition).toHaveBeenCalledTimes(1);
            expect(mockGeolocation.watchPosition).toHaveBeenCalledWith(
                expect.any(Function),
                expect.any(Function),
                expect.objectContaining({
                    enableHighAccuracy: true
                })
            );
        });

        test('startRouteTracking does not start if already tracking', () => {
            window.malagaBikeRouteTracking.isTracking = true;

            window.startRouteTracking();

            expect(mockGeolocation.watchPosition).not.toHaveBeenCalled();
        });

        test('stopRouteTracking clears geolocation watch', () => {
            window.malagaBikeRouteTracking.isTracking = true;
            window.malagaBikeRouteTracking.watchId = 12345;
            window.malagaBikeRouteTracking.startTime = Date.now() - 60000;
            window.malagaBikeRouteTracking.totalDistance = 1000;
            window.malagaBikeRouteTracking.currentRoute = {
                id: '123',
                coordinates: [
                    { lat: 36.7213, lng: -4.4214, timestamp: Date.now() }
                ]
            };
            window.malagaBikeRouteTracking.trackedPoints = [
                { lat: 36.7213, lng: -4.4214, timestamp: Date.now() }
            ];

            const route = window.stopRouteTracking();

            expect(mockGeolocation.clearWatch).toHaveBeenCalledWith(12345);
            expect(window.malagaBikeRouteTracking.isTracking).toBe(false);
            expect(route).toBeDefined();
            expect(route.distance).toBe(1000);
        });

        test('stopRouteTracking returns null if not tracking', () => {
            window.malagaBikeRouteTracking.isTracking = false;

            const route = window.stopRouteTracking();

            expect(route).toBeNull();
            expect(mockGeolocation.clearWatch).not.toHaveBeenCalled();
        });

        test('stopRouteTracking saves route to localStorage', () => {
            window.malagaBikeRouteTracking.isTracking = true;
            window.malagaBikeRouteTracking.startTime = Date.now() - 60000;
            window.malagaBikeRouteTracking.totalDistance = 1500;
            window.malagaBikeRouteTracking.currentRoute = {
                id: '123',
                coordinates: [
                    { lat: 36.7213, lng: -4.4214, timestamp: Date.now() - 60000 },
                    { lat: 36.7223, lng: -4.4224, timestamp: Date.now() }
                ]
            };
            window.malagaBikeRouteTracking.trackedPoints = [
                { lat: 36.7213, lng: -4.4214, timestamp: Date.now() - 60000 },
                { lat: 36.7223, lng: -4.4224, timestamp: Date.now() }
            ];

            const route = window.stopRouteTracking();

            const savedRoutes = window.getSavedRoutes();
            expect(savedRoutes).toHaveLength(1);
            expect(savedRoutes[0].id).toBe(route.id);
            expect(savedRoutes[0].distance).toBe(1500);
        });

        test('storage limits routes to MAX_STORED_ROUTES (50)', () => {
            // Create 51 routes
            const routes = Array.from({ length: 51 }, (_, i) => ({
                id: String(i),
                name: `Route ${i}`,
                distance: 1000
            }));

            // Save first 50
            routes.slice(0, 50).forEach(route => {
                window.malagaBikeRouteTracking.isTracking = true;
                window.malagaBikeRouteTracking.startTime = Date.now();
                window.malagaBikeRouteTracking.totalDistance = route.distance;
                window.malagaBikeRouteTracking.currentRoute = {
                    id: route.id,
                    coordinates: [{ lat: 36.7213, lng: -4.4214, timestamp: Date.now() }]
                };
                window.malagaBikeRouteTracking.trackedPoints = [
                    { lat: 36.7213, lng: -4.4214, timestamp: Date.now() }
                ];
                window.stopRouteTracking();
            });

            const savedRoutes = window.getSavedRoutes();
            expect(savedRoutes.length).toBeLessThanOrEqual(50);
        });
    });

    describe('Route Replay', () => {
        test('replayRoute returns false if route not found', () => {
            const result = window.replayRoute('nonexistent-id');
            expect(result).toBe(false);
        });

        test('replayRoute returns false if route has no coordinates', () => {
            const route = {
                id: '123',
                name: 'Empty Route',
                coordinates: []
            };
            localStorage.setItem('malaga_bike_routes', JSON.stringify([route]));

            const result = window.replayRoute('123');
            expect(result).toBe(false);
        });

        test('replayRoute initializes replay state', () => {
            const route = {
                id: '123',
                name: 'Test Route',
                coordinates: [
                    { lat: 36.7213, lng: -4.4214, timestamp: Date.now() },
                    { lat: 36.7223, lng: -4.4224, timestamp: Date.now() + 1000 }
                ],
                distance: 1000,
                duration: 60000
            };
            localStorage.setItem('malaga_bike_routes', JSON.stringify([route]));

            // Mock map
            window.malagaBikeMap = {
                getLayer: jest.fn().mockReturnValue(null),
                getSource: jest.fn().mockReturnValue(null),
                addSource: jest.fn(),
                addLayer: jest.fn(),
                fitBounds: jest.fn()
            };

            const result = window.replayRoute('123');
            expect(result).toBe(true);

            const replay = window.malagaBikeRouteReplay;
            expect(replay.isReplaying).toBe(true);
            expect(replay.currentRoute).toEqual(route);
            expect(replay.currentPointIndex).toBe(0);
        });

        test('stopRouteReplay clears replay interval and marker', () => {
            window.malagaBikeRouteReplay.isReplaying = true;
            window.malagaBikeRouteReplay.replayInterval = 12345;
            window.malagaBikeRouteReplay.replayMarker = {
                remove: jest.fn()
            };

            // Mock map
            window.malagaBikeMap = {
                getLayer: jest.fn().mockReturnValue(true),
                removeLayer: jest.fn(),
                getSource: jest.fn().mockReturnValue(true),
                removeSource: jest.fn()
            };

            window.stopRouteReplay();

            expect(window.malagaBikeRouteReplay.isReplaying).toBe(false);
            expect(window.malagaBikeRouteReplay.replayMarker).toBeNull();
        });
    });

    describe('Edge Cases', () => {
        test('handles empty route history gracefully', () => {
            const routes = window.getSavedRoutes();
            expect(routes).toEqual([]);
        });

        test('handles missing geolocation API', () => {
            delete global.navigator.geolocation;

            const eventListener = jest.fn();
            window.addEventListener('trackingError', eventListener);

            window.startRouteTracking();

            expect(eventListener).toHaveBeenCalled();

            // Restore geolocation
            global.navigator.geolocation = mockGeolocation;
        });

        test('deleteRoute handles non-existent route ID', () => {
            const mockRoutes = [
                { id: '1', name: 'Route 1' }
            ];
            localStorage.setItem('malaga_bike_routes', JSON.stringify(mockRoutes));

            const success = window.deleteRoute('999');
            expect(success).toBe(true);

            const routes = window.getSavedRoutes();
            expect(routes).toHaveLength(1);
        });

        test('formatDistance handles zero distance', () => {
            expect(window.formatDistance(0)).toBe('0 m');
        });

        test('formatDuration handles zero duration', () => {
            expect(window.formatDuration(0)).toBe('0s');
        });

        test('formatSpeed handles zero speed', () => {
            expect(window.formatSpeed(0)).toBe('0.0 km/h');
        });

        test('formatDistance handles negative values', () => {
            // Should still work mathematically
            const result = window.formatDistance(-100);
            expect(result).toBe('-100 m');
        });
    });

    describe('Export/Import Routes', () => {
        let mockAlert;
        let mockCreateElement;
        let mockClick;
        let mockCreateObjectURL;
        let mockRevokeObjectURL;

        beforeEach(() => {
            // Mock alert
            mockAlert = jest.fn();
            global.alert = mockAlert;

            // Mock document.createElement for download link
            mockClick = jest.fn();
            const mockLink = {
                href: '',
                download: '',
                click: mockClick
            };
            mockCreateElement = jest.fn(() => mockLink);
            document.createElement = mockCreateElement;
            document.body.appendChild = jest.fn();
            document.body.removeChild = jest.fn();

            // Mock URL.createObjectURL and revokeObjectURL
            mockCreateObjectURL = jest.fn(() => 'blob:mock-url');
            mockRevokeObjectURL = jest.fn();
            global.URL.createObjectURL = mockCreateObjectURL;
            global.URL.revokeObjectURL = mockRevokeObjectURL;
        });

        describe('exportRoutes', () => {
            test('exports routes as GeoJSON FeatureCollection', () => {
                const mockRoutes = [
                    {
                        id: '123',
                        name: 'Test Route 1',
                        startTime: 1234567890000,
                        endTime: 1234567950000,
                        coordinates: [
                            { lng: -4.4214, lat: 36.7213 },
                            { lng: -4.4224, lat: 36.7223 }
                        ],
                        distance: 1000,
                        duration: 60000,
                        averageSpeed: 16.67,
                        pointCount: 2
                    }
                ];
                localStorage.setItem('malaga_bike_routes', JSON.stringify(mockRoutes));

                window.exportRoutes();

                // Check that Blob was created with correct data
                expect(mockCreateObjectURL).toHaveBeenCalledWith(expect.any(Blob));
                expect(mockCreateElement).toHaveBeenCalledWith('a');
                expect(mockClick).toHaveBeenCalled();
                expect(mockRevokeObjectURL).toHaveBeenCalledWith('blob:mock-url');
                expect(mockAlert).toHaveBeenCalledWith('Successfully exported 1 route(s)');
            });

            test('shows alert when no routes to export', () => {
                localStorage.clear();

                window.exportRoutes();

                expect(mockAlert).toHaveBeenCalledWith('No routes to export');
                expect(mockCreateObjectURL).not.toHaveBeenCalled();
            });

            test('exports multiple routes correctly', () => {
                const mockRoutes = [
                    {
                        id: '1',
                        name: 'Route 1',
                        coordinates: [{ lng: -4.4214, lat: 36.7213 }],
                        distance: 1000,
                        duration: 60000,
                        averageSpeed: 16.67,
                        pointCount: 1
                    },
                    {
                        id: '2',
                        name: 'Route 2',
                        coordinates: [{ lng: -4.4224, lat: 36.7223 }],
                        distance: 2000,
                        duration: 120000,
                        averageSpeed: 16.67,
                        pointCount: 1
                    }
                ];
                localStorage.setItem('malaga_bike_routes', JSON.stringify(mockRoutes));

                window.exportRoutes();

                expect(mockAlert).toHaveBeenCalledWith('Successfully exported 2 route(s)');
            });

            test('handles export errors gracefully', () => {
                localStorage.setItem('malaga_bike_routes', JSON.stringify([{
                    id: '1',
                    name: 'Test',
                    coordinates: [{ lng: -4.4214, lat: 36.7213 }]
                }]));

                // Force an error
                mockCreateObjectURL.mockImplementation(() => {
                    throw new Error('Export failed');
                });

                window.exportRoutes();

                expect(mockAlert).toHaveBeenCalledWith('Error exporting routes: Export failed');
            });
        });

        describe('importRoutes', () => {
            let mockFileInput;
            let mockFileReader;
            let fileReaderOnLoad;

            beforeEach(() => {
                // Mock file input
                mockFileInput = {
                    type: '',
                    accept: '',
                    style: { display: '' },
                    onchange: null,
                    click: jest.fn()
                };

                mockCreateElement.mockReturnValue(mockFileInput);

                // Mock FileReader
                mockFileReader = {
                    onload: null,
                    onerror: null,
                    readAsText: jest.fn(function() {
                        // Simulate async file reading
                        setTimeout(() => {
                            if (this.onload) {
                                this.onload({ target: { result: this._mockResult } });
                            }
                        }, 0);
                    }),
                    _mockResult: null
                };

                global.FileReader = jest.fn(() => mockFileReader);

                // Mock populateRouteHistory
                window.populateRouteHistory = jest.fn();
            });

            test('creates file input with correct attributes', () => {
                window.importRoutes();

                expect(mockFileInput.type).toBe('file');
                expect(mockFileInput.accept).toBe('.json,.geojson');
                expect(mockFileInput.style.display).toBe('none');
                expect(mockFileInput.click).toHaveBeenCalled();
            });

            test('imports valid GeoJSON FeatureCollection', (done) => {
                const geojson = {
                    type: 'FeatureCollection',
                    features: [
                        {
                            type: 'Feature',
                            properties: {
                                id: 'imported_1',
                                name: 'Imported Route',
                                distance: 1500,
                                duration: 90000,
                                averageSpeed: 16.67,
                                pointCount: 3
                            },
                            geometry: {
                                type: 'LineString',
                                coordinates: [
                                    [-4.4214, 36.7213],
                                    [-4.4224, 36.7223],
                                    [-4.4234, 36.7233]
                                ]
                            }
                        }
                    ]
                };

                window.importRoutes();

                // Simulate file selection
                mockFileInput.onchange({ target: { files: [new Blob()] } });

                // Set the mock result
                mockFileReader._mockResult = JSON.stringify(geojson);

                setTimeout(() => {
                    const savedRoutes = window.getSavedRoutes();
                    expect(savedRoutes).toHaveLength(1);
                    expect(savedRoutes[0].id).toBe('imported_1');
                    expect(savedRoutes[0].name).toBe('Imported Route');
                    expect(savedRoutes[0].distance).toBe(1500);
                    expect(savedRoutes[0].coordinates).toHaveLength(3);
                    expect(mockAlert).toHaveBeenCalledWith('Successfully imported 1 route(s)');
                    done();
                }, 50);
            });

            test('rejects invalid GeoJSON structure', (done) => {
                const invalidGeojson = {
                    type: 'InvalidType',
                    features: []
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(invalidGeojson);

                setTimeout(() => {
                    expect(mockAlert).toHaveBeenCalledWith(
                        expect.stringContaining('File must contain a GeoJSON FeatureCollection')
                    );
                    done();
                }, 50);
            });

            test('rejects GeoJSON without features array', (done) => {
                const invalidGeojson = {
                    type: 'FeatureCollection'
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(invalidGeojson);

                setTimeout(() => {
                    expect(mockAlert).toHaveBeenCalledWith(
                        expect.stringContaining('FeatureCollection must have features array')
                    );
                    done();
                }, 50);
            });

            test('rejects features with invalid geometry', (done) => {
                const geojson = {
                    type: 'FeatureCollection',
                    features: [
                        {
                            type: 'Feature',
                            properties: {},
                            geometry: {
                                type: 'Point',
                                coordinates: [-4.4214, 36.7213]
                            }
                        }
                    ]
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(geojson);

                setTimeout(() => {
                    expect(mockAlert).toHaveBeenCalledWith(
                        expect.stringContaining('Feature must have LineString geometry')
                    );
                    done();
                }, 50);
            });

            test('skips duplicate routes when importing', (done) => {
                // Set up existing route
                const existingRoute = {
                    id: 'existing_1',
                    name: 'Existing Route',
                    coordinates: [{ lng: -4.4214, lat: 36.7213 }],
                    distance: 1000
                };
                localStorage.setItem('malaga_bike_routes', JSON.stringify([existingRoute]));

                const geojson = {
                    type: 'FeatureCollection',
                    features: [
                        {
                            type: 'Feature',
                            properties: { id: 'existing_1', name: 'Duplicate' },
                            geometry: {
                                type: 'LineString',
                                coordinates: [[-4.4214, 36.7213]]
                            }
                        },
                        {
                            type: 'Feature',
                            properties: { id: 'new_1', name: 'New Route' },
                            geometry: {
                                type: 'LineString',
                                coordinates: [[-4.4224, 36.7223]]
                            }
                        }
                    ]
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(geojson);

                setTimeout(() => {
                    const savedRoutes = window.getSavedRoutes();
                    expect(savedRoutes).toHaveLength(2);
                    expect(mockAlert).toHaveBeenCalledWith(
                        expect.stringContaining('Successfully imported 1 route(s)\n1 duplicate(s) skipped')
                    );
                    done();
                }, 50);
            });

            test('shows message when all routes are duplicates', (done) => {
                const existingRoute = {
                    id: 'existing_1',
                    name: 'Existing',
                    coordinates: [{ lng: -4.4214, lat: 36.7213 }]
                };
                localStorage.setItem('malaga_bike_routes', JSON.stringify([existingRoute]));

                const geojson = {
                    type: 'FeatureCollection',
                    features: [
                        {
                            type: 'Feature',
                            properties: { id: 'existing_1' },
                            geometry: {
                                type: 'LineString',
                                coordinates: [[-4.4214, 36.7213]]
                            }
                        }
                    ]
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(geojson);

                setTimeout(() => {
                    expect(mockAlert).toHaveBeenCalledWith(
                        'All routes in the file already exist. No new routes imported.'
                    );
                    done();
                }, 50);
            });

            test('respects MAX_STORED_ROUTES limit', (done) => {
                // Fill storage with 49 routes
                const existingRoutes = Array.from({ length: 49 }, (_, i) => ({
                    id: `route_${i}`,
                    name: `Route ${i}`,
                    coordinates: [{ lng: -4.4214, lat: 36.7213 }]
                }));
                localStorage.setItem('malaga_bike_routes', JSON.stringify(existingRoutes));

                // Try to import 2 more routes (total would be 51)
                const geojson = {
                    type: 'FeatureCollection',
                    features: [
                        {
                            type: 'Feature',
                            properties: { id: 'new_1' },
                            geometry: {
                                type: 'LineString',
                                coordinates: [[-4.4224, 36.7223]]
                            }
                        },
                        {
                            type: 'Feature',
                            properties: { id: 'new_2' },
                            geometry: {
                                type: 'LineString',
                                coordinates: [[-4.4234, 36.7233]]
                            }
                        }
                    ]
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(geojson);

                setTimeout(() => {
                    const savedRoutes = window.getSavedRoutes();
                    expect(savedRoutes.length).toBeLessThanOrEqual(50);
                    expect(mockAlert).toHaveBeenCalledWith(
                        expect.stringContaining('Reached maximum of 50 routes')
                    );
                    done();
                }, 50);
            });

            test('handles missing properties gracefully', (done) => {
                const geojson = {
                    type: 'FeatureCollection',
                    features: [
                        {
                            type: 'Feature',
                            geometry: {
                                type: 'LineString',
                                coordinates: [[-4.4214, 36.7213]]
                            }
                        }
                    ]
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(geojson);

                setTimeout(() => {
                    const savedRoutes = window.getSavedRoutes();
                    expect(savedRoutes).toHaveLength(1);
                    expect(savedRoutes[0].id).toMatch(/^imported_/);
                    expect(savedRoutes[0].name).toBe('Imported Route');
                    done();
                }, 50);
            });

            test('handles invalid JSON in file', (done) => {
                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = 'invalid json{';

                setTimeout(() => {
                    expect(mockAlert).toHaveBeenCalledWith(
                        expect.stringContaining('Error importing routes')
                    );
                    done();
                }, 50);
            });

            test('handles file read error', () => {
                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });

                // Trigger error callback
                if (mockFileReader.onerror) {
                    mockFileReader.onerror();
                }

                expect(mockAlert).toHaveBeenCalledWith('Error reading file');
            });

            test('does nothing when no file selected', () => {
                window.importRoutes();
                mockFileInput.onchange({ target: { files: [] } });

                expect(mockFileReader.readAsText).not.toHaveBeenCalled();
            });

            test('refreshes UI after successful import', (done) => {
                const geojson = {
                    type: 'FeatureCollection',
                    features: [
                        {
                            type: 'Feature',
                            properties: { id: 'test_1' },
                            geometry: {
                                type: 'LineString',
                                coordinates: [[-4.4214, 36.7213]]
                            }
                        }
                    ]
                };

                window.importRoutes();
                mockFileInput.onchange({ target: { files: [new Blob()] } });
                mockFileReader._mockResult = JSON.stringify(geojson);

                setTimeout(() => {
                    expect(window.populateRouteHistory).toHaveBeenCalled();
                    done();
                }, 50);
            });
        });
    });
});
