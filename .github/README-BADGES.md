# README Badge Suggestions

Add these badges to your main README.md to show project status:

## JavaScript Unit Tests

```markdown
![JavaScript Tests](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml/badge.svg)
```

**Preview:**
![JavaScript Tests](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml/badge.svg)

## Full Badge Set Example

Here's a suggested badge section for your README:

```markdown
# Malaga Bike Lanes

![JavaScript Tests](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml/badge.svg)
![License](https://img.shields.io/github/license/gaarutyunov/malaga-bike)
![Node Version](https://img.shields.io/badge/node-%3E%3D18.0.0-brightgreen)
![Jest](https://img.shields.io/badge/tested%20with-jest-brightgreen)

> Interactive map of bike lanes in Málaga, Spain
```

## Alternative Badge Styles

### With Links

```markdown
[![JavaScript Tests](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml/badge.svg)](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml)
```

### Specific Branch

```markdown
![JavaScript Tests](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml/badge.svg?branch=main)
```

## Testing Section in README

Add a testing section to your main README:

```markdown
## Testing

This project includes comprehensive testing:

- **Unit Tests**: 95+ Jest tests covering utility functions, algorithms, and UI components
- **E2E Tests**: Playwright tests for full application workflows

### Running Tests

```bash
# Install dependencies
npm install

# Run unit tests
npm test

# Run with coverage
npm run test:coverage

# Run E2E tests
cd playwright-tests
npm test
```

See [TESTING.md](TESTING.md) for detailed testing documentation.
```
