# Standard: Authentication

## Description

Authentication is the process of verifying that a user is who they claim to be. It's the foundation of security in any application with user access.

## Applicability

This standard applies to:

- All projects with user access
- Web applications
- Mobile applications
- APIs
- Microservices

## Requirements

1. **Verify User Identity**
   - Authenticate users before access
   - Support multiple auth methods
   - Verify credentials securely
   - Prevent brute force attacks

2. **Support Multiple Auth Methods**
   - Username/password
   - OAuth 2.0
   - OpenID Connect
   - Multi-factor authentication

3. **Secure Credential Storage**
   - Hash passwords with strong algorithms
   - Use salt for password hashing
   - Never store plain text passwords
   - Support password reset securely

4. **Handle Session Management**
   - Create secure sessions
   - Set appropriate session timeouts
   - Invalidate sessions on logout
   - Prevent session fixation

## Implementation

### Step 1: Choose Authentication Method

- JWT for stateless authentication
- Sessions for stateful authentication
- OAuth 2.0 for third-party authentication
- SAML for enterprise authentication

### Step 2: Implement Secure Password Hashing

Use bcrypt, Argon2, or PBKDF2.

### Step 3: Implement Session Management

Create and manage user sessions securely.

### Step 4: Implement Multi-Factor Authentication

Add additional security with MFA.

## Examples

### JWT Authentication

```typescript
@Injectable()
export class AuthService {
  constructor(private jwtService: JwtService) {}

  async login(email: string, password: string): Promise<{ access_token: string }> {
    const user = await this.userRepository.findByEmail(email);
    if (!user || !await bcrypt.compare(password, user.passwordHash)) {
      throw new UnauthorizedException('Invalid credentials');
    }

    const payload = { sub: user.id, email: user.email };
    return {
      access_token: this.jwtService.sign(payload),
    };
  }
}

@Controller('protected')
@UseGuards(JwtAuthGuard)
export class ProtectedController {
  @Get()
  getProtected(@Request() req) {
    return { message: `Hello ${req.user.email}` };
  }
}
```

## Related Standards

- [Authorization](./authorization-standard.md)
- [Secrets Management](./secrets-management-standard.md)

## Sources

- **Pattern**: Authentication
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for all applications
- **References**:
  - OWASP Authentication Cheat Sheet
  - JWT Best Practices

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
