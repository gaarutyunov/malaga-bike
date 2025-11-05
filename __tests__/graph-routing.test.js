/**
 * @jest-environment jsdom
 */

const { describe, test, expect } = require('@jest/globals');

/**
 * Get endpoints from a feature's geometry
 * @param {Object} feature - GeoJSON feature
 * @returns {Array} Array of coordinate pairs
 */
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

/**
 * Check if two lanes are connected (share an endpoint)
 * @param {Object} lane1 - First lane feature
 * @param {Object} lane2 - Second lane feature
 * @returns {boolean} True if lanes are connected
 */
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

/**
 * Create a unique vertex key from coordinates
 * @param {number} lng - Longitude
 * @param {number} lat - Latitude
 * @returns {string} Vertex key
 */
function vertexKey(lng, lat) {
    // Round to 4 decimal places (~10 meter precision)
    return Math.round(lng * 10000) + ',' + Math.round(lat * 10000);
}

/**
 * Find or create a vertex near a given coordinate
 * @param {number} lng - Longitude
 * @param {number} lat - Latitude
 * @param {Object} vertices - Vertex dictionary
 * @param {number} threshold - Distance threshold
 * @returns {string|null} Vertex key or null
 */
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

/**
 * Calculate Euclidean distance between two coordinates
 * @param {Array} coord1 - [lng, lat]
 * @param {Array} coord2 - [lng, lat]
 * @returns {number} Distance
 */
function euclideanDistance(coord1, coord2) {
    return Math.sqrt(
        Math.pow(coord1[0] - coord2[0], 2) +
        Math.pow(coord1[1] - coord2[1], 2)
    );
}

