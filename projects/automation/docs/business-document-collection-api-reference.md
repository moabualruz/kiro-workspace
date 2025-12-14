# Business Document Collection — API Reference

## Overview

The Business Document Collection API provides endpoints for managing business documents in projects. This API enables uploading, retrieving, updating, and deleting documents, as well as tracking document usage in code generation.

## Base URL

```
https://api.example.com/v1
```

## Authentication

All API requests require authentication using Bearer token:

```
Authorization: Bearer <token>
```

## Content Types

- Request: `application/json` or `multipart/form-data` (for file uploads)
- Response: `application/json`

## Error Handling

### Error Response Format

```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable error message",
    "details": {
      "field": "Additional error details"
    }
  }
}
```

### HTTP Status Codes

| Code | Meaning |
|------|---------|
| 200 | Success |
| 201 | Created |
| 204 | No Content |
| 400 | Bad Request |
| 401 | Unauthorized |
| 403 | Forbidden |
| 404 | Not Found |
| 409 | Conflict |
| 413 | Payload Too Large |
| 500 | Internal Server Error |

### Common Error Codes

| Code | HTTP | Meaning |
|------|------|---------|
| INVALID_FORMAT | 400 | Unsupported file format |
| FILE_TOO_LARGE | 413 | File exceeds size limit |
| EMPTY_FILE | 400 | File is empty |
| INVALID_CONTENT | 400 | File content is invalid |
| NOT_FOUND | 404 | Document or project not found |
| UNAUTHORIZED | 401 | Authentication failed |
| FORBIDDEN | 403 | Insufficient permissions |
| CONFLICT | 409 | Document already exists |
| INTERNAL_ERROR | 500 | Server error |

## Document Upload

### Upload Document

Upload a new document to a project.

**Endpoint**: `POST /projects/{projectId}/documents`

**Parameters**:

- `projectId` (path, required): Project ID

**Request Body** (multipart/form-data):

- `file` (file, required): Document file
- `type` (string, required): Document type (requirement, diagram, specification, sample, pattern)
- `description` (string, optional): Document description

**Response** (201 Created):

```json
{
  "id": "doc-123",
  "projectId": "proj-1",
  "name": "requirements.md",
  "type": "requirement",
  "mimeType": "text/markdown",
  "size": 2048,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "updatedAt": "2024-11-21T10:30:00Z",
  "uploadedBy": "user-1",
  "storageReference": "s3://bucket/doc-123",
  "checksum": "abc123def456",
  "description": "Project requirements v2"
}
```

**Example Request**:

```bash
curl -X POST https://api.example.com/v1/projects/proj-1/documents \
  -H "Authorization: Bearer token" \
  -F "file=@requirements.md" \
  -F "type=requirement" \
  -F "description=Project requirements v2"
```

**Error Responses**:

```json
{
  "error": {
    "code": "FILE_TOO_LARGE",
    "message": "File exceeds maximum size of 50 MB"
  }
}
```

```json
{
  "error": {
    "code": "INVALID_FORMAT",
    "message": "Unsupported file format. Supported formats: PDF, MD, JSON, YAML, PNG, SVG, TXT"
  }
}
```

## Document Retrieval

### List Documents

Retrieve all documents for a project.

**Endpoint**: `GET /projects/{projectId}/documents`

**Parameters**:

- `projectId` (path, required): Project ID
- `type` (query, optional): Filter by document type
- `search` (query, optional): Search by name
- `limit` (query, optional): Results per page (default: 20, max: 100)
- `offset` (query, optional): Pagination offset (default: 0)

**Response** (200 OK):

```json
{
  "documents": [
    {
      "id": "doc-123",
      "projectId": "proj-1",
      "name": "requirements.md",
      "type": "requirement",
      "mimeType": "text/markdown",
      "size": 2048,
      "uploadedAt": "2024-11-21T10:30:00Z",
      "updatedAt": "2024-11-21T10:30:00Z",
      "uploadedBy": "user-1",
      "storageReference": "s3://bucket/doc-123",
      "checksum": "abc123def456",
      "description": "Project requirements v2"
    }
  ],
  "total": 1,
  "limit": 20,
  "offset": 0
}
```

**Example Request**:

```bash
curl -X GET "https://api.example.com/v1/projects/proj-1/documents?type=requirement&limit=10" \
  -H "Authorization: Bearer token"
```

### Get Document

Retrieve a specific document.

**Endpoint**: `GET /documents/{documentId}`

**Parameters**:

- `documentId` (path, required): Document ID

**Response** (200 OK):

