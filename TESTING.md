# Testing Documentation

All testing documentation, guidelines, and best practices have been consolidated into **[CLAUDE.md](CLAUDE.md)**.

Please refer to CLAUDE.md for:
- Test coverage standards and requirements
- Testing philosophy and structure
- Running tests (Jest unit tests and Playwright E2E)
- Test file organization
- CI/CD integration
- Contributing test guidelines

## Quick Reference

### Run JavaScript Unit Tests
```bash
npm test                    # Run all tests
npm run test:coverage      # Run with coverage
npm run test:watch         # Watch mode
```

### Run E2E Tests
```bash
cd playwright-tests
npx playwright test         # Run all E2E tests
npx playwright test --ui    # Run with UI
```

### Test Requirements for PRs

Every PR **MUST** include tests for:
- New features (unit + E2E tests)
- Bug fixes (regression tests)
- Modified functionality (updated tests)

Tests must cover:
- Happy path (normal use cases)
- Edge cases (empty inputs, boundary values)
- Error cases (null, undefined, invalid inputs)
- Integration points

---

For complete testing documentation, see **[CLAUDE.md](CLAUDE.md)**.