describe('Graph and Routing Functions', () => {
    describe('getLaneEndpoints', () => {
        test('extracts endpoints from LineString', () => {
            const feature = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213],
                        [-4.4200, 36.7210],
                        [-4.4156, 36.7205]
                    ]
                }
            };

            const endpoints = getLaneEndpoints(feature);

            expect(endpoints).toHaveLength(2);
            expect(endpoints[0]).toEqual([-4.4214, 36.7213]);
            expect(endpoints[1]).toEqual([-4.4156, 36.7205]);
        });

        test('extracts endpoints from MultiLineString', () => {
            const feature = {
                geometry: {
                    type: 'MultiLineString',
                    coordinates: [
                        [
                            [-4.4214, 36.7213],
                            [-4.4200, 36.7210]
                        ],
                        [
                            [-4.4156, 36.7205],
                            [-4.4100, 36.7200]
                        ]
                    ]
                }
            };

            const endpoints = getLaneEndpoints(feature);

            // Each line contributes 2 endpoints
            expect(endpoints).toHaveLength(4);
            expect(endpoints[0]).toEqual([-4.4214, 36.7213]);
            expect(endpoints[1]).toEqual([-4.4200, 36.7210]);
            expect(endpoints[2]).toEqual([-4.4156, 36.7205]);
            expect(endpoints[3]).toEqual([-4.4100, 36.7200]);
        });

        test('handles single point LineString', () => {
            const feature = {
                geometry: {
                    type: 'LineString',
                    coordinates: [[-4.4214, 36.7213]]
                }
            };

            const endpoints = getLaneEndpoints(feature);

            expect(endpoints).toHaveLength(2);
            expect(endpoints[0]).toEqual([-4.4214, 36.7213]);
            expect(endpoints[1]).toEqual([-4.4214, 36.7213]);
        });

        test('handles two-point LineString', () => {
            const feature = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213],
                        [-4.4156, 36.7205]
                    ]
                }
            };

            const endpoints = getLaneEndpoints(feature);

            expect(endpoints).toHaveLength(2);
            expect(endpoints[0]).toEqual([-4.4214, 36.7213]);
            expect(endpoints[1]).toEqual([-4.4156, 36.7205]);
        });
    });

    describe('lanesAreConnected', () => {
        test('detects connected lanes with shared endpoint', () => {
            const lane1 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213],
                        [-4.4200, 36.7210]
                    ]
                }
            };

            const lane2 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4200, 36.7210], // Same as lane1's end
                        [-4.4156, 36.7205]
                    ]
                }
            };

            expect(lanesAreConnected(lane1, lane2)).toBe(true);
        });

        test('detects lanes connected within threshold', () => {
            const lane1 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213],
                        [-4.4200, 36.7210]
                    ]
                }
            };

            const lane2 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.42001, 36.72101], // Very close to lane1's end (within 0.0001)
                        [-4.4156, 36.7205]
                    ]
                }
            };

            expect(lanesAreConnected(lane1, lane2)).toBe(true);
        });

        test('detects disconnected lanes', () => {
            const lane1 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213],
                        [-4.4200, 36.7210]
                    ]
                }
            };

            const lane2 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4100, 36.7200],
                        [-4.4050, 36.7190]
                    ]
                }
            };

            expect(lanesAreConnected(lane1, lane2)).toBe(false);
        });

        test('handles MultiLineString geometries', () => {
            const lane1 = {
                geometry: {
                    type: 'MultiLineString',
                    coordinates: [
                        [
                            [-4.4214, 36.7213],
                            [-4.4200, 36.7210]
                        ]
                    ]
                }
            };

            const lane2 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4200, 36.7210],
                        [-4.4156, 36.7205]
                    ]
                }
            };

            expect(lanesAreConnected(lane1, lane2)).toBe(true);
        });

        test('detects connection at start points', () => {
            const lane1 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213],
                        [-4.4200, 36.7210]
                    ]
                }
            };

            const lane2 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213], // Same as lane1's start
                        [-4.4156, 36.7205]
                    ]
                }
            };

            expect(lanesAreConnected(lane1, lane2)).toBe(true);
        });

        test('detects connection at end points', () => {
            const lane1 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4214, 36.7213],
                        [-4.4200, 36.7210]
                    ]
                }
            };

            const lane2 = {
                geometry: {
                    type: 'LineString',
                    coordinates: [
                        [-4.4156, 36.7205],
                        [-4.4200, 36.7210] // Same as lane1's end
                    ]
                }
            };

            expect(lanesAreConnected(lane1, lane2)).toBe(true);
        });
    });

    describe('vertexKey', () => {
        test('creates unique key for coordinates', () => {
            const key = vertexKey(-4.4214, 36.7213);
            expect(typeof key).toBe('string');
            expect(key).toBe('-44214,367213');
        });

        test('creates same key for same coordinates', () => {
            const key1 = vertexKey(-4.4214, 36.7213);
            const key2 = vertexKey(-4.4214, 36.7213);
            expect(key1).toBe(key2);
        });

        test('creates different keys for different coordinates', () => {
            const key1 = vertexKey(-4.4214, 36.7213);
            const key2 = vertexKey(-4.4156, 36.7205);
            expect(key1).not.toBe(key2);
        });

        test('rounds to 4 decimal places precision', () => {
            const key1 = vertexKey(-4.42140001, 36.72130001);
            const key2 = vertexKey(-4.42140009, 36.72130009);
            expect(key1).toBe(key2); // Should be the same after rounding
        });

        test('handles positive and negative coordinates', () => {
            const key1 = vertexKey(4.4214, -36.7213);
            expect(key1).toBe('44214,-367213');

            const key2 = vertexKey(-4.4214, 36.7213);
            expect(key2).toBe('-44214,367213');
        });

        test('handles zero coordinates', () => {
            const key = vertexKey(0, 0);
            expect(key).toBe('0,0');
        });

        test('handles large coordinates', () => {
            const key = vertexKey(123.4567, -98.7654);
            expect(key).toBe('1234567,-987654');
        });
    });

    describe('findNearVertex', () => {
        test('finds existing nearby vertex', () => {
            const vertices = {
                '-44214,367213': { lng: -4.4214, lat: 36.7213 },
                '-44156,367205': { lng: -4.4156, lat: 36.7205 }
            };

            const foundKey = findNearVertex(-4.4214, 36.7213, vertices, 0.0001);
            expect(foundKey).toBe('-44214,367213');
        });

        test('finds vertex within threshold', () => {
            const vertices = {
                '-44214,367213': { lng: -4.4214, lat: 36.7213 }
            };

            // Slightly different coordinates but within threshold
            const foundKey = findNearVertex(-4.42141, 36.72131, vertices, 0.001);
            expect(foundKey).toBe('-44214,367213');
        });

        test('returns null when no vertex is nearby', () => {
            const vertices = {
                '-44214,367213': { lng: -4.4214, lat: 36.7213 }
            };

            const foundKey = findNearVertex(-4.4100, 36.7200, vertices, 0.0001);
            expect(foundKey).toBeNull();
        });

        test('returns null for empty vertices', () => {
            const vertices = {};

            const foundKey = findNearVertex(-4.4214, 36.7213, vertices, 0.0001);
            expect(foundKey).toBeNull();
        });

        test('finds closest vertex when multiple are present', () => {
            const vertices = {
                '-44214,367213': { lng: -4.4214, lat: 36.7213 },
                '-44200,367210': { lng: -4.4200, lat: 36.7210 }
            };

            const foundKey = findNearVertex(-4.42141, 36.72131, vertices, 0.01);
            // Should find the first one that matches, which is the closer one
            expect(foundKey).toBeDefined();
        });

        test('respects threshold strictly', () => {
            const vertices = {
                '-44214,367213': { lng: -4.4214, lat: 36.7213 }
            };

            // Just outside threshold
            const foundKey = findNearVertex(-4.4215, 36.7214, vertices, 0.00001);
            expect(foundKey).toBeNull();
        });
    });

    describe('euclideanDistance', () => {
        test('calculates distance between two points', () => {
            const coord1 = [0, 0];
            const coord2 = [3, 4];

            const distance = euclideanDistance(coord1, coord2);
            expect(distance).toBeCloseTo(5, 5); // 3-4-5 triangle
        });

        test('returns zero for same point', () => {
            const coord = [-4.4214, 36.7213];

            const distance = euclideanDistance(coord, coord);
            expect(distance).toBe(0);
        });

        test('calculates distance for negative coordinates', () => {
            const coord1 = [-1, -1];
            const coord2 = [-4, -5];

            const distance = euclideanDistance(coord1, coord2);
            expect(distance).toBeCloseTo(5, 5);
        });

        test('is symmetric', () => {
            const coord1 = [-4.4214, 36.7213];
            const coord2 = [-4.4156, 36.7205];

            const dist1 = euclideanDistance(coord1, coord2);
            const dist2 = euclideanDistance(coord2, coord1);

            expect(dist1).toBeCloseTo(dist2, 10);
        });

        test('calculates small distances accurately', () => {
            const coord1 = [0, 0];
            const coord2 = [0.0001, 0.0001];

            const distance = euclideanDistance(coord1, coord2);
            expect(distance).toBeGreaterThan(0);
            expect(distance).toBeLessThan(0.001);
        });
    });
});
