# Malaga Bike Lanes 🚴

A Dioxus web application for exploring bike lanes in Málaga, Spain, with real-time location tracking.

## Features

- 📍 **Real-time Location Tracking**: Track your current position while riding
- 🗺️ **Interactive Map**: Explore Málaga's bike lanes on an interactive map
- 🛣️ **Open Data Integration**: Uses official bike lane data from Málaga's open data portal
- 🎨 **Modern UI**: Clean, responsive interface with gradient styling
- 📱 **Mobile Support**: Native iOS and Android apps via webview

## Data Source

Bike lane data is sourced from the [Ayuntamiento de Málaga Open Data Portal](https://datosabiertos.malaga.eu/dataset/carriles-bici) under the Creative Commons Attribution 4.0 International License.

## Platforms

This app runs on:
- 🌐 **Web**: Browser-based application (primary platform)
- 📱 **iOS**: Native iOS app (iOS 13.0+)
- 🤖 **Android**: Native Android app (API 24+)

## Prerequisites

### Web Development
- Rust (latest stable version)
- Dioxus CLI: `cargo install dioxus-cli`
- wasm32 target: `rustup target add wasm32-unknown-unknown`

### Mobile Development
See [MOBILE.md](MOBILE.md) for detailed mobile build instructions.

## Building & Running

### Web Development

```bash
# Install Dioxus CLI if not already installed
cargo install dioxus-cli

# Add wasm target
rustup target add wasm32-unknown-unknown

# Run development server
dx serve

# Or without Dioxus CLI
cargo build --target wasm32-unknown-unknown
```

### Web Production Build

```bash
dx build --release
```

The built application will be in the `dist/` directory.

### Mobile Development

For building iOS and Android apps, see the comprehensive [Mobile Build Guide](MOBILE.md).

Quick start:
```bash
# iOS (macOS only)
dx build --platform ios

# Android
dx build --platform android
```

## Usage

1. Open the application in a web browser
2. Allow location access when prompted (for tracking your position)
3. The map will load and display all bike lanes in Málaga
4. Your current location will appear as a marker on the map
5. Bike lanes are shown as green lines on the map

## Technology Stack

- **[Dioxus](https://dioxuslabs.com/) 0.7**: Rust UI framework with web and mobile support
- **[MapLibre GL JS](https://maplibre.org/)**: High-performance interactive map library
- **OpenStreetMap**: Map tiles and geocoding
- **Web APIs**: Geolocation for position tracking (works in webview)
- **[Playwright](https://playwright.dev/)**: End-to-end testing framework
- **Native Webview**: WKWebView (iOS) and Android System WebView for mobile apps

## Testing

The application includes comprehensive end-to-end tests using Playwright.

### Run Tests

```bash
cd playwright-tests
npm install
npx playwright install --with-deps
npx playwright test
```

### Test with UI

```bash
cd playwright-tests
npx playwright test --ui
```

See [playwright-tests/README.md](playwright-tests/README.md) for detailed testing documentation.

### Test Coverage

- ✅ UI rendering and layout
- ✅ Map display and interactions
- ✅ Bike lanes data loading
- ✅ Geolocation functionality
- ✅ Error handling
- ✅ Responsive design

## License

This project is open source. Bike lane data is provided by Ayuntamiento de Málaga under CC BY 4.0.