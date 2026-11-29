# Malaga Bike Lanes 🚴

A cross-platform Dioxus application for exploring bike lanes in Málaga, Spain, with real-time location tracking.

**Available on**: Web 🌐 | iOS 📱

## Features

- 📍 **Real-time Location Tracking**: Track your current position while riding
- 🗺️ **Interactive Map**: Explore Málaga's bike lanes on an interactive Leaflet map
- 🛣️ **Open Data Integration**: Uses official bike lane data from Málaga's open data portal
- 🎨 **Modern UI**: Clean, responsive interface with gradient styling

## Data Source

Bike lane data is sourced from the [Ayuntamiento de Málaga Open Data Portal](https://datosabiertos.malaga.eu/dataset/carriles-bici) under the Creative Commons Attribution 4.0 International License.

## Prerequisites

### For Web Development
- Rust (latest stable version)
- Dioxus CLI: `cargo install dioxus-cli`
- wasm32 target: `rustup target add wasm32-unknown-unknown`

### For iOS Development
- All web prerequisites above
- macOS with Xcode installed
- iOS targets: `rustup target add aarch64-apple-ios aarch64-apple-ios-sim`
- Apple Developer account (for device deployment)

See [IOS_BUILD.md](IOS_BUILD.md) for detailed iOS build instructions.

## Building & Running

### Web Platform

#### Development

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

#### Production Build

```bash
dx build --release
```

The built application will be in the `dist/` directory.

### iOS Platform

```bash
# Build and run on iOS Simulator
dx serve --platform ios

# Build for release
dx build --platform ios --release
```

For detailed iOS build instructions, code signing, and App Store deployment, see [IOS_BUILD.md](IOS_BUILD.md).

## Usage

1. Open the application in a web browser
2. Allow location access when prompted (for tracking your position)
3. The map will load and display all bike lanes in Málaga
4. Your current location will appear as a marker on the map
5. Bike lanes are shown as green lines on the map

## Technology Stack

- **[Dioxus](https://dioxuslabs.com/) 0.7**: Rust UI framework with web and mobile support
- **[MapLibre GL JS](https://maplibre.org/)**: Interactive map rendering library
- **OpenStreetMap**: Map tiles
- **Web APIs**: Geolocation for position tracking
- **[Playwright](https://playwright.dev/)**: End-to-end testing framework
- **WKWebView** (iOS): Native webview for iOS app

### Cross-Platform Architecture

The app uses a unified codebase for both web and mobile:
- **Web**: Compiled to WebAssembly, runs in browsers
- **iOS**: Runs in WKWebView with native iOS wrapper
- All map interactions, geolocation, and UI work identically on both platforms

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

## Continuous Integration

The project includes automated workflows for both web and iOS platforms:

### Web Platform CI
- **Tests**: Rust tests, Clippy, formatting checks
- **Build verification**: Automated build tests on PRs
- **Playwright E2E tests**: Full end-to-end testing
- **Deployment**: Automatic deployment to GitHub Pages on main branch

### iOS Platform CI
- **Automated builds**: iOS app builds on PRs and main branch
- **Manual builds**: Trigger builds manually via GitHub Actions
- **Unsigned verification**: PR builds verify the app compiles
- **Signed builds**: Optional signed builds for distribution (requires secrets)

See [IOS_BUILD.md](IOS_BUILD.md) for details on setting up iOS code signing for CI.

## License

This project is open source. Bike lane data is provided by Ayuntamiento de Málaga under CC BY 4.0.