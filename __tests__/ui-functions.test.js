/**
 * @jest-environment jsdom
 */

const { describe, test, expect, beforeEach } = require('@jest/globals');

describe('UI Functions', () => {
    beforeEach(() => {
        // Reset DOM before each test
        document.body.innerHTML = '';

        // Reset global state
        global.window.malagaBikeZoomInButton = null;
        global.window.malagaBikeZoomOutButton = null;
        global.window.malagaBikeLocationButton = null;
        global.window.malagaBikeResetButton = null;
    });

    describe('setActiveControlButton', () => {
        /**
         * Set active control button
         * @param {HTMLElement} button - Button to activate
         */
        function setActiveControlButton(button) {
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

            if (button) {
                button.setAttribute('data-active', 'true');
            }
        }

        test('activates clicked button', () => {
            const button = document.createElement('button');
            document.body.appendChild(button);

            setActiveControlButton(button);

            expect(button.getAttribute('data-active')).toBe('true');
        });

        test('deactivates all other buttons', () => {
            const button1 = document.createElement('button');
            const button2 = document.createElement('button');
            const button3 = document.createElement('button');

            button1.setAttribute('data-active', 'true');
            button2.setAttribute('data-active', 'true');

            window.malagaBikeZoomInButton = button1;
            window.malagaBikeZoomOutButton = button2;
            window.malagaBikeLocationButton = button3;

            setActiveControlButton(button3);

            expect(button1.hasAttribute('data-active')).toBe(false);
            expect(button2.hasAttribute('data-active')).toBe(false);
            expect(button3.getAttribute('data-active')).toBe('true');
        });

        test('handles null button gracefully', () => {
            const button1 = document.createElement('button');
            button1.setAttribute('data-active', 'true');
            window.malagaBikeZoomInButton = button1;

            setActiveControlButton(null);

            expect(button1.hasAttribute('data-active')).toBe(false);
        });

        test('handles undefined buttons in global state', () => {
            const button = document.createElement('button');

            // This should not throw even though global buttons are undefined
            expect(() => setActiveControlButton(button)).not.toThrow();
            expect(button.getAttribute('data-active')).toBe('true');
        });

        test('deactivates previously active button', () => {
            const button1 = document.createElement('button');
            const button2 = document.createElement('button');
            window.malagaBikeZoomInButton = button1;
            window.malagaBikeZoomOutButton = button2;

            setActiveControlButton(button1);
            expect(button1.getAttribute('data-active')).toBe('true');

            setActiveControlButton(button2);
            expect(button1.hasAttribute('data-active')).toBe(false);
            expect(button2.getAttribute('data-active')).toBe('true');
        });
    });

    describe('Search Input Handling', () => {
        /**
         * Clear search results
         */
        function clearSearchResults() {
            const resultsContainer = document.getElementById('search-results');
            if (resultsContainer) {
                resultsContainer.innerHTML = '';
            }
        }

        test('clears search results container', () => {
            document.body.innerHTML = '<div id="search-results"><div>Result 1</div><div>Result 2</div></div>';

            clearSearchResults();

            const container = document.getElementById('search-results');
            expect(container.innerHTML).toBe('');
        });

        test('handles missing container gracefully', () => {
            expect(() => clearSearchResults()).not.toThrow();
        });

        test('removes all child elements', () => {
            document.body.innerHTML = `
                <div id="search-results">
                    <button>Result 1</button>
                    <button>Result 2</button>
                    <div><span>Nested</span></div>
                </div>
            `;

            clearSearchResults();

            const container = document.getElementById('search-results');
            expect(container.children.length).toBe(0);
        });
    });

    describe('CustomZoomControl Class', () => {
        class CustomZoomControl {
            onAdd(map) {
                this._map = map;
                this._container = document.createElement('div');
                this._container.className = 'maplibregl-ctrl glass-controls-dock';
                return this._container;
            }

            onRemove() {
                this._container.parentNode.removeChild(this._container);
                this._map = undefined;
            }

            getDefaultPosition() {
                return 'top-right';
            }
        }

        test('creates control container on add', () => {
            const control = new CustomZoomControl();
            const mockMap = {};

            const container = control.onAdd(mockMap);

            expect(container).toBeDefined();
            expect(container.className).toContain('maplibregl-ctrl');
            expect(container.className).toContain('glass-controls-dock');
        });

        test('stores map reference', () => {
            const control = new CustomZoomControl();
            const mockMap = { id: 'test-map' };

            control.onAdd(mockMap);

            expect(control._map).toBe(mockMap);
        });

        test('returns default position', () => {
            const control = new CustomZoomControl();

            expect(control.getDefaultPosition()).toBe('top-right');
        });

        test('removes control from DOM on remove', () => {
            const control = new CustomZoomControl();
            const mockMap = {};
            const parent = document.createElement('div');
            document.body.appendChild(parent);

            const container = control.onAdd(mockMap);
            parent.appendChild(container);

            expect(parent.contains(container)).toBe(true);

            control.onRemove();

            expect(parent.contains(container)).toBe(false);
        });

        test('clears map reference on remove', () => {
            const control = new CustomZoomControl();
            const mockMap = {};
            const parent = document.createElement('div');
            document.body.appendChild(parent);

            const container = control.onAdd(mockMap);
            parent.appendChild(container);

            control.onRemove();

            expect(control._map).toBeUndefined();
        });
    });

    describe('Button Creation Utilities', () => {
        /**
         * Create a control button element
         * @param {string} ariaLabel - Accessibility label
         * @param {string} iconSrc - Icon source path
         * @returns {HTMLElement} Button element
         */
        function createControlButton(ariaLabel, iconSrc) {
            const button = document.createElement('button');
            button.className = 'glass-control-button';
            button.type = 'button';
            button.setAttribute('aria-label', ariaLabel);

            const icon = document.createElement('img');
            icon.src = iconSrc;
            icon.alt = ariaLabel;
            icon.style.width = '18px';
            icon.style.height = '18px';
            icon.style.pointerEvents = 'none';
            button.appendChild(icon);

            return button;
        }

        test('creates button with correct properties', () => {
            const button = createControlButton('Zoom in', '/assets/plus.svg');

            expect(button.tagName).toBe('BUTTON');
            expect(button.className).toBe('glass-control-button');
            expect(button.type).toBe('button');
            expect(button.getAttribute('aria-label')).toBe('Zoom in');
        });

        test('adds icon to button', () => {
            const button = createControlButton('Zoom in', '/assets/plus.svg');
            const icon = button.querySelector('img');

            expect(icon).not.toBeNull();
            expect(icon.src).toContain('plus.svg');
            expect(icon.alt).toBe('Zoom in');
        });

        test('sets icon dimensions', () => {
            const button = createControlButton('Zoom in', '/assets/plus.svg');
            const icon = button.querySelector('img');

            expect(icon.style.width).toBe('18px');
            expect(icon.style.height).toBe('18px');
        });

        test('disables icon pointer events', () => {
            const button = createControlButton('Zoom in', '/assets/plus.svg');
            const icon = button.querySelector('img');

            expect(icon.style.pointerEvents).toBe('none');
        });
    });

    describe('Modal Interactions', () => {
        /**
         * Close modal by triggering overlay click
         */
        function closeModal() {
            const modalOverlay = document.getElementById('modal-overlay');
            if (modalOverlay) {
                modalOverlay.click();
            }
        }

        test('closes modal when overlay exists', () => {
            const overlay = document.createElement('div');
            overlay.id = 'modal-overlay';

            let clicked = false;
            overlay.addEventListener('click', () => {
                clicked = true;
            });

            document.body.appendChild(overlay);

            closeModal();

            expect(clicked).toBe(true);
        });

        test('handles missing overlay gracefully', () => {
            expect(() => closeModal()).not.toThrow();
        });
    });

    describe('DOM Element Creation', () => {
        /**
         * Create a result item element
         * @param {string} name - Place name
         * @param {string} address - Place address
         * @returns {HTMLElement} Result item
         */
        function createResultItem(name, address) {
            const resultItem = document.createElement('button');
            resultItem.className = 'search-result-item';

            const nameDiv = document.createElement('div');
            nameDiv.className = 'search-result-name';
            nameDiv.textContent = name;

            const addressDiv = document.createElement('div');
            addressDiv.className = 'search-result-address';
            addressDiv.textContent = address;

            resultItem.appendChild(nameDiv);
            resultItem.appendChild(addressDiv);

            return resultItem;
        }

        test('creates result item with correct structure', () => {
            const item = createResultItem('C/ Larios', 'Málaga');

            expect(item.tagName).toBe('BUTTON');
            expect(item.className).toBe('search-result-item');
            expect(item.children.length).toBe(2);
        });

        test('sets name and address correctly', () => {
            const item = createResultItem('C/ Larios', 'Nº 1');

            const nameDiv = item.querySelector('.search-result-name');
            const addressDiv = item.querySelector('.search-result-address');

            expect(nameDiv.textContent).toBe('C/ Larios');
            expect(addressDiv.textContent).toBe('Nº 1');
        });

        test('handles empty strings', () => {
            const item = createResultItem('', '');

            const nameDiv = item.querySelector('.search-result-name');
            const addressDiv = item.querySelector('.search-result-address');

            expect(nameDiv.textContent).toBe('');
            expect(addressDiv.textContent).toBe('');
        });

        test('handles special characters', () => {
            const item = createResultItem('C/ España & América', 'Nº 10-12');

            const nameDiv = item.querySelector('.search-result-name');
            expect(nameDiv.textContent).toBe('C/ España & América');
        });
    });
});
