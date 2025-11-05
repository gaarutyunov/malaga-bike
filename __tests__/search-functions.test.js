/**
 * @jest-environment jsdom
 */

const { describe, test, expect, beforeEach } = require('@jest/globals');
// Note: jest is available as a global in the test environment

// Mock proj4 for coordinate conversion testing
const mockProj4Fn = function(source, target, coords) {
    // Simple mock: just return the coords as-is for testing
    // Real tests would need proper projection
    if (coords[0] > 1000) {
        // UTM to WGS84 conversion simulation
        // Real UTM coordinates for Málaga area: ~370000, ~4070000
        return [coords[0] / 100000 - 4, coords[1] / 110000 - 1];
    }
    return coords;
};

mockProj4Fn.defs = function() {};

global.proj4 = mockProj4Fn;

describe('Search Functions', () => {
    beforeEach(() => {
        // Reset DOM
        document.body.innerHTML = '';
    });

    describe('displayMalagaResults', () => {
        /**
         * Display Málaga API results
         * @param {Array} features - GeoJSON features from API
         */
        function displayMalagaResults(features) {
            const resultsContainer = document.getElementById('search-results');
            if (!resultsContainer) return;

            resultsContainer.innerHTML = '';

            features.forEach(function(feature) {
                const props = feature.properties;

                const resultItem = document.createElement('button');
                resultItem.className = 'search-result-item';

                const nameDiv = document.createElement('div');
                nameDiv.className = 'search-result-name';
                const addressParts = [];
                if (props.abrtipvial) addressParts.push(props.abrtipvial);
                if (props.nomvial) addressParts.push(props.nomvial);
                nameDiv.textContent = addressParts.join(' ') || 'Address';

                const addressDiv = document.createElement('div');
                addressDiv.className = 'search-result-address';
                addressDiv.textContent = props.numero ? 'Nº ' + props.numero : 'Málaga';

                resultItem.appendChild(nameDiv);
                resultItem.appendChild(addressDiv);

                resultsContainer.appendChild(resultItem);
            });
        }

        test('displays search results correctly', () => {
            document.body.innerHTML = '<div id="search-results"></div>';

            const features = [
                {
                    properties: {
                        abrtipvial: 'C/',
                        nomvial: 'Larios',
                        numero: '1'
                    },
                    geometry: { coordinates: [370000, 4070000] }
                }
            ];

            displayMalagaResults(features);

            const resultsContainer = document.getElementById('search-results');
            expect(resultsContainer.children.length).toBe(1);

            const resultItem = resultsContainer.children[0];
            expect(resultItem.className).toBe('search-result-item');
            expect(resultItem.querySelector('.search-result-name').textContent).toBe('C/ Larios');
            expect(resultItem.querySelector('.search-result-address').textContent).toBe('Nº 1');
        });

        test('handles multiple results', () => {
            document.body.innerHTML = '<div id="search-results"></div>';

            const features = [
                {
                    properties: {
                        abrtipvial: 'C/',
                        nomvial: 'Larios',
                        numero: '1'
                    },
                    geometry: { coordinates: [370000, 4070000] }
                },
                {
                    properties: {
                        abrtipvial: 'Av.',
                        nomvial: 'Andalucía',
                        numero: '10'
                    },
                    geometry: { coordinates: [370100, 4070100] }
                }
            ];

            displayMalagaResults(features);

            const resultsContainer = document.getElementById('search-results');
            expect(resultsContainer.children.length).toBe(2);
        });

        test('handles missing properties gracefully', () => {
            document.body.innerHTML = '<div id="search-results"></div>';

            const features = [
                {
                    properties: {},
                    geometry: { coordinates: [370000, 4070000] }
                }
            ];

            displayMalagaResults(features);

            const resultsContainer = document.getElementById('search-results');
            expect(resultsContainer.children.length).toBe(1);
            expect(resultsContainer.querySelector('.search-result-name').textContent).toBe('Address');
            expect(resultsContainer.querySelector('.search-result-address').textContent).toBe('Málaga');
        });

        test('handles missing numero property', () => {
            document.body.innerHTML = '<div id="search-results"></div>';

            const features = [
                {
                    properties: {
                        abrtipvial: 'C/',
                        nomvial: 'Larios'
                    },
                    geometry: { coordinates: [370000, 4070000] }
                }
            ];

            displayMalagaResults(features);

            const resultsContainer = document.getElementById('search-results');
            const addressDiv = resultsContainer.querySelector('.search-result-address');
            expect(addressDiv.textContent).toBe('Málaga');
        });

        test('clears previous results before displaying new ones', () => {
            document.body.innerHTML = '<div id="search-results"><div>Old result</div></div>';

            const features = [
                {
                    properties: {
                        abrtipvial: 'C/',
                        nomvial: 'Larios',
                        numero: '1'
                    },
                    geometry: { coordinates: [370000, 4070000] }
                }
            ];

            displayMalagaResults(features);

            const resultsContainer = document.getElementById('search-results');
            expect(resultsContainer.children.length).toBe(1);
            expect(resultsContainer.textContent).not.toContain('Old result');
        });

        test('does nothing when container does not exist', () => {
            // No container in DOM
            const features = [
                {
                    properties: {
                        abrtipvial: 'C/',
                        nomvial: 'Larios',
                        numero: '1'
                    },
                    geometry: { coordinates: [370000, 4070000] }
                }
            ];

            // Should not throw an error
            expect(() => displayMalagaResults(features)).not.toThrow();
        });
    });

    describe('displayNoResults', () => {
        /**
         * Display no results message
         */
        function displayNoResults() {
            const resultsContainer = document.getElementById('search-results');
            if (!resultsContainer) return;

            resultsContainer.innerHTML = '<div style="padding: 20px; text-align: center; color: rgba(0, 0, 0, 0.6);">No results found</div>';
        }

        test('displays no results message', () => {
            document.body.innerHTML = '<div id="search-results"></div>';

            displayNoResults();

            const resultsContainer = document.getElementById('search-results');
            expect(resultsContainer.textContent).toBe('No results found');
        });

        test('clears previous results', () => {
            document.body.innerHTML = '<div id="search-results"><button>Previous result</button></div>';

            displayNoResults();

            const resultsContainer = document.getElementById('search-results');
            expect(resultsContainer.querySelector('button')).toBeNull();
            expect(resultsContainer.textContent).toBe('No results found');
        });

        test('does nothing when container does not exist', () => {
            expect(() => displayNoResults()).not.toThrow();
        });
    });

    describe('Coordinate Validation', () => {
        /**
         * Validate coordinates
         * @param {number} lng - Longitude
         * @param {number} lat - Latitude
         * @returns {Object} Validation result
         */
        function validateCoordinates(lng, lat) {
            if (lng === null || lng === undefined || lat === null || lat === undefined || isNaN(lng) || isNaN(lat)) {
                return {
                    valid: false,
                    error: 'Invalid coordinates: values are NaN or undefined'
                };
            }
            if (lat < -90 || lat > 90 || lng < -180 || lng > 180) {
                return {
                    valid: false,
                    error: 'Coordinates out of range'
                };
            }
            return { valid: true };
        }

        test('validates correct coordinates', () => {
            const result = validateCoordinates(-4.4214, 36.7213);
            expect(result.valid).toBe(true);
        });

        test('rejects NaN coordinates', () => {
            const result1 = validateCoordinates(NaN, 36.7213);
            expect(result1.valid).toBe(false);
            expect(result1.error).toContain('NaN');

            const result2 = validateCoordinates(-4.4214, NaN);
            expect(result2.valid).toBe(false);
        });

        test('rejects undefined coordinates', () => {
            const result1 = validateCoordinates(undefined, 36.7213);
            expect(result1.valid).toBe(false);

            const result2 = validateCoordinates(-4.4214, undefined);
            expect(result2.valid).toBe(false);
        });

        test('rejects null coordinates', () => {
            const result1 = validateCoordinates(null, 36.7213);
            expect(result1.valid).toBe(false);

            const result2 = validateCoordinates(-4.4214, null);
            expect(result2.valid).toBe(false);
        });

        test('rejects latitude out of range', () => {
            const result1 = validateCoordinates(-4.4214, 91);
            expect(result1.valid).toBe(false);
            expect(result1.error).toContain('out of range');

            const result2 = validateCoordinates(-4.4214, -91);
            expect(result2.valid).toBe(false);
        });

        test('rejects longitude out of range', () => {
            const result1 = validateCoordinates(181, 36.7213);
            expect(result1.valid).toBe(false);
            expect(result1.error).toContain('out of range');

            const result2 = validateCoordinates(-181, 36.7213);
            expect(result2.valid).toBe(false);
        });

        test('accepts boundary values', () => {
            expect(validateCoordinates(-180, -90).valid).toBe(true);
            expect(validateCoordinates(180, 90).valid).toBe(true);
            expect(validateCoordinates(0, 0).valid).toBe(true);
        });

        test('rejects edge cases beyond boundaries', () => {
            expect(validateCoordinates(-180.1, 0).valid).toBe(false);
            expect(validateCoordinates(180.1, 0).valid).toBe(false);
            expect(validateCoordinates(0, -90.1).valid).toBe(false);
            expect(validateCoordinates(0, 90.1).valid).toBe(false);
        });
    });

    describe('Address Formatting', () => {
        /**
         * Format address from properties
         * @param {Object} properties - Feature properties
         * @returns {Object} Formatted address
         */
        function formatAddress(properties) {
            const nameParts = [];
            if (properties.abrtipvial) nameParts.push(properties.abrtipvial);
            if (properties.nomvial) nameParts.push(properties.nomvial);
            const name = nameParts.join(' ') || 'Location';
            const address = properties.numero ? 'Nº ' + properties.numero : 'Málaga';

            return { name, address };
        }

        test('formats complete address', () => {
            const props = {
                abrtipvial: 'C/',
                nomvial: 'Larios',
                numero: '1'
            };

            const formatted = formatAddress(props);
            expect(formatted.name).toBe('C/ Larios');
            expect(formatted.address).toBe('Nº 1');
        });

        test('handles missing abrtipvial', () => {
            const props = {
                nomvial: 'Larios',
                numero: '1'
            };

            const formatted = formatAddress(props);
            expect(formatted.name).toBe('Larios');
            expect(formatted.address).toBe('Nº 1');
        });

        test('handles missing nomvial', () => {
            const props = {
                abrtipvial: 'C/',
                numero: '1'
            };

            const formatted = formatAddress(props);
            expect(formatted.name).toBe('C/');
            expect(formatted.address).toBe('Nº 1');
        });

        test('handles missing numero', () => {
            const props = {
                abrtipvial: 'C/',
                nomvial: 'Larios'
            };

            const formatted = formatAddress(props);
            expect(formatted.name).toBe('C/ Larios');
            expect(formatted.address).toBe('Málaga');
        });

        test('handles empty properties', () => {
            const props = {};

            const formatted = formatAddress(props);
            expect(formatted.name).toBe('Location');
            expect(formatted.address).toBe('Málaga');
        });

        test('handles whitespace in properties', () => {
            const props = {
                abrtipvial: '  C/  ',
                nomvial: '  Larios  ',
                numero: '  1  '
            };

            const formatted = formatAddress(props);
            expect(formatted.name).toContain('C/');
            expect(formatted.name).toContain('Larios');
        });
    });

    describe('Debounce Functionality', () => {
        test('creates debounced search function', () => {
            jest.useFakeTimers();
            const mockSearch = jest.fn();
            const DEBOUNCE_DELAY = 300;

            function debouncedSearch(query) {
                let searchTimeout = null;

                return function(query) {
                    if (searchTimeout) {
                        clearTimeout(searchTimeout);
                    }

                    searchTimeout = setTimeout(() => {
                        mockSearch(query);
                    }, DEBOUNCE_DELAY);
                };
            }

            const search = debouncedSearch(mockSearch);

            // Call multiple times quickly
            search('a');
            search('ab');
            search('abc');

            // Function should not have been called yet
            expect(mockSearch).not.toHaveBeenCalled();

            // Fast-forward time
            jest.advanceTimersByTime(DEBOUNCE_DELAY);

            // Should have been called only once with the last value
            expect(mockSearch).toHaveBeenCalledTimes(1);

            jest.useRealTimers();
        });
    });
});
