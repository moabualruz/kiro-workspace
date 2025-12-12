# Authentication and Authorization Best Practices

## Introduction

This document provides comprehensive best practices for implementing authentication and authorization in modern applications. These guidelines are based on current industry standards (2024-2025), OWASP recommendations, and RFC specifications including RFC 9700 (OAuth 2.0 Security Best Current Practice).

## Core Principles

### Separation of Concerns

- **Authentication**: Verifying an entity's identity (who you are)
- **Authorization**: Verifying that a requested action is approved for a specific entity (what you can do)

These are distinct processes that must be handled separately but work together to secure your application.

### Defense in Depth

Implement multiple layers of security controls. If one layer fails, others should still protect your resources.

### Least Privilege

Grant users only the minimum permissions necessary to perform their job functions. This applies both horizontally (across roles) and vertically (within hierarchies).

### Deny by Default

When no access control rules are explicitly matched, the application must deny access by default. Never assume access should be granted.

## JWT (JSON Web Token) Best Practices

### Token Structure and Signing

**Use Strong Signing Algorithms**

- Use RS256 (RSA with SHA-256) or ES256 (ECDSA with SHA-256) for production
- Avoid HS256 for public-facing APIs (symmetric key can be compromised)
- Never use the "none" algorithm
- Validate the algorithm on every token verification

```typescript
// Good: Specify allowed algorithms
jwt.verify(token, publicKey, { algorithms: ['RS256'] });

// Bad: Accepting any algorithm
jwt.verify(token, publicKey);
```

### Token Expiration and Lifecycle

**Implement Proper Expiration Times**

- Access tokens: 15-30 minutes maximum
- Refresh tokens: 7-30 days (depending on security requirements)
- ID tokens: 5-15 minutes

**Token Refresh Strategy**

- Use refresh tokens to obtain new access tokens
- Implement refresh token rotation (issue new refresh token with each use)
- Invalidate old refresh tokens after rotation
- Store refresh tokens securely (encrypted at rest)

```typescript
// Token expiration configuration
const accessTokenExpiry = '15m';
const refreshTokenExpiry = '7d';

const accessToken = jwt.sign(payload, privateKey, {
  algorithm: 'RS256',
  expiresIn: accessTokenExpiry,
  issuer: 'your-app',
  audience: 'your-api'
});
```

### Token Validation

**Validate on Every Request**

- Verify signature using public key
- Check expiration (`exp` claim)
- Validate issuer (`iss` claim)
- Validate audience (`aud` claim)
- Check not-before time (`nbf` claim) if present
- Verify token hasn't been revoked (check against revocation list)

```typescript
// Comprehensive token validation
function validateToken(token: string): TokenPayload {
  try {
    const decoded = jwt.verify(token, publicKey, {
      algorithms: ['RS256'],
      issuer: 'your-app',
      audience: 'your-api',
      clockTolerance: 30 // 30 seconds clock skew tolerance
    });
    
    // Check revocation list
    if (isTokenRevoked(decoded.jti)) {
      throw new Error('Token has been revoked');
    }
    
    return decoded;
  } catch (error) {
    throw new UnauthorizedError('Invalid token');
  }
}
```

### Token Storage

**Client-Side Storage**

- Never store tokens in localStorage (vulnerable to XSS)
- Use httpOnly, secure cookies for web applications
- Use secure storage APIs for mobile (Keychain on iOS, KeyStore on Android)
- For SPAs: Use memory storage with refresh token in httpOnly cookie

```typescript
// Setting secure cookie
res.cookie('refreshToken', refreshToken, {
  httpOnly: true,
  secure: true, // HTTPS only
  sameSite: 'strict',
  maxAge: 7 * 24 * 60 * 60 * 1000 // 7 days
});
```

### Claims and Payload

**Minimize Sensitive Data**

- Don't include passwords, credit card numbers, or other sensitive data
- Include only necessary claims
- Use token introspection for sensitive operations

**Standard Claims to Include**

- `sub` (subject): User identifier
- `iss` (issuer): Token issuer
- `aud` (audience): Intended recipient
- `exp` (expiration): Expiration timestamp
- `iat` (issued at): Issuance timestamp
- `jti` (JWT ID): Unique token identifier (for revocation)

## OAuth 2.0 and OpenID Connect (OIDC)

### OAuth 2.0 Flow Selection

**Authorization Code Flow with PKCE** (Recommended for all clients)

