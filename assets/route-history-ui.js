(function() {
    'use strict';

    /**
     * Populate the route history modal with saved routes
     */
    window.populateRouteHistory = function() {
        const container = document.getElementById('route-history-list');
        if (!container) {
            console.warn('Route history container not found');
            return;
        }

        const routes = window.getSavedRoutes();
        console.log('Populating route history with', routes.length, 'route(s)');

        // Clear existing content
        container.innerHTML = '';

        if (routes.length === 0) {
            // Show empty state
            const emptyState = document.createElement('div');
            emptyState.style.cssText = 'padding: 40px 20px; text-align: center; color: rgba(0,0,0,0.5);';
            emptyState.innerHTML = '<p>No tracked routes yet</p><p style="font-size: 13px; margin-top: 8px;">Start tracking to save your routes</p>';
            container.appendChild(emptyState);
            return;
        }

        // Create route items
        routes.forEach(function(route, index) {
            const item = createRouteHistoryItem(route, index);
            container.appendChild(item);
        });
        console.log('Route history populated successfully');
    };

    /**
     * Create a route history item element
     */
    function createRouteHistoryItem(route, index) {
        const item = document.createElement('div');
        item.className = 'route-history-item';
        item.style.cssText = 'background: color-mix(in srgb, white 50%, transparent); border-radius: 12px; padding: 14px; margin-bottom: 10px; cursor: pointer; transition: all 0.2s;';

        // Route header
        const header = document.createElement('div');
        header.style.cssText = 'display: flex; justify-content: space-between; align-items: start; margin-bottom: 8px;';

        const titleSection = document.createElement('div');
        titleSection.style.cssText = 'flex: 1;';

        const title = document.createElement('div');
        title.style.cssText = 'font-weight: 600; font-size: 15px; color: rgba(0,0,0,0.9); margin-bottom: 4px;';
        title.textContent = route.name || 'Unnamed Route';

        const date = document.createElement('div');
        date.style.cssText = 'font-size: 12px; color: rgba(0,0,0,0.6);';
        date.textContent = formatRouteDate(route.startTime);

        titleSection.appendChild(title);
        titleSection.appendChild(date);

        // Action buttons
        const actions = document.createElement('div');
        actions.style.cssText = 'display: flex; gap: 8px;';

        const playButton = document.createElement('button');
        playButton.className = 'route-action-button';
        playButton.style.cssText = 'padding: 8px 12px; background: color-mix(in srgb, #3b82f6 80%, transparent); backdrop-filter: blur(10px); border: none; border-radius: 8px; color: white; font-size: 12px; cursor: pointer; font-weight: 600;';
        playButton.textContent = 'Replay';
        playButton.onclick = function(e) {
            e.stopPropagation();
            replayRouteById(route.id);
        };

        const deleteButton = document.createElement('button');
        deleteButton.className = 'route-action-button';
        deleteButton.style.cssText = 'padding: 8px 12px; background: color-mix(in srgb, #ef4444 80%, transparent); backdrop-filter: blur(10px); border: none; border-radius: 8px; color: white; font-size: 12px; cursor: pointer; font-weight: 600;';
        deleteButton.textContent = 'Delete';
        deleteButton.onclick = function(e) {
            e.stopPropagation();
            deleteRouteById(route.id);
        };

        actions.appendChild(playButton);
        actions.appendChild(deleteButton);

        header.appendChild(titleSection);
        header.appendChild(actions);

        // Route stats
        const stats = document.createElement('div');
        stats.style.cssText = 'display: flex; justify-content: space-between; align-items: center; padding-top: 8px; border-top: 1px solid color-mix(in srgb, black 10%, transparent);';

        const iconStyle = 'width: 14px; height: 14px; vertical-align: -2px; margin-right: 4px; opacity: 0.7;';

        const distance = document.createElement('div');
        distance.style.cssText = 'font-size: 14px; color: rgba(0,0,0,0.8);';
        distance.innerHTML = `<strong><img src="${window.assetPaths.ruler}" alt="Distance" style="${iconStyle}"/>${window.formatDistance(route.distance)}</strong>`;

        const duration = document.createElement('div');
        duration.style.cssText = 'font-size: 14px; color: rgba(0,0,0,0.8);';
        duration.innerHTML = `<strong><img src="${window.assetPaths.clock}" alt="Duration" style="${iconStyle}"/>${window.formatDuration(route.duration)}</strong>`;

        const speed = document.createElement('div');
        speed.style.cssText = 'font-size: 14px; color: rgba(0,0,0,0.8);';
        speed.innerHTML = `<strong><img src="${window.assetPaths.bicycle}" alt="Speed" style="${iconStyle}"/>${window.formatSpeed(route.averageSpeed)}</strong>`;

        stats.appendChild(distance);
        stats.appendChild(duration);
        stats.appendChild(speed);

        item.appendChild(header);
        item.appendChild(stats);

        // Hover effect
        item.onmouseenter = function() {
            this.style.background = 'color-mix(in srgb, white 70%, transparent)';
            this.style.transform = 'translateY(-2px)';
            this.style.boxShadow = '0 4px 12px rgba(0,0,0,0.1)';
        };

        item.onmouseleave = function() {
            this.style.background = 'color-mix(in srgb, white 50%, transparent)';
            this.style.transform = 'translateY(0)';
            this.style.boxShadow = 'none';
        };

        return item;
    }

    /**
     * Replay a route by ID
     */
    function replayRouteById(routeId) {
        console.log('Replaying route:', routeId);

        // Close history modal
        const historyButton = document.getElementById('history-button');
        if (historyButton) {
            historyButton.click();
        }

        // Start replay
        window.replayRoute(routeId, 2); // 2x speed
    }

    /**
     * Delete a route by ID
     */
    function deleteRouteById(routeId) {
        if (confirm('Are you sure you want to delete this route?')) {
            const success = window.deleteRoute(routeId);
            if (success) {
                // Refresh the history list
                window.populateRouteHistory();

                // Update route count
                const count = window.getSavedRoutes().length;
                window.dispatchEvent(new CustomEvent('routeCountChanged', {
                    detail: { count }
                }));
            }
        }
    }

    /**
     * Format route date for display
     */
    function formatRouteDate(timestamp) {
        const date = new Date(timestamp);
        const now = new Date();
        const diffMs = now - date;
        const diffDays = Math.floor(diffMs / (1000 * 60 * 60 * 24));

        if (diffDays === 0) {
            return 'Today at ' + date.toLocaleTimeString('en-US', {
                hour: '2-digit',
                minute: '2-digit'
            });
        } else if (diffDays === 1) {
            return 'Yesterday at ' + date.toLocaleTimeString('en-US', {
                hour: '2-digit',
                minute: '2-digit'
            });
        } else if (diffDays < 7) {
            return date.toLocaleDateString('en-US', {
                weekday: 'long',
                hour: '2-digit',
                minute: '2-digit'
            });
        } else {
            return date.toLocaleDateString('en-US', {
                month: 'short',
                day: 'numeric',
                hour: '2-digit',
                minute: '2-digit'
            });
        }
    }

    // Auto-populate when history modal opens
    const observer = new MutationObserver(function(mutations) {
        mutations.forEach(function(mutation) {
            mutation.addedNodes.forEach(function(node) {
                // Check if the added node is the route-history-list itself
                if (node.id === 'route-history-list') {
                    window.populateRouteHistory();
                }
                // Also check if the added node contains the route-history-list
                // (needed for Dioxus which adds parent elements)
                else if (node.nodeType === Node.ELEMENT_NODE) {
                    const historyList = node.querySelector('#route-history-list');
                    if (historyList) {
                        window.populateRouteHistory();
                    }
                }
            });
        });
    });

    // Start observing the document for changes
    if (document.body) {
        observer.observe(document.body, {
            childList: true,
            subtree: true
        });
    }

    console.log('Route history UI module loaded');
})();
