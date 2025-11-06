(function() {
    'use strict';

    // Global error tracking
    const errorLog = [];
    const MAX_ERROR_LOG_SIZE = 50;

    // Enhanced error logger
    function logError(error, context = {}) {
        const errorInfo = {
            timestamp: new Date().toISOString(),
            message: error.message || String(error),
            stack: error.stack || new Error().stack,
            context: context,
            userAgent: navigator.userAgent,
            url: window.location.href
        };

        // Add to error log
        errorLog.push(errorInfo);
        if (errorLog.length > MAX_ERROR_LOG_SIZE) {
            errorLog.shift();
        }

        // Log to console with context
        console.group('🔴 ERROR CAUGHT');
        console.error('Message:', errorInfo.message);
        console.error('Context:', errorInfo.context);
        console.error('Stack:', errorInfo.stack);
        console.error('Time:', errorInfo.timestamp);
        console.groupEnd();

        // Store in window for debugging
        window.__errorLog = errorLog;

        return errorInfo;
    }

    // Global error handler
    window.addEventListener('error', function(event) {
        logError(event.error || new Error(event.message), {
            type: 'window.error',
            filename: event.filename,
            lineno: event.lineno,
            colno: event.colno,
            target: event.target?.tagName
        });
    }, true);

    // Unhandled promise rejection handler
    window.addEventListener('unhandledrejection', function(event) {
        logError(event.reason, {
            type: 'unhandledrejection',
            promise: 'Promise rejected'
        });
    });

    // Wrap fetch to catch network errors
    const originalFetch = window.fetch;
    window.fetch = function(...args) {
        const url = args[0];
        console.log('🌐 Fetch:', url);

        return originalFetch.apply(this, args)
            .then(response => {
                if (!response.ok) {
                    console.warn(`⚠️ Fetch failed: ${url} - ${response.status} ${response.statusText}`);
                }
                return response;
            })
            .catch(error => {
                logError(error, {
                    type: 'fetch-error',
                    url: url
                });
                throw error;
            });
    };

    // Expose error log access
    window.getErrorLog = function() {
        return errorLog;
    };

    window.clearErrorLog = function() {
        errorLog.length = 0;
        console.log('✅ Error log cleared');
    };

    window.printErrorLog = function() {
        console.group('📋 Error Log (' + errorLog.length + ' errors)');
        errorLog.forEach((err, index) => {
            console.group(`Error #${index + 1} - ${err.timestamp}`);
            console.log('Message:', err.message);
            console.log('Context:', err.context);
            console.log('Stack:', err.stack);
            console.groupEnd();
        });
        console.groupEnd();
    };

    console.log('✅ Error handler initialized. Use window.printErrorLog() to see all errors.');
    console.log('   Use window.getErrorLog() to get error array.');
    console.log('   Use window.clearErrorLog() to clear the log.');

})();
