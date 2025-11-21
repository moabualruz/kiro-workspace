# Enterprise Boilerplates — API Reference

## Overview

This document provides comprehensive API reference for Enterprise Boilerplate generation endpoints and document management endpoints.

## Table of Contents

1. [Authentication](#authentication)
2. [Boilerplate Generation API](#boilerplate-generation-api)
3. [Document Management API](#document-management-api)
4. [Error Codes](#error-codes)
5. [Examples](#examples)

## Authentication

All API endpoints require authentication using Bearer tokens.

### Authentication Header

```
Authorization: Bearer <token>
```

### Token Format

JWT token with claims:

```json
{
  "sub": "user-id",
  "email": "user@example.com",
  "roles": ["admin", "user"],
  "iat": 1234567890,
  "exp": 1234571490
}
```

### Obtaining a Token

**Request**:

```bash
POST /auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "password"
}
```

**Response**:

```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expiresIn": 3600,
  "user": {
    "id": "user-123",
    "email": "user@example.com",
    "name": "John Doe"
  }
}
```

## Boilerplate Generation API

### List Available Boilerplates

**Endpoint**:

```
GET /api/v1/boilerplates
```

**Description**: List all available enterprise boilerplates

**Authentication**: Required

**Query Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| language | string | Filter by language (java, typescript, python, rust, go) |
| framework | string | Filter by framework (spring-boot, nestjs, fastapi, axum, gin) |
| limit | integer | Number of results (default: 20, max: 100) |
| offset | integer | Pagination offset (default: 0) |

**Response**:

```json
{
  "data": [
    {
      "id": "spring-boot-enterprise",
      "name": "Spring Boot Enterprise",
      "description": "Enterprise-grade Spring Boot boilerplate",
      "version": "1.0.0",
      "language": "java",
      "framework": "spring-boot",
      "features": [
        "authentication",
        "authorization",
        "audit-logging",
        "metrics",
        "tracing"
      ],
      "documentationUrl": "https://docs.example.com/spring-boot"
    }
  ],
  "total": 5,
  "limit": 20,
  "offset": 0
}
```

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `403 Forbidden`: Insufficient permissions

### Get Boilerplate Details

**Endpoint**:

```
GET /api/v1/boilerplates/{boilerplateId}
```

**Description**: Get detailed information about a specific boilerplate

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| boilerplateId | string | Boilerplate ID (e.g., spring-boot-enterprise) |

**Response**:

```json
{
  "id": "spring-boot-enterprise",
  "name": "Spring Boot Enterprise",
  "description": "Enterprise-grade Spring Boot boilerplate",
  "version": "1.0.0",
  "language": "java",
  "framework": "spring-boot",
  "technologyStack": {
    "language": "Java",
    "version": "21",
    "framework": "Spring Boot",
    "frameworkVersion": "3.2.0",
    "buildTool": "Maven",
    "database": "PostgreSQL"
  },
  "features": [
    {
      "id": "authentication",
      "name": "Authentication",
      "description": "JWT-based authentication",
      "enabled": true,
      "configurable": true
    }
  ],
  "documentationUrl": "https://docs.example.com/spring-boot",
  "exampleProjectUrl": "https://github.com/example/spring-boot-example"
}
```

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Boilerplate not found

### Generate Project

**Endpoint**:

```
POST /api/v1/projects/generate
```

**Description**: Generate a new project from a boilerplate

**Authentication**: Required

**Request Body**:

```json
{
  "projectName": "my-api",
  "boilerplateId": "spring-boot-enterprise",
  "features": {
    "authentication": {
      "type": "JWT",
      "tokenExpiration": 3600
    },
    "authorization": {
      "type": "RBAC"
    },
    "auditLogging": {
      "enabled": true,
      "retention": 90
    },
    "metrics": {
      "enabled": true,
      "provider": "PROMETHEUS"
    },
    "tracing": {
      "enabled": true,
      "provider": "OPENTELEMETRY"
    },
    "multiTenancy": {
      "enabled": false
    }
  },
  "description": "My API project"
}
```

**Response**:

```json
{
  "projectId": "proj-123",
  "projectName": "my-api",
  "boilerplateId": "spring-boot-enterprise",
  "status": "GENERATING",
  "createdAt": "2024-11-21T10:30:00Z",
  "estimatedCompletionTime": "2024-11-21T10:31:00Z",
  "downloadUrl": null
}
```

**Status Codes**:

- `202 Accepted`: Generation started
- `400 Bad Request`: Invalid request
- `401 Unauthorized`: Missing or invalid token
- `409 Conflict`: Project name already exists

### Get Generation Status

**Endpoint**:

```
GET /api/v1/projects/{projectId}/generation-status
```

**Description**: Get the status of a project generation

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |

**Response**:

```json
{
  "projectId": "proj-123",
  "status": "COMPLETED",
  "progress": 100,
  "startedAt": "2024-11-21T10:30:00Z",
  "completedAt": "2024-11-21T10:31:00Z",
  "downloadUrl": "https://api.example.com/api/v1/projects/proj-123/download",
  "errors": []
}
```

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Project not found

### Download Generated Project

**Endpoint**:

```
GET /api/v1/projects/{projectId}/download
```

**Description**: Download the generated project as ZIP file

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |

**Response**: ZIP file containing generated project

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Project not found
- `409 Conflict`: Generation not completed

## Document Management API

### Upload Document

**Endpoint**:

```
POST /api/v1/projects/{projectId}/documents
```

**Description**: Upload a business document to a project

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |

**Request Body** (multipart/form-data):

| Field | Type | Description |
|-------|------|-------------|
| file | file | Document file |
| type | string | Document type (requirement, diagram, specification, sample, pattern) |
| description | string | Optional description |

**Response**:

```json
{
  "documentId": "doc-123",
  "projectId": "proj-123",
  "name": "requirements.md",
  "type": "requirement",
  "mimeType": "text/markdown",
  "size": 5120,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "uploadedBy": "user-123",
  "description": "Project requirements"
}
```

**Status Codes**:

- `201 Created`: Document uploaded
- `400 Bad Request`: Invalid file or type
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Project not found
- `413 Payload Too Large`: File exceeds size limit

### List Documents

**Endpoint**:

```
GET /api/v1/projects/{projectId}/documents
```

**Description**: List all documents in a project

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |

**Query Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| type | string | Filter by type |
| limit | integer | Number of results (default: 20) |
| offset | integer | Pagination offset (default: 0) |

**Response**:

```json
{
  "data": [
    {
      "documentId": "doc-123",
      "name": "requirements.md",
      "type": "requirement",
      "size": 5120,
      "uploadedAt": "2024-11-21T10:30:00Z",
      "uploadedBy": "user-123"
    }
  ],
  "total": 1,
  "limit": 20,
  "offset": 0
}
```

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Project not found

### Get Document

**Endpoint**:

```
GET /api/v1/projects/{projectId}/documents/{documentId}
```

**Description**: Get document metadata

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |
| documentId | string | Document ID |

**Response**:

```json
{
  "documentId": "doc-123",
  "projectId": "proj-123",
  "name": "requirements.md",
  "type": "requirement",
  "mimeType": "text/markdown",
  "size": 5120,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "uploadedBy": "user-123",
  "description": "Project requirements",
  "checksum": "abc123def456"
}
```

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Document not found

### Download Document

**Endpoint**:

```
GET /api/v1/projects/{projectId}/documents/{documentId}/download
```

**Description**: Download document file

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |
| documentId | string | Document ID |

**Response**: Document file

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Document not found

### Update Document

**Endpoint**:

```
PUT /api/v1/projects/{projectId}/documents/{documentId}
```

**Description**: Update document metadata or replace file

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |
| documentId | string | Document ID |

**Request Body** (multipart/form-data):

| Field | Type | Description |
|-------|------|-------------|
| file | file | New document file (optional) |
| description | string | Updated description (optional) |

**Response**:

```json
{
  "documentId": "doc-123",
  "name": "requirements.md",
  "type": "requirement",
  "size": 5120,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "updatedAt": "2024-11-21T11:00:00Z",
  "description": "Updated requirements"
}
```

**Status Codes**:

- `200 OK`: Success
- `400 Bad Request`: Invalid request
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Document not found

### Delete Document

**Endpoint**:

```
DELETE /api/v1/projects/{projectId}/documents/{documentId}
```

**Description**: Delete a document

**Authentication**: Required

**Path Parameters**:

| Parameter | Type | Description |
|-----------|------|-------------|
| projectId | string | Project ID |
| documentId | string | Document ID |

**Response**:

```json
{
  "success": true,
  "message": "Document deleted successfully"
}
```

**Status Codes**:

- `200 OK`: Success
- `401 Unauthorized`: Missing or invalid token
- `404 Not Found`: Document not found

## Error Codes

### HTTP Status Codes

| Code | Meaning | Description |
|------|---------|-------------|
| 200 | OK | Request successful |
| 201 | Created | Resource created |
| 202 | Accepted | Request accepted for processing |
| 400 | Bad Request | Invalid request parameters |
| 401 | Unauthorized | Missing or invalid authentication |
| 403 | Forbidden | Insufficient permissions |
| 404 | Not Found | Resource not found |
| 409 | Conflict | Resource conflict (e.g., duplicate name) |
| 413 | Payload Too Large | File exceeds size limit |
| 500 | Internal Server Error | Server error |
| 503 | Service Unavailable | Service temporarily unavailable |

### Error Response Format

```json
{
  "error": {
    "code": "INVALID_REQUEST",
    "message": "Invalid request parameters",
    "details": {
      "field": "projectName",
      "reason": "Project name must be 3-50 characters"
    }
  }
}
```

### Common Error Codes

| Code | HTTP Status | Description |
|------|-------------|-------------|
| INVALID_REQUEST | 400 | Invalid request parameters |
| INVALID_PROJECT_NAME | 400 | Project name doesn't meet requirements |
| INVALID_FILE_FORMAT | 400 | File format not supported |
| FILE_TOO_LARGE | 413 | File exceeds size limit |
| UNAUTHORIZED | 401 | Missing or invalid authentication |
| FORBIDDEN | 403 | Insufficient permissions |
| NOT_FOUND | 404 | Resource not found |
| DUPLICATE_PROJECT | 409 | Project name already exists |
| GENERATION_FAILED | 500 | Project generation failed |
| INTERNAL_ERROR | 500 | Internal server error |

## Examples

### Example 1: Generate Spring Boot Project

**Request**:

```bash
curl -X POST https://api.example.com/api/v1/projects/generate \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{
    "projectName": "my-api",
    "boilerplateId": "spring-boot-enterprise",
    "features": {
      "authentication": {
        "type": "JWT"
      },
      "authorization": {
        "type": "RBAC"
      },
      "auditLogging": {
        "enabled": true
      },
      "metrics": {
        "enabled": true
      }
    }
  }'
```

**Response**:

```json
{
  "projectId": "proj-123",
  "projectName": "my-api",
  "status": "GENERATING",
  "createdAt": "2024-11-21T10:30:00Z"
}
```

### Example 2: Upload Document

**Request**:

```bash
curl -X POST https://api.example.com/api/v1/projects/proj-123/documents \
  -H "Authorization: Bearer <token>" \
  -F "file=@requirements.md" \
  -F "type=requirement" \
  -F "description=Project requirements"
```

**Response**:

```json
{
  "documentId": "doc-123",
  "name": "requirements.md",
  "type": "requirement",
  "size": 5120,
  "uploadedAt": "2024-11-21T10:30:00Z"
}
```

### Example 3: List Documents

**Request**:

```bash
curl -X GET https://api.example.com/api/v1/projects/proj-123/documents \
  -H "Authorization: Bearer <token>"
```

**Response**:

```json
{
  "data": [
    {
      "documentId": "doc-123",
      "name": "requirements.md",
      "type": "requirement",
      "size": 5120,
      "uploadedAt": "2024-11-21T10:30:00Z"
    }
  ],
  "total": 1
}
```

### Example 4: Check Generation Status

**Request**:

```bash
curl -X GET https://api.example.com/api/v1/projects/proj-123/generation-status \
  -H "Authorization: Bearer <token>"
```

**Response**:

```json
{
  "projectId": "proj-123",
  "status": "COMPLETED",
  "progress": 100,
  "downloadUrl": "https://api.example.com/api/v1/projects/proj-123/download"
}
```

### Example 5: Download Project

**Request**:

```bash
curl -X GET https://api.example.com/api/v1/projects/proj-123/download \
  -H "Authorization: Bearer <token>" \
  -o my-api.zip
```

**Response**: ZIP file containing generated project

## Rate Limiting

API endpoints are rate-limited to prevent abuse:

- **Authenticated users**: 1000 requests per hour
- **Boilerplate generation**: 10 projects per hour
- **Document upload**: 100 documents per hour

Rate limit information is included in response headers:

```
X-RateLimit-Limit: 1000
X-RateLimit-Remaining: 999
X-RateLimit-Reset: 1234567890
```

## Pagination

List endpoints support pagination:

**Query Parameters**:

- `limit`: Number of results (default: 20, max: 100)
- `offset`: Pagination offset (default: 0)

**Response**:

```json
{
  "data": [...],
  "total": 100,
  "limit": 20,
  "offset": 0
}
```

## Summary

**API Endpoints**:

- ✅ List boilerplates
- ✅ Get boilerplate details
- ✅ Generate projects
- ✅ Check generation status
- ✅ Download projects
- ✅ Upload documents
- ✅ List documents
- ✅ Get document details
- ✅ Download documents
- ✅ Update documents
- ✅ Delete documents

**Authentication**:

- ✅ Bearer token required
- ✅ JWT format
- ✅ Token expiration

**Error Handling**:

- ✅ Standard HTTP status codes
- ✅ Detailed error messages
- ✅ Error codes for programmatic handling

---

**Last Updated**: November 21, 2025
**Version**: 1.0.0