```json
{
  "id": "doc-123",
  "projectId": "proj-1",
  "name": "requirements.md",
  "type": "requirement",
  "mimeType": "text/markdown",
  "size": 2048,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "updatedAt": "2024-11-21T10:30:00Z",
  "uploadedBy": "user-1",
  "storageReference": "s3://bucket/doc-123",
  "checksum": "abc123def456",
  "description": "Project requirements v2"
}
```

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/documents/doc-123 \
  -H "Authorization: Bearer token"
```

### Get Document Content

Retrieve document content.

**Endpoint**: `GET /documents/{documentId}/content`

**Parameters**:

- `documentId` (path, required): Document ID

**Response** (200 OK):

- Content-Type: Document MIME type
- Body: Document content (binary or text)

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/documents/doc-123/content \
  -H "Authorization: Bearer token" \
  -o requirements.md
```

### Download Document

Download document file.

**Endpoint**: `GET /documents/{documentId}/download`

**Parameters**:

- `documentId` (path, required): Document ID

**Response** (200 OK):

- Content-Disposition: attachment; filename="..."
- Body: Document content

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/documents/doc-123/download \
  -H "Authorization: Bearer token" \
  -O
```

## Document Management

### Update Document

Update document metadata or replace content.

**Endpoint**: `PUT /documents/{documentId}`

**Parameters**:

- `documentId` (path, required): Document ID

**Request Body** (multipart/form-data):

- `file` (file, optional): New document file
- `description` (string, optional): Updated description

**Response** (200 OK):

```json
{
  "id": "doc-123",
  "projectId": "proj-1",
  "name": "requirements.md",
  "type": "requirement",
  "mimeType": "text/markdown",
  "size": 2048,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "updatedAt": "2024-11-21T11:00:00Z",
  "uploadedBy": "user-1",
  "storageReference": "s3://bucket/doc-123",
  "checksum": "abc123def456",
  "description": "Project requirements v3"
}
```

**Example Request**:

```bash
curl -X PUT https://api.example.com/v1/documents/doc-123 \
  -H "Authorization: Bearer token" \
  -F "file=@requirements-v3.md" \
  -F "description=Project requirements v3"
```

### Delete Document

Delete a document.

**Endpoint**: `DELETE /documents/{documentId}`

**Parameters**:

- `documentId` (path, required): Document ID
- `permanent` (query, optional): Permanently delete (default: false)

**Response** (204 No Content)

**Example Request**:

```bash
curl -X DELETE https://api.example.com/v1/documents/doc-123 \
  -H "Authorization: Bearer token"
```

## Document Versioning

### List Document Versions

Retrieve all versions of a document.

**Endpoint**: `GET /documents/{documentId}/versions`

**Parameters**:

- `documentId` (path, required): Document ID
- `limit` (query, optional): Results per page (default: 20)
- `offset` (query, optional): Pagination offset (default: 0)

**Response** (200 OK):

```json
{
  "versions": [
    {
      "version": 2,
      "uploadedAt": "2024-11-21T11:00:00Z",
      "uploadedBy": "user-1",
      "size": 2048,
      "checksum": "abc123def456",
      "current": true
    },
    {
      "version": 1,
      "uploadedAt": "2024-11-21T10:30:00Z",
      "uploadedBy": "user-1",
      "size": 1024,
      "checksum": "xyz789abc123",
      "current": false
    }
  ],
  "total": 2
}
```

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/documents/doc-123/versions \
  -H "Authorization: Bearer token"
```

### Get Document Version

Retrieve a specific version of a document.

**Endpoint**: `GET /documents/{documentId}/versions/{version}`

**Parameters**:

- `documentId` (path, required): Document ID
- `version` (path, required): Version number

**Response** (200 OK):

```json
{
  "id": "doc-123",
  "version": 1,
  "projectId": "proj-1",
  "name": "requirements.md",
  "type": "requirement",
  "mimeType": "text/markdown",
  "size": 1024,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "uploadedBy": "user-1",
  "checksum": "xyz789abc123"
}
```

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/documents/doc-123/versions/1 \
  -H "Authorization: Bearer token"
```

### Restore Document Version

Restore a previous version of a document.

**Endpoint**: `POST /documents/{documentId}/versions/{version}/restore`

**Parameters**:

- `documentId` (path, required): Document ID
- `version` (path, required): Version number to restore

**Response** (200 OK):

```json
{
  "id": "doc-123",
  "projectId": "proj-1",
  "name": "requirements.md",
  "type": "requirement",
  "mimeType": "text/markdown",
  "size": 1024,
  "uploadedAt": "2024-11-21T10:30:00Z",
  "updatedAt": "2024-11-21T11:30:00Z",
  "uploadedBy": "user-1",
  "storageReference": "s3://bucket/doc-123",
  "checksum": "xyz789abc123",
  "description": "Restored from version 1"
}
```

**Example Request**:

```bash
curl -X POST https://api.example.com/v1/documents/doc-123/versions/1/restore \
  -H "Authorization: Bearer token"
