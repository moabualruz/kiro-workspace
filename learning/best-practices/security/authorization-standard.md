# Standard: Authorization

## Description

Authorization is the process of determining what an authenticated user is allowed to do. It controls access to resources and operations based on user roles and permissions.

## Applicability

This standard applies to:

- All projects with access control
- Role-based access control (RBAC)
- Attribute-based access control (ABAC)
- Resource-level permissions
- API endpoints

## Requirements

1. **Enforce Access Control**
   - Check permissions before access
   - Deny by default
   - Support role-based access
   - Support attribute-based access

2. **Support Role-Based Access**
   - Define roles
   - Assign roles to users
   - Check roles before access
   - Support role hierarchies

3. **Implement Attribute-Based Access**
   - Define attributes
   - Create policies
   - Evaluate policies
   - Support dynamic policies

4. **Audit Access Decisions**
   - Log access decisions
   - Track permission changes
   - Monitor access patterns
   - Alert on suspicious activity

## Implementation

### Step 1: Define Roles and Permissions

Create a role and permission model.

### Step 2: Implement Access Control

Check permissions before allowing access.

### Step 3: Support Dynamic Policies

Create policies that can be updated without code changes.

### Step 4: Implement Audit Logging

Log all access decisions.

## Examples

### Role-Based Access Control

```typescript
@Injectable()
export class AuthorizationService {
  async checkAccess(user: User, resource: string, action: string): Promise<boolean> {
    const permissions = await this.getPermissions(user);
    return permissions.some(p => p.resource === resource && p.action === action);
  }
}

@Controller('admin')
@UseGuards(JwtAuthGuard, RoleGuard)
@Roles('admin')
export class AdminController {
  @Get('users')
  getUsers() {
    return this.userService.findAll();
  }
}
```

## Related Standards

- [Authentication](./authentication-standard.md)
- [Input Validation](./input-validation-standard.md)

## Sources

- **Pattern**: Authorization
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for secure applications
- **References**:
  - OWASP Authorization Cheat Sheet
  - RBAC vs ABAC

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
