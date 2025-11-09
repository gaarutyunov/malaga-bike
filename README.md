# Malaga Bike Lanes 🚴

A Dioxus web application for exploring bike lanes in Málaga, Spain, with a custom WebGL renderer.

## Features

- 📍 **Real-time Location Tracking**: Track your current position while riding
- 🗺️ **Custom WebGL Renderer**: Pure Rust WebGL implementation with minimal dependencies
- 🛣️ **Open Data Integration**: Uses official bike lane data from Málaga's open data portal
- 🎨 **Minimal Design**: Clean, lightweight interface with monospace fonts

## Data Source

Bike lane data is sourced from the [Ayuntamiento de Málaga Open Data Portal](https://datosabiertos.malaga.eu/dataset/carriles-bici) under the Creative Commons Attribution 4.0 International License.

## Prerequisites

- Rust (latest stable version)
- Dioxus CLI: `cargo install dioxus-cli`
- wasm32 target: `rustup target add wasm32-unknown-unknown`

## Building & Running

### Development

```bash
# Install Dioxus CLI if not already installed
cargo install dioxus-cli

# Add wasm target
rustup target add wasm32-unknown-unknown

# Run development server
dx serve
```

### Production Build

```bash
dx build --release
```

The built application will be in the `dist/` directory.

## Usage

1. Open the application in a web browser
2. Allow location access when prompted (for tracking your position)
3. The map will load and display all bike lanes in Málaga
4. Your current location will appear as a marker on the map
5. Use zoom controls (+/-) to zoom in/out
6. Click the location button to refocus on your current position
7. Pan the map by dragging

## Technology Stack

- **[Dioxus](https://dioxuslabs.com/) 0.7**: Rust UI framework
- **WebGL**: GPU-accelerated graphics rendering
- **[web-sys](https://rustwasm.github.io/wasm-bindgen/web-sys/)**: Rust bindings for Web APIs
- **[wasm-bindgen](https://rustwasm.github.io/wasm-bindgen/)**: Rust/JavaScript interoperability
- **[gloo](https://github.com/rustwasm/gloo)**: Modular toolkit for Rust/WASM
- **[Playwright](https://playwright.dev/)**: End-to-end testing framework

## Testing

The application includes 4 essential end-to-end tests using Playwright:

1. Map rendering and data loading
2. Zoom controls functionality
3. Location following behavior
4. Location button refocusing

### Run Tests

```bash
cd playwright-tests
npm install
npx playwright install --with-deps chromium
npm test
```

See [playwright-tests/README.md](playwright-tests/README.md) for detailed testing documentation.

## Project Structure

```
src/
  main.rs                  - Application entry point
  webgl_demo.rs           - Demo app component
  webgl_map_component.rs  - Main map component with UI
  webgl_renderer.rs       - WebGL rendering engine
  map_data.rs             - GeoJSON data structures and parsing

assets/
  carriles-bici.geojson   - Málaga bike lanes data
  *.svg                   - UI icons

playwright-tests/
  bike-app.spec.js        - E2E test scenarios
  playwright.config.js    - Test configuration
```

## License

This project is open source. Bike lane data is provided by Ayuntamiento de Málaga under CC BY 4.0.