```

## Generation Context

### Get Documents for Generation

Retrieve documents for code generation context.

**Endpoint**: `GET /projects/{projectId}/documents/generation-context`

**Parameters**:

- `projectId` (path, required): Project ID

**Response** (200 OK):

```json
{
  "documents": [
    {
      "id": "doc-123",
      "name": "requirements.md",
      "type": "requirement",
      "content": "# Requirements\n\nSystem requirements...",
      "isAvailable": true,
      "error": null
    }
  ],
  "summary": {
    "totalDocuments": 1,
    "availableDocuments": 1,
    "failedDocuments": 0,
    "totalSize": 2048,
    "documentTypes": ["requirement"],
    "usedFallback": false,
    "quality": "Excellent",
    "qualityScore": 100
  }
}
```

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/projects/proj-1/documents/generation-context \
  -H "Authorization: Bearer token"
```

### Get Context Summary

Retrieve generation context summary.

**Endpoint**: `GET /projects/{projectId}/documents/context-summary`

**Parameters**:

- `projectId` (path, required): Project ID

**Response** (200 OK):

```json
{
  "totalDocuments": 5,
  "availableDocuments": 4,
  "failedDocuments": 1,
  "totalSize": 10240,
  "documentTypes": ["requirement", "specification", "diagram", "sample"],
  "usedFallback": false,
  "quality": "Good",
  "qualityScore": 75,
  "qualityGuidance": "Most documents available. Consider fixing 1 document retrieval error.",
  "recommendations": [
    "Fix document retrieval error for diagram.png",
    "Consider adding more pattern documents"
  ]
}
```

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/projects/proj-1/documents/context-summary \
  -H "Authorization: Bearer token"
```

## Generation Reports

### Get Generation Report

Retrieve a generation report with document usage.

**Endpoint**: `GET /generation-reports/{reportId}`

**Parameters**:

- `reportId` (path, required): Generation report ID

**Response** (200 OK):

```json
{
  "generationId": "gen-123",
  "projectId": "proj-1",
  "generatedAt": "2024-11-21T12:00:00Z",
  "status": "Success",
  "duration": 5000,
  "contextSummary": {
    "totalDocuments": 5,
    "availableDocuments": 5,
    "failedDocuments": 0,
    "totalSize": 10240,
    "documentTypes": ["requirement", "specification", "diagram", "sample", "pattern"],
    "usedFallback": false,
    "quality": "Excellent",
    "qualityScore": 100
  },
  "documentUsage": [
    {
      "documentId": "doc-123",
      "documentName": "requirements.md",
      "documentType": "requirement",
      "included": true,
      "referenceCount": 5,
      "referencedSections": ["Section 1", "Section 2"]
    }
  ],
  "statistics": {
    "totalDocuments": 5,
    "includedDocuments": 5,
    "failedDocuments": 0,
    "totalReferences": 25,
    "filesGenerated": 10,
    "filesWithContext": 10,
    "contextCoverage": 100.0
  }
}
```

**Example Request**:

```bash
curl -X GET https://api.example.com/v1/generation-reports/gen-123 \
  -H "Authorization: Bearer token"
```

### List Generation Reports

Retrieve generation reports for a project.

**Endpoint**: `GET /projects/{projectId}/generation-reports`

**Parameters**:

- `projectId` (path, required): Project ID
- `limit` (query, optional): Results per page (default: 20)
- `offset` (query, optional): Pagination offset (default: 0)

**Response** (200 OK):

```json
{
  "reports": [
    {
      "generationId": "gen-123",
      "projectId": "proj-1",
      "generatedAt": "2024-11-21T12:00:00Z",
      "status": "Success",
      "duration": 5000,
      "statistics": {
        "filesGenerated": 10,
        "filesWithContext": 10,
        "contextCoverage": 100.0
      }
    }
  ],
  "total": 1,
  "limit": 20,
  "offset": 0
}
```

**Example Request**:

```bash
curl -X GET "https://api.example.com/v1/projects/proj-1/generation-reports?limit=10" \
  -H "Authorization: Bearer token"
