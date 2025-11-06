## Description

<!-- Provide a brief summary of the changes in this PR -->

## Type of Change

- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update
- [ ] Refactoring (no functional changes)
- [ ] Performance improvement
- [ ] Test coverage improvement

## Changes Made

<!-- List the key changes made in this PR -->

-
-
-

## Related Issues

<!-- Link to related issues using #issue-number -->

Fixes #
Related to #

## Test Coverage

**IMPORTANT**: All PRs must include appropriate test coverage. See [CONTRIBUTING.md](../CONTRIBUTING.md#test-requirements) for detailed testing guidelines.

### Test Checklist

- [ ] Added unit tests for new functions
- [ ] Added E2E tests for new user workflows
- [ ] Updated existing tests for modified behavior
- [ ] All tests pass locally (`npm test` and `cd playwright-tests && npx playwright test`)
- [ ] Test coverage is adequate (verified with `npm run test:coverage`)
- [ ] Tests cover edge cases and error scenarios
- [ ] Test descriptions are clear and descriptive

### New Test Cases Added

<!-- List the specific test cases added in this PR -->

**Unit Tests** (`__tests__/`):
-
-

**E2E Tests** (`playwright-tests/tests/`):
-
-

**Test Coverage Metrics**:
<!-- Include coverage report summary if applicable -->
```
Statements: XX%
Branches: XX%
Functions: XX%
Lines: XX%
```

### Test Rationale

<!-- Explain why the added tests adequately cover the changes -->


## How to Test

<!-- Provide steps for reviewers to test the changes -->

1.
2.
3.

## Screenshots/Recordings

<!-- If applicable, add screenshots or recordings to demonstrate the changes -->

## Breaking Changes

<!-- List any breaking changes and migration steps -->

- [ ] No breaking changes

If there are breaking changes:
-
- Migration steps:
  1.
  2.

## Documentation Updates

- [ ] Updated README.md (if applicable)
- [ ] Updated TESTING.md (if applicable)
- [ ] Updated inline code comments
- [ ] Updated API documentation (if applicable)

## Checklist

- [ ] My code follows the project's coding standards
- [ ] I have performed a self-review of my code
- [ ] I have commented my code, particularly in hard-to-understand areas
- [ ] I have made corresponding changes to the documentation
- [ ] My changes generate no new warnings
- [ ] I have added tests that prove my fix is effective or that my feature works
- [ ] New and existing unit tests pass locally with my changes
- [ ] New and existing E2E tests pass locally with my changes
- [ ] Any dependent changes have been merged and published

## For Claude / AI Reviewers

**Automated Test Review Required**: If this PR was created or reviewed by Claude (or another AI assistant), ensure the following has been completed:

- [ ] Analyzed all code changes and identified modified functions/components
- [ ] Reviewed existing test coverage for modified code
- [ ] Identified gaps in test coverage
- [ ] Proposed specific test cases for new functionality
- [ ] Added comprehensive test cases (happy path, edge cases, error cases)
- [ ] Verified all tests pass
- [ ] Updated TESTING.md if new test files or patterns were added
- [ ] Included detailed "Test Coverage Review" section below

### Test Coverage Review

<!-- Claude/AI: Include detailed test review analysis here -->

**Changes Summary**:
<!-- What was changed? -->

**Test Files Reviewed**:
<!-- Which test files were checked? -->

**Test Coverage Assessment**:
<!-- How well are the changes covered by tests? -->

**New Test Cases Added**:
<!-- List all new test cases with file locations -->

**Coverage Verification**:
<!-- Did coverage improve/maintain? Any gaps? -->

---

See [CONTRIBUTING.md](../CONTRIBUTING.md#claude-pr-review-guidelines) for detailed guidelines on test review requirements.