- Most secure flow for web and mobile applications
- PKCE (Proof Key for Code Exchange) prevents authorization code injection
- Required for public clients (SPAs, mobile apps)
- Recommended for confidential clients as additional security layer

**Never Use**

- Implicit Flow (deprecated due to security concerns)
- Resource Owner Password Credentials Flow (except for legacy migration)

### PKCE Implementation

**Always Use PKCE** (RFC 7636)

- Generate cryptographically random code verifier (43-128 characters)
- Create code challenge using SHA-256
- Send code challenge with authorization request
- Send code verifier with token request

```typescript
// Generate PKCE parameters
function generatePKCE() {
  const codeVerifier = base64URLEncode(crypto.randomBytes(32));
  const codeChallenge = base64URLEncode(
    crypto.createHash('sha256').update(codeVerifier).digest()
  );
  
  return {
    codeVerifier,
    codeChallenge,
    codeChallengeMethod: 'S256'
  };
}
```

### Redirect URI Validation

**Strict Validation Required**

- Use exact string matching (no wildcards)
- Register all redirect URIs with authorization server
- Validate redirect URI on both authorization and token endpoints
- Use HTTPS for all redirect URIs (except localhost for development)

```typescript
// Strict redirect URI validation
function validateRedirectUri(requestedUri: string, registeredUris: string[]): boolean {
  return registeredUris.includes(requestedUri);
}
```

### State Parameter

**Always Use State Parameter**

- Prevents CSRF attacks
- Generate cryptographically random state value
- Store state in session before redirect
- Validate state matches on callback

```typescript
// Generate and validate state
const state = crypto.randomBytes(16).toString('hex');
session.oauthState = state;

// On callback
if (req.query.state !== session.oauthState) {
  throw new Error('Invalid state parameter');
}
```

### Token Endpoint Authentication

**Client Authentication Methods** (in order of preference)

1. `private_key_jwt`: Asymmetric key authentication
2. `client_secret_jwt`: Symmetric key with JWT
3. `client_secret_post`: Client secret in POST body
4. Never use `client_secret_basic` with public clients

### Scope Management

**Principle of Least Privilege**

- Request only necessary scopes
- Implement scope-based access control
- Validate scopes on resource server
- Use granular scopes (e.g., `read:users`, `write:users` instead of just `users`)

## Session Management

### Session Creation

**Secure Session Establishment**

- Generate cryptographically random session IDs (minimum 128 bits)
- Set session timeout based on risk level (15-30 minutes for high-risk)
- Regenerate session ID after authentication
- Implement absolute timeout (maximum session duration)

```typescript
// Session configuration
const sessionConfig = {
  secret: process.env.SESSION_SECRET,
  resave: false,
  saveUninitialized: false,
  cookie: {
    httpOnly: true,
    secure: true,
    sameSite: 'strict',
    maxAge: 30 * 60 * 1000 // 30 minutes
  }
};
```

### Session Termination

**Proper Logout Implementation**

- Clear session data on server
- Invalidate session token
- Clear client-side cookies
- Redirect to login page
- For OAuth/OIDC: Implement RP-initiated logout

### Concurrent Session Management

**Session Limits**

- Limit number of concurrent sessions per user
- Provide session management UI for users
- Notify users of new session creation
- Allow users to terminate other sessions

## Role-Based Access Control (RBAC)

### RBAC Design Principles

**Role Definition**

- Define roles based on job functions
- Keep role hierarchy simple (avoid deep nesting)
- Separate roles from permissions
- Allow users to have multiple roles

**Permission Assignment**

- Assign permissions to roles, not directly to users
- Use positive permissions (grant access) rather than negative (deny access)
- Document all permissions clearly

### RBAC Implementation

```typescript
// RBAC structure
interface Role {
  id: string;
  name: string;
  permissions: Permission[];
}

interface Permission {
  resource: string;
  action: 'create' | 'read' | 'update' | 'delete';
}

// Check permission
function hasPermission(user: User, resource: string, action: string): boolean {
  return user.roles.some(role =>
    role.permissions.some(perm =>
      perm.resource === resource && perm.action === action
    )
  );
}

// Middleware for route protection
function requirePermission(resource: string, action: string) {
  return (req, res, next) => {
    if (!hasPermission(req.user, resource, action)) {
      return res.status(403).json({ error: 'Forbidden' });
    }
    next();
  };
}
```

### RBAC Best Practices

- Validate permissions on every request (never trust client-side checks)
- Implement role-based UI rendering (hide unavailable actions)
- Log all authorization decisions for audit
- Regularly review and update role assignments
- Implement "break-glass" emergency access procedures