```

## Audit Trail

### Get Audit Trail

Retrieve audit trail for document operations.

**Endpoint**: `GET /projects/{projectId}/audit-trail`

**Parameters**:

- `projectId` (path, required): Project ID
- `startDate` (query, optional): Start date (ISO 8601)
- `endDate` (query, optional): End date (ISO 8601)
- `eventType` (query, optional): Filter by event type (upload, access, update, delete, usage)
- `documentId` (query, optional): Filter by document ID
- `limit` (query, optional): Results per page (default: 20)
- `offset` (query, optional): Pagination offset (default: 0)

**Response** (200 OK):

```json
{
  "events": [
    {
      "id": "audit-123",
      "timestamp": "2024-11-21T10:30:00Z",
      "eventType": "upload",
      "documentId": "doc-123",
      "projectId": "proj-1",
      "userId": "user-1",
      "details": {
        "fileName": "requirements.md",
        "fileSize": 2048,
        "documentType": "requirement"
      },
      "ipAddress": "192.168.1.1"
    }
  ],
  "total": 1,
  "limit": 20,
  "offset": 0
}
```

**Example Request**:

```bash
curl -X GET "https://api.example.com/v1/projects/proj-1/audit-trail?eventType=upload&limit=10" \
  -H "Authorization: Bearer token"
```

## Integration Examples

### Example 1: Upload and Generate

```bash
# 1. Upload document
curl -X POST https://api.example.com/v1/projects/proj-1/documents \
  -H "Authorization: Bearer token" \
  -F "file=@requirements.md" \
  -F "type=requirement"

# 2. Get generation context
curl -X GET https://api.example.com/v1/projects/proj-1/documents/generation-context \
  -H "Authorization: Bearer token"

# 3. Generate code (external system)
# ... code generation happens ...

# 4. Get generation report
curl -X GET https://api.example.com/v1/generation-reports/gen-123 \
  -H "Authorization: Bearer token"
```

### Example 2: Update Document Version

```bash
# 1. Get current document
curl -X GET https://api.example.com/v1/documents/doc-123 \
  -H "Authorization: Bearer token"

# 2. Update with new version
curl -X PUT https://api.example.com/v1/documents/doc-123 \
  -H "Authorization: Bearer token" \
  -F "file=@requirements-v2.md" \
  -F "description=Updated requirements"

# 3. View version history
curl -X GET https://api.example.com/v1/documents/doc-123/versions \
  -H "Authorization: Bearer token"
```

### Example 3: Audit Trail Query

```bash
# Get all document operations in last 7 days
curl -X GET "https://api.example.com/v1/projects/proj-1/audit-trail?startDate=2024-11-14T00:00:00Z&endDate=2024-11-21T23:59:59Z" \
  -H "Authorization: Bearer token"

# Get only upload events
curl -X GET "https://api.example.com/v1/projects/proj-1/audit-trail?eventType=upload" \
  -H "Authorization: Bearer token"

# Get events for specific document
curl -X GET "https://api.example.com/v1/projects/proj-1/audit-trail?documentId=doc-123" \
  -H "Authorization: Bearer token"
```

## Rate Limiting

API requests are rate limited:

- **Limit**: 1000 requests per hour per user
- **Headers**:
  - `X-RateLimit-Limit`: Request limit
  - `X-RateLimit-Remaining`: Remaining requests
  - `X-RateLimit-Reset`: Reset time (Unix timestamp)

**Rate Limit Error** (429 Too Many Requests):

```json
{
  "error": {
    "code": "RATE_LIMIT_EXCEEDED",
    "message": "Rate limit exceeded. Please try again later.",
    "retryAfter": 60
  }
}
```

## Pagination

List endpoints support pagination:

- `limit`: Results per page (default: 20, max: 100)
- `offset`: Pagination offset (default: 0)

**Response**:

```json
{
  "items": [...],
  "total": 100,
  "limit": 20,
  "offset": 0
}
```

## Webhooks

Webhooks notify external systems of document events:

**Supported Events**:

- `document.uploaded`
- `document.updated`
- `document.deleted`
- `generation.completed`

**Webhook Payload**:

```json
{
  "event": "document.uploaded",
  "timestamp": "2024-11-21T10:30:00Z",
  "data": {
    "documentId": "doc-123",
    "projectId": "proj-1",
    "documentName": "requirements.md",
    "documentType": "requirement"
  }
}
```

## Summary

The Business Document Collection API provides:

- ✅ Document upload and management
- ✅ Document versioning and restoration
- ✅ Generation context retrieval
- ✅ Generation report access
- ✅ Audit trail tracking
- ✅ Comprehensive error handling
- ✅ Rate limiting and pagination
- ✅ Webhook notifications

---

**Last Updated**: November 21, 2025
**Version**: 1.0.0
**API Version**: v1
