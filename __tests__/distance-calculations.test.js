/**
 * @jest-environment jsdom
 */

const { describe, test, expect, beforeEach } = require('@jest/globals');

// Extract utility functions from draw-bike-lanes.js for testing
// These are pure functions that can be tested in isolation

/**
 * Calculate distance between two coordinates using Haversine formula
 * @param {Array<number>} coord1 - [longitude, latitude]
 * @param {Array<number>} coord2 - [longitude, latitude]
 * @returns {number} Distance in meters
 */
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

/**
 * Calculate total length from geometry coordinates
 * @param {Object} geometry - GeoJSON geometry object
 * @returns {number} Total length in meters
 */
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

/**
 * Format length for display
 * @param {number} meters - Length in meters
 * @returns {string} Formatted length string
 */
function formatLength(meters) {
    if (meters >= 1000) {
        return (meters / 1000).toFixed(2) + ' km';
    } else {
        return Math.round(meters) + ' m';
    }
}

describe('Distance Calculations', () => {
    describe('calculateDistance', () => {
        test('calculates distance between two points correctly', () => {
            // Málaga Cathedral to Alcazaba (approximately 700m)
            const cathedralCoord = [-4.4214, 36.7213];
            const alcazabaCoord = [-4.4156, 36.7205];

            const distance = calculateDistance(cathedralCoord, alcazabaCoord);

            // Should be approximately 500-600 meters
            expect(distance).toBeGreaterThan(400);
            expect(distance).toBeLessThan(700);
        });

        test('returns zero for identical coordinates', () => {
            const coord = [-4.4214, 36.7213];
            const distance = calculateDistance(coord, coord);

            expect(distance).toBe(0);
        });

        test('calculates distance for coordinates far apart', () => {
            // Málaga to Madrid (approximately 420 km)
            const malagaCoord = [-4.4214, 36.7213];
            const madridCoord = [-3.7038, 40.4168];

            const distance = calculateDistance(malagaCoord, madridCoord);

            // Should be approximately 420,000 meters
            expect(distance).toBeGreaterThan(400000);
            expect(distance).toBeLessThan(450000);
        });

        test('handles negative and positive coordinates', () => {
            const coord1 = [-4.4214, 36.7213];
            const coord2 = [4.4214, -36.7213];

            const distance = calculateDistance(coord1, coord2);

            // Should return a positive distance
            expect(distance).toBeGreaterThan(0);
        });

        test('is symmetric (distance A->B equals B->A)', () => {
            const coord1 = [-4.4214, 36.7213];
            const coord2 = [-4.4156, 36.7205];

            const distanceAB = calculateDistance(coord1, coord2);
            const distanceBA = calculateDistance(coord2, coord1);

            expect(distanceAB).toBeCloseTo(distanceBA, 5);
        });

        test('handles equator crossing', () => {
            const coord1 = [0, -1];
            const coord2 = [0, 1];

            const distance = calculateDistance(coord1, coord2);

            // Should be approximately 222 km
            expect(distance).toBeGreaterThan(220000);
            expect(distance).toBeLessThan(225000);
        });

        test('handles prime meridian crossing', () => {
            const coord1 = [-1, 0];
            const coord2 = [1, 0];

            const distance = calculateDistance(coord1, coord2);

            // Should be approximately 222 km
            expect(distance).toBeGreaterThan(220000);
            expect(distance).toBeLessThan(225000);
        });
    });

    describe('calculateGeometryLength', () => {
        test('calculates length of LineString geometry', () => {
            const geometry = {
                type: 'LineString',
                coordinates: [
                    [-4.4214, 36.7213],
                    [-4.4156, 36.7205],
                    [-4.4100, 36.7200]
                ]
            };

            const length = calculateGeometryLength(geometry);

            // Should be sum of distances between consecutive points
            expect(length).toBeGreaterThan(0);
            expect(length).toBeLessThan(2000); // Less than 2km
        });

        test('calculates length of MultiLineString geometry', () => {
            const geometry = {
                type: 'MultiLineString',
                coordinates: [
                    [
                        [-4.4214, 36.7213],
                        [-4.4156, 36.7205]
                    ],
                    [
                        [-4.4100, 36.7200],
                        [-4.4050, 36.7195]
                    ]
                ]
            };

            const length = calculateGeometryLength(geometry);

            // Should be sum of all line segments
            expect(length).toBeGreaterThan(0);
            expect(length).toBeLessThan(2000);
        });

        test('returns zero for empty LineString', () => {
            const geometry = {
                type: 'LineString',
                coordinates: []
            };

            const length = calculateGeometryLength(geometry);

            expect(length).toBe(0);
        });

        test('returns zero for single point LineString', () => {
            const geometry = {
                type: 'LineString',
                coordinates: [[-4.4214, 36.7213]]
            };

            const length = calculateGeometryLength(geometry);

            expect(length).toBe(0);
        });

        test('handles MultiLineString with empty lines', () => {
            const geometry = {
                type: 'MultiLineString',
                coordinates: [
                    [],
                    [[-4.4214, 36.7213], [-4.4156, 36.7205]]
                ]
            };

            const length = calculateGeometryLength(geometry);

            expect(length).toBeGreaterThan(0);
        });

        test('calculates correct length for straight line at equator', () => {
            // 1 degree of longitude at equator ≈ 111 km
            const geometry = {
                type: 'LineString',
                coordinates: [
                    [0, 0],
                    [1, 0]
                ]
            };

            const length = calculateGeometryLength(geometry);

            expect(length).toBeGreaterThan(110000);
            expect(length).toBeLessThan(112000);
        });
    });

    describe('formatLength', () => {
        test('formats meters correctly for values less than 1000', () => {
            expect(formatLength(0)).toBe('0 m');
            expect(formatLength(100)).toBe('100 m');
            expect(formatLength(500)).toBe('500 m');
            expect(formatLength(999)).toBe('999 m');
        });

        test('formats kilometers correctly for values >= 1000', () => {
            expect(formatLength(1000)).toBe('1.00 km');
            expect(formatLength(1500)).toBe('1.50 km');
            expect(formatLength(2345)).toBe('2.35 km');
            expect(formatLength(10000)).toBe('10.00 km');
        });

        test('rounds meters to nearest integer', () => {
            expect(formatLength(100.4)).toBe('100 m');
            expect(formatLength(100.5)).toBe('101 m');
            expect(formatLength(100.9)).toBe('101 m');
        });

        test('formats kilometers to 2 decimal places', () => {
            expect(formatLength(1234)).toBe('1.23 km');
            expect(formatLength(1235)).toBe('1.24 km');
            expect(formatLength(1999)).toBe('2.00 km');
        });

        test('handles very large distances', () => {
            expect(formatLength(1000000)).toBe('1000.00 km');
            expect(formatLength(123456789)).toBe('123456.79 km');
        });

        test('handles decimal input values', () => {
            expect(formatLength(999.9)).toBe('1000 m');
            expect(formatLength(1000.1)).toBe('1.00 km');
        });

        test('handles negative values (edge case)', () => {
            // While negative distances shouldn't occur, test behavior
            // Note: formatLength checks (meters >= 1000), so negative values use meter format
            expect(formatLength(-100)).toBe('-100 m');
            expect(formatLength(-1000)).toBe('-1000 m'); // Negative doesn't trigger km format
        });
    });
});