## Attribute-Based Access Control (ABAC)

### ABAC Concepts

ABAC evaluates access based on attributes of:

- **Subject**: User attributes (role, department, clearance level)
- **Resource**: Resource attributes (classification, owner, type)
- **Action**: Operation being performed (read, write, delete)
- **Environment**: Contextual attributes (time, location, IP address)

### When to Use ABAC

- Complex authorization requirements
- Dynamic access control needs
- Fine-grained permissions required
- Context-dependent access (time, location)
- Regulatory compliance requirements (HIPAA, GDPR)

### ABAC Implementation

```typescript
// ABAC policy structure
interface Policy {
  id: string;
  effect: 'allow' | 'deny';
  subject: AttributeCondition[];
  resource: AttributeCondition[];
  action: string[];
  environment?: AttributeCondition[];
}

interface AttributeCondition {
  attribute: string;
  operator: 'equals' | 'contains' | 'greaterThan' | 'lessThan';
  value: any;
}

// Policy evaluation
function evaluatePolicy(
  policy: Policy,
  subject: Record<string, any>,
  resource: Record<string, any>,
  action: string,
  environment: Record<string, any>
): boolean {
  // Check if action matches
  if (!policy.action.includes(action)) {
    return false;
  }
  
  // Evaluate subject conditions
  const subjectMatch = policy.subject.every(cond =>
    evaluateCondition(cond, subject)
  );
  
  // Evaluate resource conditions
  const resourceMatch = policy.resource.every(cond =>
    evaluateCondition(cond, resource)
  );
  
  // Evaluate environment conditions
  const envMatch = !policy.environment || policy.environment.every(cond =>
    evaluateCondition(cond, environment)
  );
  
  return subjectMatch && resourceMatch && envMatch;
}
```

### ABAC Best Practices

- Start with RBAC, add ABAC for complex cases
- Cache policy evaluation results when appropriate
- Use policy decision points (PDP) for centralized evaluation
- Version and audit policy changes
- Test policies thoroughly before deployment
- Monitor policy evaluation performance

### Combining RBAC and ABAC

**Layered Approach**

- Use RBAC for coarse-grained access control
- Use ABAC for fine-grained, context-dependent decisions
- Evaluate RBAC first (faster), then ABAC if needed

```typescript
function authorize(user, resource, action, context) {
  // First check RBAC (fast)
  if (!hasRole(user, resource, action)) {
    return false;
  }
  
  // Then check ABAC for fine-grained control
  return evaluateABACPolicies(user, resource, action, context);
}
```

## API Security

### API Authentication

**API Key Management**

- Never embed API keys in client-side code
- Rotate API keys regularly
- Use different keys for different environments
- Implement key revocation mechanism
- Rate limit per API key

**Bearer Token Authentication**

- Use OAuth 2.0 access tokens
- Validate token on every request
- Check token expiration
- Verify token signature
- Validate scopes

### API Authorization

**Endpoint Protection**

- Require authentication for all non-public endpoints
- Validate authorization on every request
- Implement resource-level authorization
- Check ownership before allowing modifications

```typescript
// API endpoint with authorization
app.get('/api/documents/:id', authenticate, async (req, res) => {
  const document = await Document.findById(req.params.id);
  
  if (!document) {
    return res.status(404).json({ error: 'Not found' });
  }
  
  // Check ownership or permission
  if (document.ownerId !== req.user.id && !hasPermission(req.user, 'documents', 'read')) {
    return res.status(403).json({ error: 'Forbidden' });
  }
  
  res.json(document);
});
```

### Rate Limiting

**Implement Rate Limiting**

- Limit requests per IP address
- Limit requests per user/API key
- Use sliding window or token bucket algorithms
- Return 429 (Too Many Requests) with Retry-After header

```typescript
// Rate limiting middleware
const rateLimit = require('express-rate-limit');

const limiter = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutes
  max: 100, // Limit each IP to 100 requests per windowMs
  standardHeaders: true,
  legacyHeaders: false,
});

app.use('/api/', limiter);
```

## Offline-First Considerations

### Secure Token Storage

**Mobile Applications**

- iOS: Use Keychain Services
- Android: Use Android Keystore System
- Never store tokens in SharedPreferences or UserDefaults unencrypted

**Web Applications**

- Use IndexedDB with encryption for offline token storage
- Implement token refresh before expiration
- Clear tokens on logout

### Sync Authentication

**Authenticated Sync**

