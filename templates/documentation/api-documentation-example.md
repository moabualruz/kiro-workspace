# User Management API Documentation

## Overview

The User Management API provides endpoints for creating, reading, updating, and deleting user accounts. It supports user authentication, profile management, and role-based access control.

**Base URL**: `https://api.example.com/v1`

**API Version**: `1.0.0`

**Status**: Stable

### Key Features

- User account creation and management
- JWT-based authentication
- Role-based access control (RBAC)
- Profile customization
- Account deactivation and deletion

## Table of Contents

1. [Authentication](#authentication)
2. [Endpoints](#endpoints)
3. [Error Handling](#error-handling)
4. [Rate Limiting](#rate-limiting)
5. [Examples](#examples)
6. [Troubleshooting](#troubleshooting)

## Authentication

### Overview

The User Management API uses JWT (JSON Web Tokens) for authentication. All requests must include a valid JWT token in the Authorization header.

### Supported Methods

- **JWT Bearer Token**: Include token in Authorization header
- **API Key**: Include API key in X-API-Key header (for service-to-service communication)

### Getting Started

1. **Create an account** at https://example.com/signup
2. **Generate an API key** in your account settings
3. **Exchange API key for JWT token** using the `/auth/login` endpoint
4. **Include JWT token** in all subsequent requests

**Example**:

```bash
# Get JWT token
curl -X POST https://api.example.com/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "user@example.com",
    "password": "your-password"
  }'

# Use token in subsequent requests
curl -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIs..." \
  https://api.example.com/v1/users/me
```

## Endpoints

### Get Current User

**Description**: Retrieve the profile of the currently authenticated user

**HTTP Method**: `GET`

**URL**: `https://api.example.com/v1/users/me`

**Authentication**: Required (JWT Bearer Token)

#### Request

**Headers**:

```
Content-Type: application/json
Authorization: Bearer eyJhbGciOiJIUzI1NiIs...
```

**Parameters**: None

#### Response

**Status Code**: `200 OK`

**Response Body**:

```json
{
  "success": true,
  "data": {
    "id": "usr_123456",
    "email": "user@example.com",
    "firstName": "John",
    "lastName": "Doe",
    "role": "user",
    "createdAt": "2024-01-15T10:30:00Z",
    "updatedAt": "2024-11-29T14:22:00Z"
  }
}
```

**Response Fields**:

| Field | Type | Description |
|-------|------|-------------|
| success | boolean | Whether the request was successful |
| data | object | User profile object |
| data.id | string | Unique user identifier |
| data.email | string | User email address |
| data.firstName | string | User's first name |
| data.lastName | string | User's last name |
| data.role | string | User's role (user, admin, moderator) |
| data.createdAt | string | ISO 8601 timestamp of account creation |
| data.updatedAt | string | ISO 8601 timestamp of last update |

#### Example

**Request**:

```bash
curl -X GET https://api.example.com/v1/users/me \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIs..."
```

**Response**:

```json
{
  "success": true,
  "data": {
    "id": "usr_123456",
    "email": "john.doe@example.com",
    "firstName": "John",
    "lastName": "Doe",
    "role": "user",
    "createdAt": "2024-01-15T10:30:00Z",
    "updatedAt": "2024-11-29T14:22:00Z"
  }
}
```

### Create User

**Description**: Create a new user account

**HTTP Method**: `POST`

**URL**: `https://api.example.com/v1/users`

**Authentication**: Not required (public endpoint)

#### Request

**Headers**:

```
Content-Type: application/json
```

**Parameters**:

| Name | Type | Required | Description |
|------|------|----------|-------------|
| email | string | Yes | User email address (must be unique) |
| password | string | Yes | User password (minimum 8 characters) |
| firstName | string | Yes | User's first name |
| lastName | string | Yes | User's last name |

**Request Body**:

```json
{
  "email": "newuser@example.com",
  "password": "SecurePassword123!",
  "firstName": "Jane",
  "lastName": "Smith"
}
```

#### Response

**Status Code**: `201 Created`

**Response Body**:

```json
{
  "success": true,
  "data": {
    "id": "usr_789012",
    "email": "newuser@example.com",
    "firstName": "Jane",
    "lastName": "Smith",
    "role": "user",
    "createdAt": "2024-11-29T15:00:00Z",
    "updatedAt": "2024-11-29T15:00:00Z"
  }
}
```

#### Example

**Request**:

```bash
curl -X POST https://api.example.com/v1/users \
  -H "Content-Type: application/json" \
  -d '{
    "email": "jane.smith@example.com",
    "password": "SecurePassword123!",
    "firstName": "Jane",
    "lastName": "Smith"
  }'
```

**Response**:

```json
{
  "success": true,
  "data": {
    "id": "usr_789012",
    "email": "jane.smith@example.com",
    "firstName": "Jane",
    "lastName": "Smith",
    "role": "user",
    "createdAt": "2024-11-29T15:00:00Z",
    "updatedAt": "2024-11-29T15:00:00Z"
  }
}
```

### Update User Profile

**Description**: Update the current user's profile information

**HTTP Method**: `PUT`

**URL**: `https://api.example.com/v1/users/me`

**Authentication**: Required (JWT Bearer Token)

#### Request

**Headers**:

```
Content-Type: application/json
Authorization: Bearer eyJhbGciOiJIUzI1NiIs...
```

**Parameters**:

| Name | Type | Required | Description |
|------|------|----------|-------------|
| firstName | string | No | User's first name |
| lastName | string | No | User's last name |

**Request Body**:

```json
{
  "firstName": "Jonathan",
  "lastName": "Doe-Smith"
}
```

#### Response

**Status Code**: `200 OK`

**Response Body**:

```json
{
  "success": true,
  "data": {
    "id": "usr_123456",
    "email": "user@example.com",
    "firstName": "Jonathan",
    "lastName": "Doe-Smith",
    "role": "user",
    "createdAt": "2024-01-15T10:30:00Z",
    "updatedAt": "2024-11-29T15:05:00Z"
  }
}
```

#### Example

**Request**:

```bash
curl -X PUT https://api.example.com/v1/users/me \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIs..." \
  -d '{
    "firstName": "Jonathan",
    "lastName": "Doe-Smith"
  }'
```

**Response**:

```json
{
  "success": true,
  "data": {
    "id": "usr_123456",
    "email": "user@example.com",
    "firstName": "Jonathan",
    "lastName": "Doe-Smith",
    "role": "user",
    "createdAt": "2024-01-15T10:30:00Z",
    "updatedAt": "2024-11-29T15:05:00Z"
  }
}
```

## Error Handling

### Error Response Format

All errors follow this format:

```json
{
  "success": false,
  "error": {
    "code": "INVALID_REQUEST",
    "message": "Invalid request parameters",
    "details": "Email is required"
  }
}
```

### Common Error Codes

| Code | HTTP Status | Description | Solution |
|------|-------------|-------------|----------|
| `INVALID_REQUEST` | 400 | Invalid request parameters | Check request body and parameters |
| `UNAUTHORIZED` | 401 | Missing or invalid authentication token | Provide valid JWT token |
| `FORBIDDEN` | 403 | Insufficient permissions for this action | Check user role and permissions |
| `NOT_FOUND` | 404 | Resource not found | Verify resource ID is correct |
| `CONFLICT` | 409 | Resource already exists (e.g., duplicate email) | Use different email or update existing resource |
| `RATE_LIMITED` | 429 | Too many requests | Wait before making new requests |
| `SERVER_ERROR` | 500 | Internal server error | Retry later or contact support |

### Error Handling Best Practices

1. **Always check the response status code** before processing the response body
2. **Implement exponential backoff** for rate limit errors (429)
3. **Log error details** for debugging and monitoring
4. **Provide user-friendly error messages** based on error codes
5. **Retry transient errors** (5xx status codes) with backoff

## Rate Limiting

### Overview

The User Management API implements rate limiting to ensure fair usage and system stability. Rate limits are applied per user and per API key.

### Rate Limit Headers

All responses include rate limit information:

```
X-RateLimit-Limit: 1000
X-RateLimit-Remaining: 999
X-RateLimit-Reset: 1701270000
```

### Limits

| Endpoint | Limit | Window |
|----------|-------|--------|
| GET /users/me | 1000 requests | 1 hour |
| POST /users | 100 requests | 1 hour |
| PUT /users/me | 500 requests | 1 hour |
| DELETE /users/me | 10 requests | 1 hour |

### Handling Rate Limits

When you receive a 429 (Too Many Requests) response:

1. **Check the `X-RateLimit-Reset` header** for when the limit resets (Unix timestamp)
2. **Wait until the reset time** before making new requests
3. **Implement exponential backoff** to avoid overwhelming the API
4. **Consider caching responses** to reduce API calls

**Example**:

```bash
# Check rate limit headers
curl -i https://api.example.com/v1/users/me \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIs..."

# Response includes:
# X-RateLimit-Limit: 1000
# X-RateLimit-Remaining: 999
# X-RateLimit-Reset: 1701270000
```

## Examples

### Example 1: User Registration and Login

Complete workflow for registering a new user and obtaining a JWT token.

**Code** (JavaScript):

```javascript
// Step 1: Register new user
const registerResponse = await fetch('https://api.example.com/v1/users', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    email: 'newuser@example.com',
    password: 'SecurePassword123!',
    firstName: 'Jane',
    lastName: 'Smith'
  })
});

const newUser = await registerResponse.json();
console.log('User created:', newUser.data.id);

// Step 2: Login to get JWT token
const loginResponse = await fetch('https://api.example.com/v1/auth/login', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    email: 'newuser@example.com',
    password: 'SecurePassword123!'
  })
});

const { token } = await loginResponse.json();
console.log('JWT token obtained');

// Step 3: Use token to access protected endpoints
const userResponse = await fetch('https://api.example.com/v1/users/me', {
  headers: { 'Authorization': `Bearer ${token}` }
});

const currentUser = await userResponse.json();
console.log('Current user:', currentUser.data);
```

**Output**:

```
User created: usr_789012
JWT token obtained
Current user: {
  id: 'usr_789012',
  email: 'newuser@example.com',
  firstName: 'Jane',
  lastName: 'Smith',
  role: 'user',
  createdAt: '2024-11-29T15:00:00Z',
  updatedAt: '2024-11-29T15:00:00Z'
}
```

### Example 2: Error Handling with Retry Logic

Implement robust error handling with exponential backoff.

**Code** (Python):

```python
import requests
import time
from typing import Optional, Dict, Any

def call_api_with_retry(
    url: str,
    method: str = 'GET',
    headers: Optional[Dict] = None,
    data: Optional[Dict] = None,
    max_retries: int = 3
) -> Dict[str, Any]:
    """Call API with exponential backoff retry logic."""
    
    for attempt in range(max_retries):
        try:
            response = requests.request(
                method=method,
                url=url,
                headers=headers,
                json=data,
                timeout=10
            )
            
            # Check for rate limiting
            if response.status_code == 429:
                reset_time = int(response.headers.get('X-RateLimit-Reset', 0))
                wait_time = max(reset_time - time.time(), 1)
                print(f"Rate limited. Waiting {wait_time} seconds...")
                time.sleep(wait_time)
                continue
            
            # Check for server errors (retry)
            if response.status_code >= 500:
                wait_time = 2 ** attempt
                print(f"Server error. Retrying in {wait_time} seconds...")
                time.sleep(wait_time)
                continue
            
            # Success or client error (don't retry)
            return response.json()
            
        except requests.RequestException as e:
            if attempt < max_retries - 1:
                wait_time = 2 ** attempt
                print(f"Request failed: {e}. Retrying in {wait_time} seconds...")
                time.sleep(wait_time)
            else:
                raise

# Usage
headers = {'Authorization': 'Bearer eyJhbGciOiJIUzI1NiIs...'}
result = call_api_with_retry(
    'https://api.example.com/v1/users/me',
    headers=headers
)
print(result)
```

**Output**:

```
{
  'success': True,
  'data': {
    'id': 'usr_123456',
    'email': 'user@example.com',
    'firstName': 'John',
    'lastName': 'Doe',
    'role': 'user',
    'createdAt': '2024-01-15T10:30:00Z',
    'updatedAt': '2024-11-29T14:22:00Z'
  }
}
```

## Troubleshooting

### Common Issues

#### Issue: 401 Unauthorized Error

**Symptoms**: Receiving "401 Unauthorized" response when making authenticated requests

**Cause**: Missing, invalid, or expired JWT token

**Solution**:

1. Verify token is included in Authorization header
2. Check token format: `Authorization: Bearer <token>`
3. Verify token hasn't expired (check token expiration time)
4. Obtain a new token by logging in again
5. Ensure token is for the correct API version

**Example**:

```bash
# Wrong: Missing Bearer prefix
curl -H "Authorization: eyJhbGciOiJIUzI1NiIs..." \
  https://api.example.com/v1/users/me

# Correct: Include Bearer prefix
curl -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIs..." \
  https://api.example.com/v1/users/me
```

#### Issue: 409 Conflict - Email Already Exists

**Symptoms**: Receiving "409 Conflict" error when creating a new user

**Cause**: Email address is already registered in the system

**Solution**:

1. Use a different email address
2. If you forgot your password, use the password reset feature
3. If you need to update an existing account, use the update endpoint
4. Contact support if you believe this is an error

### Getting Help

If you encounter issues not covered here:

1. **Check the FAQ** at https://example.com/docs/faq
2. **Search existing issues** at https://github.com/example/api/issues
3. **Create a new issue** with:
   - Clear description of the problem
   - Steps to reproduce
   - Expected vs actual behavior
   - Your environment (OS, language, version, etc.)
4. **Contact support** at support@example.com

## Additional Resources

- [API Changelog](https://example.com/docs/changelog)
- [JavaScript SDK](https://github.com/example/js-sdk)
- [Community Forum](https://community.example.com)
- [Status Page](https://status.example.com)

---

**Last Updated**: 2024-11-29

**Version**: 1.0.0

**Maintained By**: Example API Team
