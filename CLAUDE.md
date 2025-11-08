# Malaga Bike Lanes - Developer Guide for Claude

## Project Overview

A Dioxus web application for exploring bike lanes in Málaga, Spain with real-time location tracking.

**Tech Stack:**
- **Rust/Dioxus 0.7** - UI framework
- **WASM** - Web assembly compilation target
- **JavaScript** - Map interactions and utilities
- **MapLibre GL JS** - Interactive maps
- **Jest** - JavaScript unit tests
- **Playwright** - End-to-end tests

**Data Source:** Málaga Open Data Portal (bike lanes GeoJSON)

## Common Commands

### Rust Development
```bash
# Format Rust code (MANDATORY before commit)
cargo fmt

# Check formatting
cargo fmt -- --check

# Run Clippy linter (MANDATORY - no warnings allowed)
cargo clippy -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings

# Build for development
cargo build

# Build for WASM (required for this project)
cargo build --target wasm32-unknown-unknown

# Run development server
dx serve

# Production build
dx build --release
```

### JavaScript Testing
```bash
# Run unit tests (Jest)
npm test

# Run tests with coverage
npm run test:coverage

# Run tests in watch mode
npm run test:watch

# Run E2E tests (Playwright)
cd playwright-tests && npx playwright test

# Run E2E tests with UI
cd playwright-tests && npx playwright test --ui
```

### Git Setup
```bash
# Configure pre-commit hooks (HIGHLY RECOMMENDED)
git config core.hooksPath .githooks
chmod +x .githooks/pre-commit
```

## Code Quality Requirements

### Rust Code Standards

**MANDATORY before every commit:**

1. **`cargo fmt`** - All Rust code must be formatted
2. **`cargo clippy -- -D warnings`** - Zero warnings allowed
3. **`cargo build`** - Project must build successfully

**Pre-commit hook** (`.githooks/pre-commit`) runs these checks automatically if configured.

### JavaScript Standards

- Follow existing code style
- All Jest tests must pass: `npm test`
- No console errors or warnings

## Testing Requirements

### Test Coverage Standards

Every PR **MUST** include tests for:
- New features (unit + E2E tests)
- Bug fixes (regression tests)
- Modified functionality (updated tests)

### Test Structure

**JavaScript Unit Tests** (`__tests__/*.test.js`):
- Distance calculations (`distance-calculations.test.js`)
- Search functions (`search-functions.test.js`)
- Graph & routing (`graph-routing.test.js`)
- UI functions (`ui-functions.test.js`)

**E2E Tests** (`playwright-tests/tests/*.spec.ts`):
- Complete user workflows
- UI interactions
- Map functionality

### Test Coverage Checklist

Tests must cover:
- Happy path (normal use cases)
- Edge cases (empty inputs, boundary values)
- Error cases (null, undefined, invalid inputs)
- Integration points

## Repository Conventions

### Branch Naming

- Feature branches: `feature/your-feature-name`
- Claude branches: `claude/description-sessionId`

### Git Workflow

1. Create feature branch from main
2. Make changes and write tests
3. Run code quality checks (fmt, clippy, tests)
4. Commit with clear message
5. Push to fork/branch
6. Open Pull Request

### Pre-Push Checklist

Run before every push:
```bash
cargo fmt
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
npm test
cd playwright-tests && npx playwright test  # Optional but recommended
```

## File Structure

```
malaga-bike/
├── src/                    # Rust source code
│   └── main.rs            # Main application entry
├── assets/                # JavaScript files
│   ├── draw-bike-lanes.js # Map rendering, distance calculations, routing
│   ├── search.js          # Place search and validation
│   └── geojson/           # Bike lane data
├── __tests__/             # JavaScript unit tests
├── playwright-tests/      # E2E tests
├── .githooks/             # Git hooks (pre-commit)
├── public/                # Static assets
└── dist/                  # Build output (generated)
```

## Key Files and Functions

### `src/main.rs`
- Main Dioxus application
- Map component setup
- UI rendering

### `assets/draw-bike-lanes.js`
**Core Functions:**
- `calculateDistance(coord1, coord2)` - Haversine distance
- `calculateGeometryLength(geometry)` - GeoJSON length calculation
- `formatLength(meters)` - Format distances for display
- `getLaneEndpoints(feature)` - Extract endpoints from GeoJSON
- `lanesAreConnected(lane1, lane2)` - Detect lane connections
- `vertexKey(lng, lat)` - Create vertex identifiers
- `findNearVertex(lng, lat, vertices, threshold)` - Find nearby vertices
- `euclideanDistance(coord1, coord2)` - Euclidean distance

### `assets/search.js`
**Core Functions:**
- `displayMalagaResults(features)` - Display search results in UI
- `displayNoResults()` - Show "no results" message
- `validateCoordinates(lng, lat)` - Validate geographic coordinates
- `formatAddress(properties)` - Format addresses from API data
- Debounced search functionality

## Claude-Specific Guidelines

### When Reviewing PRs

For every PR, you must:

1. **Analyze changes** - Identify modified functions/components
2. **Review tests** - Check if tests exist and cover changes
3. **Identify gaps** - List missing test coverage
4. **Propose tests** - Suggest specific test cases with rationale
5. **Verify checks** - Ensure fmt, clippy, and tests pass

### Test Proposal Format

For new functionality, propose:
- **Unit tests** - Normal cases, edge cases, error cases, integration
- **E2E tests** - User workflows, UI interactions
- **File locations** - Which test file to update

### Blocking Issues

Flag these as requiring attention:
- No tests for new functionality
- Failing tests
- Decreased coverage
- Missing edge/error case coverage
- Clippy warnings
- Unformatted code

## Development Setup

### Initial Setup
```bash
# Install Rust and tools
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli

# Install JavaScript dependencies
npm install

# Install Playwright
cd playwright-tests && npm install && npx playwright install --with-deps

# Configure git hooks (recommended)
git config core.hooksPath .githooks
chmod +x .githooks/pre-commit
```

### CI/CD

GitHub Actions runs on push/PR:
- `cargo fmt -- --check`
- `cargo clippy -- -D warnings`
- `cargo build`
- `npm test`
- Playwright E2E tests

**PRs will not merge if any checks fail.**

## Project-Specific Notes

- **WASM target required** - All Rust builds must target `wasm32-unknown-unknown`
- **No external CDN dependencies** - Turf.js bundled locally (not CDN)
- **Coordinate precision** - Vertex keys use 4 decimal places (~10m precision)
- **Distance calculations** - Use Haversine for geographic distances, Euclidean for graph vertices
- **GeoJSON support** - Handle both LineString and MultiLineString geometries
- **Map library** - Using MapLibre GL JS (not Leaflet, despite README)

## Common Pitfalls

- Forgetting to run `cargo fmt` before commit
- Not running clippy with `-D warnings` flag
- Skipping test coverage for new features
- Not handling edge cases (null, undefined, empty arrays)
- Not testing both LineString and MultiLineString geometries
- Using wrong distance calculation (Haversine vs Euclidean)

## Questions or Issues

- Review detailed docs: `CONTRIBUTING.md`, `TESTING.md`
- Open GitHub issue for discussion
- Contact maintainers

---

**Remember:** Run `cargo fmt`, `cargo clippy -- -D warnings`, and `npm test` before every commit!
