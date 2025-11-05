# GitHub Actions Workflows

This directory contains GitHub Actions workflows for continuous integration and deployment.

## Workflows

### JavaScript Unit Tests (`javascript-tests.yml`)

Automatically runs Jest unit tests for JavaScript code on every push and pull request.

#### Triggers

- **Push** to `main`, `master`, or `develop` branches
- **Pull requests** targeting `main`, `master`, or `develop` branches
- **Manual trigger** via workflow dispatch

#### Jobs

##### 1. **test**
Runs unit tests across multiple Node.js versions to ensure compatibility.

**Matrix Strategy:**
- Node.js 18.x
- Node.js 20.x

**Steps:**
1. **Checkout repository** - Gets the latest code
2. **Setup Node.js** - Installs specified Node.js version with npm caching
3. **Install dependencies** - Runs `npm ci` for clean, reproducible builds
4. **Run unit tests** - Executes `npm test` to run all Jest tests
5. **Generate coverage report** - Creates coverage reports (Node.js 20.x only)
6. **Upload coverage artifacts** - Saves coverage reports for 30 days
7. **Display coverage summary** - Shows coverage statistics in workflow summary

##### 2. **test-report**
Provides a final summary of test results.

**Steps:**
1. **Report test status** - Shows success/failure status with emoji indicators

#### Coverage Reports

Coverage reports are generated for Node.js 20.x and include:

- **Text summary** - Console output with coverage percentages
- **HTML report** - Interactive browsable coverage report
- **LCOV report** - Machine-readable coverage data
- **JSON summary** - Structured coverage data

Coverage artifacts are retained for **30 days** and can be downloaded from the workflow run page.

#### Viewing Results

1. Navigate to the **Actions** tab in your GitHub repository
2. Select the **JavaScript Unit Tests** workflow
3. Click on a specific workflow run to see details
4. View the **Summary** tab for coverage information
5. Download **coverage-report** artifact for detailed HTML report

#### Badge

Add a status badge to your README:

```markdown
![JavaScript Tests](https://github.com/gaarutyunov/malaga-bike/actions/workflows/javascript-tests.yml/badge.svg)
```

#### Local Testing

Before pushing, test locally to ensure CI will pass:

```bash
# Run all tests
npm test

# Run with coverage
npm run test:coverage

# Watch mode for development
npm run test:watch
```

#### Troubleshooting

**Tests fail in CI but pass locally:**
- Ensure you're using the same Node.js version
- Run `npm ci` instead of `npm install` to match CI behavior
- Check for environment-specific issues (timezone, locale, etc.)

**Coverage artifacts not uploading:**
- Ensure tests ran successfully
- Check that coverage directory was created
- Verify Node.js version matches matrix (20.x)

**Workflow not triggering:**
- Check branch names match trigger conditions
- Ensure workflow file is in `.github/workflows/`
- Verify YAML syntax is valid

#### Performance

**Caching:** npm dependencies are cached to speed up subsequent runs.

**Typical run time:**
- Initial run: ~2-3 minutes
- Cached run: ~1-2 minutes

#### Future Enhancements

Potential improvements:

- [ ] Add code quality checks (ESLint, Prettier)
- [ ] Integrate with codecov.io or coveralls.io
- [ ] Add performance benchmarking
- [ ] Run tests on multiple operating systems (Windows, macOS)
- [ ] Add automatic PR comments with coverage changes
- [ ] Implement test result annotations for failed tests

## Contributing

When adding new workflows:

1. Follow existing naming conventions
2. Use the latest versions of GitHub Actions
3. Add comprehensive documentation
4. Test thoroughly before merging
5. Update this README with workflow details

## Resources

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [Node.js Action](https://github.com/actions/setup-node)
- [Jest Documentation](https://jestjs.io/)
