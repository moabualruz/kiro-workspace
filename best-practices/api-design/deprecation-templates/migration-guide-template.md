# Migration Guide Template: API v1 to v2

## Overview

This guide will help you migrate your integration from API v1 to API v2. The migration typically takes 1-2 hours for most integrations.

**Deadline:** June 1, 2025  
**Support:** [api-support@example.com](mailto:api-support@example.com)

---

## Table of Contents

1. [Quick Start](#quick-start)
2. [Endpoint Changes](#endpoint-changes)
3. [Request Format Changes](#request-format-changes)
4. [Response Format Changes](#response-format-changes)
5. [Authentication Changes](#authentication-changes)
6. [Error Handling Changes](#error-handling-changes)
7. [Code Examples](#code-examples)
8. [Testing](#testing)
9. [Troubleshooting](#troubleshooting)

---

## Quick Start

### Step 1: Update Endpoint URLs

Change all API endpoints from `/api/v1/` to `/api/v2/`:

```diff
- https://api.example.com/api/v1/users
+ https://api.example.com/api/v2/users
```

### Step 2: Update Headers

Add the `Accept-Version` header to all requests:

```
Accept-Version: 2
```

### Step 3: Handle New Response Format

Responses are now wrapped in a `data` field with metadata:

```diff
- { \"id\": 1, \"name\": \"John\" }
+ { \"data\": { \"id\": 1, \"name\": \"John\" }, \"meta\": { ... } }
```

### Step 4: Test and Deploy

Test your changes thoroughly before deploying to production.

---

## Endpoint Changes

### List Users

**v1:**

```
GET /api/v1/users
```

**v2:**

```
GET /api/v2/users?page=0&size=20
```

**Changes:**

- Pagination is now required (page, size parameters)
- Response is wrapped in `data` field

### Get User

**v1:**

```
GET /api/v1/users/{id}
```

**v2:**

```
GET /api/v2/users/{id}
```

**Changes:**

- Endpoint path is the same
- Response format changed

### Create User

**v1:**

```
POST /api/v1/users
```

**v2:**

```
POST /api/v2/users
```

**Changes:**

- Endpoint path is the same
- Request/response format changed

### Update User

**v1:**

```
PUT /api/v1/users/{id}
```

**v2:**

```
PATCH /api/v2/users/{id}
```

**Changes:**

- Method changed from PUT to PATCH
- PATCH only updates provided fields (PUT replaces entire resource)

### Delete User

**v1:**

```
DELETE /api/v1/users/{id}
```

**v2:**

```
DELETE /api/v2/users/{id}
```

**Changes:**

- No changes to endpoint

---

## Request Format Changes

### Headers

**v1:**

```
Authorization: Bearer YOUR_API_KEY
Content-Type: application/json
```

**v2:**

```
Authorization: Bearer YOUR_API_KEY
Accept-Version: 2
Content-Type: application/json
```

### Request Body

**v1 - Create User:**

```json
{
  \"name\": \"John Doe\",
  \"email\": \"john@example.com\"
}
```

**v2 - Create User:**

```json
{
  \"name\": \"John Doe\",
  \"email\": \"john@example.com\",
  \"phone\": \"+1-555-0123\"
}
```

**Changes:**

- New optional fields available (phone, etc.)
- All fields are optional

### Query Parameters

**v1 - List Users:**

```
GET /api/v1/users
```

**v2 - List Users:**

```
GET /api/v2/users?page=0&size=20&sort=name:asc&filter=status:active
```

**Changes:**

- Pagination parameters required: `page`, `size`
- New optional parameters: `sort`, `filter`

---

## Response Format Changes

### List Users

**v1:**

```json
[\n  {\n    \"id\": 1,\n    \"name\": \"John Doe\",\n    \"email\": \"john@example.com\"\n  }\n]\n```\n\n**v2:**\n```json\n{\n  \"data\": [\n    {\n      \"id\": 1,\n      \"name\": \"John Doe\",\n      \"email\": \"john@example.com\",\n      \"phone\": \"+1-555-0123\",\n      \"createdAt\": \"2024-01-15T10:30:00Z\",\n      \"updatedAt\": \"2025-01-15T14:22:00Z\"\n    }\n  ],\n  \"meta\": {\n    \"page\": 0,\n    \"size\": 20,\n    \"total\": 100,\n    \"version\": \"2.0.0\",\n    \"timestamp\": \"2025-01-15T14:22:00Z\"\n  }\n}\n```\n\n**Changes:**\n- Response wrapped in `data` field\n- Added `meta` field with pagination info\n- New fields: `phone`, `createdAt`, `updatedAt`\n\n### Get User\n\n**v1:**\n```json\n{\n  \"id\": 1,\n  \"name\": \"John Doe\",\n  \"email\": \"john@example.com\"\n}\n```\n\n**v2:**\n```json\n{\n  \"data\": {\n    \"id\": 1,\n    \"name\": \"John Doe\",\n    \"email\": \"john@example.com\",\n    \"phone\": \"+1-555-0123\",\n    \"createdAt\": \"2024-01-15T10:30:00Z\",\n    \"updatedAt\": \"2025-01-15T14:22:00Z\",\n    \"status\": \"active\"\n  },\n  \"meta\": {\n    \"version\": \"2.0.0\",\n    \"timestamp\": \"2025-01-15T14:22:00Z\"\n  }\n}\n```\n\n**Changes:**\n- Response wrapped in `data` field\n- Added `meta` field\n- New fields: `phone`, `createdAt`, `updatedAt`, `status`\n\n---\n\n## Authentication Changes\n\n### API Key Authentication\n\n**v1:**\n```\nAuthorization: Bearer YOUR_API_KEY\n```\n\n**v2:**\n```\nAuthorization: Bearer YOUR_API_KEY\n```\n\n**Status:** Still supported ✅\n\n### OAuth2 Authentication\n\n**v1:** Not supported\n\n**v2:**\n```\nAuthorization: Bearer YOUR_OAUTH_TOKEN\n```\n\n**Status:** Now supported ✅\n\n---\n\n## Error Handling Changes\n\n### Error Response Format\n\n**v1:**\n```json\n{\n  \"error\": \"User not found\"\n}\n```\n\n**v2:**\n```json\n{\n  \"error\": {\n    \"code\": \"USER_NOT_FOUND\",\n    \"message\": \"User with ID 999 not found\",\n    \"details\": {\n      \"userId\": 999\n    },\n    \"timestamp\": \"2025-01-15T14:22:00Z\",\n    \"requestId\": \"req-12345\"\n  }\n}\n```\n\n**Changes:**\n- Error is now an object (not a string)\n- Includes error code, message, and details\n- Includes timestamp and request ID\n\n### HTTP Status Codes\n\n| Scenario | v1 | v2 | Change |\n|----------|----|----|--------|\n| Success | 200 | 200 | No change |\n| Created | 201 | 201 | No change |\n| Bad Request | 400 | 400 | No change |\n| Unauthorized | 401 | 401 | No change |\n| Not Found | 404 | 404 | No change |\n| Conflict | 409 | 409 | No change |\n| Rate Limited | 429 | 429 | New in v2 |\n| Server Error | 500 | 500 | No change |\n\n---\n\n## Code Examples\n\n### JavaScript/Node.js\n\n**v1:**\n```javascript\nconst response = await fetch('https://api.example.com/api/v1/users', {\n  headers: {\n    'Authorization': 'Bearer YOUR_API_KEY'\n  }\n});\nconst users = await response.json();\nconsole.log(users[0].name);\n```\n\n**v2:**\n```javascript\nconst response = await fetch('https://api.example.com/api/v2/users?page=0&size=20', {\n  headers: {\n    'Authorization': 'Bearer YOUR_API_KEY',\n    'Accept-Version': '2'\n  }\n});\nconst result = await response.json();\nconst users = result.data;\nconsole.log(users[0].name);\n```\n\n### Python\n\n**v1:**\n```python\nimport requests\n\nresponse = requests.get(\n    'https://api.example.com/api/v1/users',\n    headers={'Authorization': 'Bearer YOUR_API_KEY'}\n)\nusers = response.json()\nprint(users[0]['name'])\n```\n\n**v2:**\n```python\nimport requests\n\nresponse = requests.get(\n    'https://api.example.com/api/v2/users',\n    params={'page': 0, 'size': 20},\n    headers={\n        'Authorization': 'Bearer YOUR_API_KEY',\n        'Accept-Version': '2'\n    }\n)\nresult = response.json()\nusers = result['data']\nprint(users[0]['name'])\n```\n\n### Kotlin\n\n**v1:**\n```kotlin\nval client = HttpClient()\nval response = client.get(\"https://api.example.com/api/v1/users\") {\n    header(\"Authorization\", \"Bearer YOUR_API_KEY\")\n}\nval users = response.body<List<User>>()\nprintln(users[0].name)\n```\n\n**v2:**\n```kotlin\nval client = HttpClient()\nval response = client.get(\"https://api.example.com/api/v2/users\") {\n    parameter(\"page\", 0)\n    parameter(\"size\", 20)\n    header(\"Authorization\", \"Bearer YOUR_API_KEY\")\n    header(\"Accept-Version\", \"2\")\n}\nval result = response.body<ApiResponse<List<User>>>()\nval users = result.data\nprintln(users[0].name)\n```\n\n---\n\n## Testing\n\n### Test Checklist\n\n- [ ] Update all API endpoint URLs\n- [ ] Add `Accept-Version: 2` header\n- [ ] Handle new response format (data wrapper)\n- [ ] Handle new error format\n- [ ] Test pagination\n- [ ] Test error scenarios\n- [ ] Test with real data\n- [ ] Verify all functionality works\n- [ ] Load test if applicable\n- [ ] Test in staging environment\n\n### Test Cases\n\n**Test 1: List Users**\n```\nGET /api/v2/users?page=0&size=20\nExpected: 200 OK with paginated results\n```\n\n**Test 2: Get User**\n```\nGET /api/v2/users/1\nExpected: 200 OK with user data\n```\n\n**Test 3: Create User**\n```\nPOST /api/v2/users\nBody: {\"name\": \"Jane\", \"email\": \"jane@example.com\"}\nExpected: 201 Created with new user data\n```\n\n**Test 4: Update User**\n```\nPATCH /api/v2/users/1\nBody: {\"phone\": \"+1-555-0123\"}\nExpected: 200 OK with updated user data\n```\n\n**Test 5: Delete User**\n```\nDELETE /api/v2/users/1\nExpected: 204 No Content\n```\n\n**Test 6: Error Handling**\n```\nGET /api/v2/users/999\nExpected: 404 Not Found with error details\n```\n\n---\n\n## Troubleshooting\n\n### Issue: 404 Not Found\n\n**Cause:** Endpoint URL not updated\n\n**Solution:** Verify you're using `/api/v2/` not `/api/v1/`\n\n### Issue: 400 Bad Request\n\n**Cause:** Missing required parameters or invalid format\n\n**Solution:** Check pagination parameters (page, size) are provided\n\n### Issue: Response parsing fails\n\n**Cause:** Not handling new response format\n\n**Solution:** Access data via `response.data` instead of directly\n\n### Issue: 401 Unauthorized\n\n**Cause:** Invalid or missing authentication\n\n**Solution:** Verify your API key/token is correct\n\n### Issue: 429 Too Many Requests\n\n**Cause:** Rate limit exceeded\n\n**Solution:** Implement exponential backoff and retry logic\n\n---\n\n## Support\n\nIf you encounter any issues during migration:\n\n- **Email:** [api-support@example.com](mailto:api-support@example.com)\n- **Slack:** [Join our community](https://slack.example.com)\n- **GitHub:** [Report issues](https://github.com/example/api/issues)\n- **Office Hours:** Every Tuesday at 2 PM UTC\n\n---\n\n## Summary\n\nMigration from v1 to v2 involves:\n\n1. ✅ Updating endpoint URLs\n2. ✅ Adding `Accept-Version: 2` header\n3. ✅ Handling new response format\n4. ✅ Handling new error format\n5. ✅ Testing thoroughly\n6. ✅ Deploying before June 1, 2025\n\nFor detailed information, see the [API Documentation](https://docs.example.com/api).\n"