- Include access token in sync requests
- Validate token on server before processing sync
- Implement conflict resolution with user context
- Log all sync operations for audit

### Offline Authorization

**Local Permission Caching**

- Cache user permissions for offline use
- Set expiration on cached permissions
- Re-validate permissions when online
- Implement pessimistic authorization (deny if uncertain)

```typescript
// Offline permission check
async function checkPermissionOffline(user, resource, action) {
  const cachedPermissions = await getCachedPermissions(user.id);
  
  if (!cachedPermissions || isCacheExpired(cachedPermissions)) {
    // If online, fetch fresh permissions
    if (navigator.onLine) {
      return await fetchAndCachePermissions(user.id, resource, action);
    }
    // If offline and cache expired, deny access
    return false;
  }
  
  return cachedPermissions.has(`${resource}:${action}`);
}
```

## Security Headers

### Essential Headers

```typescript
// Security headers middleware
app.use((req, res, next) => {
  // Prevent clickjacking
  res.setHeader('X-Frame-Options', 'DENY');
  
  // Prevent MIME type sniffing
  res.setHeader('X-Content-Type-Options', 'nosniff');
  
  // Enable XSS protection
  res.setHeader('X-XSS-Protection', '1; mode=block');
  
  // Content Security Policy
  res.setHeader('Content-Security-Policy', "default-src 'self'");
  
  // Referrer Policy
  res.setHeader('Referrer-Policy', 'strict-origin-when-cross-origin');
  
  // Permissions Policy
  res.setHeader('Permissions-Policy', 'geolocation=(), microphone=()');
  
  next();
});
```

## Common Vulnerabilities and Mitigations

### Broken Access Control

**Prevention**

- Deny by default
- Validate on server-side (never trust client)
- Implement proper authorization checks
- Use framework-level access control
- Log access control failures

### Insecure Direct Object References (IDOR)

**Prevention**

- Use indirect references (UUIDs instead of sequential IDs)
- Validate ownership before access
- Implement access control checks
- Use authorization middleware

```typescript
// IDOR prevention
app.get('/api/users/:id/profile', authenticate, async (req, res) => {
  // Check if user can access this profile
  if (req.params.id !== req.user.id && !req.user.isAdmin) {
    return res.status(403).json({ error: 'Forbidden' });
  }
  
  const profile = await getUserProfile(req.params.id);
  res.json(profile);
});
```

### Session Fixation

**Prevention**

- Regenerate session ID after authentication
- Use secure session configuration
- Implement session timeout
- Validate session on every request

### Cross-Site Request Forgery (CSRF)

**Prevention**

- Use CSRF tokens for state-changing operations
- Validate Origin and Referer headers
- Use SameSite cookie attribute
- Require re-authentication for sensitive operations

## Monitoring and Logging

### Authentication Events to Log

- Successful logins
- Failed login attempts
- Password changes
- Account lockouts
- Session creation/termination
- Token issuance/refresh/revocation

### Authorization Events to Log

- Access denials
- Permission changes
- Role assignments
- Privilege escalation attempts
- Resource access (especially sensitive resources)

### Log Format

```typescript
// Structured logging
logger.info('Authentication successful', {
  userId: user.id,
  username: user.username,
  ipAddress: req.ip,
  userAgent: req.headers['user-agent'],
  timestamp: new Date().toISOString(),
  sessionId: req.sessionID
});

logger.warn('Authorization failed', {
  userId: user.id,
  resource: req.path,
  action: req.method,
  reason: 'Insufficient permissions',
  timestamp: new Date().toISOString()
});
```

## Testing

### Authentication Testing

- Test with valid credentials
- Test with invalid credentials
- Test with expired tokens
- Test with revoked tokens
- Test with tampered tokens
- Test session timeout
- Test concurrent sessions

### Authorization Testing

- Test with different roles
- Test horizontal privilege escalation
- Test vertical privilege escalation
- Test IDOR vulnerabilities
- Test with missing authentication
- Test with expired permissions

### Security Testing Tools

- OWASP ZAP for automated security testing
- Burp Suite for manual testing
- JWT.io for token inspection
- Postman for API testing

## References

- RFC 9700: OAuth 2.0 Security Best Current Practice
- RFC 6749: OAuth 2.0 Authorization Framework
- RFC 7636: Proof Key for Code Exchange (PKCE)
- OWASP Authentication Cheat Sheet
- OWASP Authorization Cheat Sheet
- NIST SP 800-63B: Digital Identity Guidelines

## Last Updated

November 2024
