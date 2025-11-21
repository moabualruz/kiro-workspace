# Standard: End-to-End Testing

## Description

End-to-End (E2E) Testing verifies complete user workflows from start to finish. E2E tests simulate real user interactions and test the entire application stack.

## Applicability

This standard applies to:

- Critical user workflows
- User registration and login
- Payment flows
- Data migration paths
- Complex multi-step processes

## Requirements

1. **Test Complete Workflows**
   - Test from user perspective
   - Cover entire application stack
   - Verify all integrations
   - Test real scenarios

2. **Use Production-Like Environment**
   - Use staging environment
   - Use real databases
   - Use real external services
   - Replicate production setup

3. **Support Multiple Browsers**
   - Test on Chrome, Firefox, Safari
   - Test on mobile browsers
   - Verify cross-browser compatibility
   - Handle browser-specific issues

4. **Handle Flakiness**
   - Use explicit waits
   - Retry failed tests
   - Handle timing issues
   - Isolate test data

## Implementation

### Step 1: Choose E2E Framework

- Playwright
- Cypress
- Selenium
- WebdriverIO

### Step 2: Implement Page Objects

Create page objects to abstract UI interactions.

### Step 3: Handle Waits

Use explicit waits for dynamic content.

### Step 4: Support Parallel Execution

Run tests in parallel with isolated data.

## Examples

### Playwright E2E Test

```typescript
import { test, expect } from '@playwright/test';

test.describe('User Registration', () => {
  test('should register a new user', async ({ page }) => {
    await page.goto('http://localhost:3000/register');
    
    await page.fill('input[name="email"]', 'user@example.com');
    await page.fill('input[name="name"]', 'John Doe');
    await page.fill('input[name="password"]', 'SecurePassword123');
    
    await page.click('button[type="submit"]');
    
    await expect(page).toHaveURL('http://localhost:3000/dashboard');
    await expect(page.locator('text=Welcome, John')).toBeVisible();
  });
});
```

## Related Standards

- [Integration Testing](./integration-testing-standard.md)
- [Unit Testing](./unit-testing-standard.md)

## Sources

- **Pattern**: End-to-End Testing
- **Extracted from**: 4 workspace documents
- **Industry Standard**: Essential for user-facing applications
- **References**:
  - Playwright Documentation
  - Cypress Documentation

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
