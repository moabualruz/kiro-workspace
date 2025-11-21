# Business Document Collection — Integration Examples

## Overview

This document provides practical examples of integrating the Business Document Collection API with various systems and workflows.

## Table of Contents

1. [Basic Integration](#basic-integration)
2. [Generation Workflow](#generation-workflow)
3. [Document Management](#document-management)
4. [Audit and Compliance](#audit-and-compliance)
5. [Advanced Scenarios](#advanced-scenarios)

## Basic Integration

### Example 1: Upload Document with cURL

**Scenario**: Upload a requirements document to a project

```bash
#!/bin/bash

PROJECT_ID="proj-1"
TOKEN="your-auth-token"
FILE="requirements.md"

curl -X POST "https://api.example.com/v1/projects/${PROJECT_ID}/documents" \
  -H "Authorization: Bearer ${TOKEN}" \
  -F "file=@${FILE}" \
  -F "type=requirement" \
  -F "description=Project requirements v2"
```

**Response**:

```json
{
  "id": "doc-123",
  "projectId": "proj-1",
  "name": "requirements.md",
  "type": "requirement",
  "size": 2048,
  "uploadedAt": "2024-11-21T10:30:00Z"
}
```

### Example 2: Upload Document with Python

**Scenario**: Upload multiple documents using Python

```python
import requests
import os

API_BASE = "https://api.example.com/v1"
TOKEN = "your-auth-token"
PROJECT_ID = "proj-1"

def upload_document(file_path, doc_type, description=""):
    """Upload a document to project"""
    
    headers = {
        "Authorization": f"Bearer {TOKEN}"
    }
    
    with open(file_path, 'rb') as f:
        files = {
            'file': f,
            'type': (None, doc_type),
            'description': (None, description)
        }
        
        response = requests.post(
            f"{API_BASE}/projects/{PROJECT_ID}/documents",
            headers=headers,
            files=files
        )
    
    return response.json()

# Upload multiple documents
documents = [
    ("requirements.md", "requirement", "Project requirements"),
    ("api-spec.json", "specification", "REST API specification"),
    ("architecture.svg", "diagram", "System architecture")
]

for file_path, doc_type, description in documents:
    result = upload_document(file_path, doc_type, description)
    print(f"Uploaded {file_path}: {result['id']}")
```

### Example 3: Upload Document with JavaScript

**Scenario**: Upload document from web application

```javascript
async function uploadDocument(file, docType, description = "") {
  const formData = new FormData();
  formData.append('file', file);
  formData.append('type', docType);
  formData.append('description', description);

  const response = await fetch(
    `https://api.example.com/v1/projects/proj-1/documents`,
    {
      method: 'POST',
      headers: {
        'Authorization': `Bearer ${token}`
      },
      body: formData
    }
  );

  return response.json();
}

// Usage
const fileInput = document.getElementById('file-input');
const typeSelect = document.getElementById('type-select');
const descInput = document.getElementById('description-input');

fileInput.addEventListener('change', async (e) => {
  const file = e.target.files[0];
  const result = await uploadDocument(
    file,
    typeSelect.value,
    descInput.value
  );
  console.log('Document uploaded:', result);
});
```

## Generation Workflow

### Example 1: Complete Generation Workflow

**Scenario**: Upload documents, generate code, and retrieve report

```bash
#!/bin/bash

API_BASE="https://api.example.com/v1"
TOKEN="your-auth-token"
PROJECT_ID="proj-1"

# Step 1: Upload documents
echo "Uploading documents..."
DOC_ID=$(curl -s -X POST "${API_BASE}/projects/${PROJECT_ID}/documents" \
  -H "Authorization: Bearer ${TOKEN}" \
  -F "file=@requirements.md" \
  -F "type=requirement" | jq -r '.id')

echo "Document uploaded: ${DOC_ID}"

# Step 2: Get generation context
echo "Getting generation context..."
CONTEXT=$(curl -s -X GET "${API_BASE}/projects/${PROJECT_ID}/documents/generation-context" \
  -H "Authorization: Bearer ${TOKEN}")

echo "Context summary:"
echo "${CONTEXT}" | jq '.summary'

# Step 3: Trigger generation (external system)
echo "Triggering code generation..."
GENERATION_ID="gen-$(date +%s)"

# Step 4: Get generation report
echo "Retrieving generation report..."
REPORT=$(curl -s -X GET "${API_BASE}/generation-reports/${GENERATION_ID}" \
  -H "Authorization: Bearer ${TOKEN}")

echo "Generation report:"
echo "${REPORT}" | jq '.statistics'
```

### Example 2: Generation Workflow with Python

**Scenario**: Automated generation workflow with document management

```python
import requests
import json
from datetime import datetime

class DocumentGenerationWorkflow:
    def __init__(self, api_base, token, project_id):
        self.api_base = api_base
        self.token = token
        self.project_id = project_id
        self.headers = {"Authorization": f"Bearer {token}"}
    
    def upload_documents(self, documents):
        """Upload multiple documents"""
        uploaded = []
        
        for file_path, doc_type, description in documents:
            with open(file_path, 'rb') as f:
                files = {
                    'file': f,
                    'type': (None, doc_type),
                    'description': (None, description)
                }
                
                response = requests.post(
                    f"{self.api_base}/projects/{self.project_id}/documents",
                    headers=self.headers,
                    files=files
                )
                
                uploaded.append(response.json())
        
        return uploaded
    
    def get_generation_context(self):
        """Get generation context"""
        response = requests.get(
            f"{self.api_base}/projects/{self.project_id}/documents/generation-context",
            headers=self.headers
        )
        return response.json()
    
    def get_context_summary(self):
        """Get context summary"""
        response = requests.get(
            f"{self.api_base}/projects/{self.project_id}/documents/context-summary",
            headers=self.headers
        )
        return response.json()
    
    def get_generation_report(self, report_id):
        """Get generation report"""
        response = requests.get(
            f"{self.api_base}/generation-reports/{report_id}",
            headers=self.headers
        )
        return response.json()
    
    def run_workflow(self, documents, generation_id):
        """Run complete workflow"""
        print("Step 1: Uploading documents...")
        uploaded = self.upload_documents(documents)
        print(f"Uploaded {len(uploaded)} documents")
        
        print("\nStep 2: Getting generation context...")
        context = self.get_generation_context()
        print(f"Context has {context['summary']['totalDocuments']} documents")
        
        print("\nStep 3: Getting context summary...")
        summary = self.get_context_summary()
        print(f"Context quality: {summary['quality']} ({summary['qualityScore']}%)")
        
        print("\nStep 4: Getting generation report...")
        report = self.get_generation_report(generation_id)
        print(f"Generated {report['statistics']['filesGenerated']} files")
        print(f"Context coverage: {report['statistics']['contextCoverage']}%")
        
        return {
            'uploaded': uploaded,
            'context': context,
            'summary': summary,
            'report': report
        }

# Usage
workflow = DocumentGenerationWorkflow(
    "https://api.example.com/v1",
    "your-token",
    "proj-1"
)

documents = [
    ("requirements.md", "requirement", "Project requirements"),
    ("api-spec.json", "specification", "API specification"),
    ("architecture.svg", "diagram", "System architecture")
]

result = workflow.run_workflow(documents, "gen-123")
print("\nWorkflow completed successfully!")
```

## Document Management

### Example 1: Update Document Version

**Scenario**: Update document and manage versions

```bash
#!/bin/bash

API_BASE="https://api.example.com/v1"
TOKEN="your-auth-token"
DOC_ID="doc-123"

# Get current document
echo "Getting current document..."
curl -s -X GET "${API_BASE}/documents/${DOC_ID}" \
  -H "Authorization: Bearer ${TOKEN}" | jq '.'

# Update document
echo "Updating document..."
curl -s -X PUT "${API_BASE}/documents/${DOC_ID}" \
  -H "Authorization: Bearer ${TOKEN}" \
  -F "file=@requirements-v2.md" \
  -F "description=Updated requirements" | jq '.'

# View version history
echo "Version history:"
curl -s -X GET "${API_BASE}/documents/${DOC_ID}/versions" \
  -H "Authorization: Bearer ${TOKEN}" | jq '.versions'

# Restore previous version
echo "Restoring version 1..."
curl -s -X POST "${API_BASE}/documents/${DOC_ID}/versions/1/restore" \
  -H "Authorization: Bearer ${TOKEN}" | jq '.'
```

### Example 2: Document Management with Python

**Scenario**: Manage document lifecycle

```python
import requests
from datetime import datetime, timedelta

class DocumentManager:
    def __init__(self, api_base, token):
        self.api_base = api_base
        self.token = token
        self.headers = {"Authorization": f"Bearer {token}"}
    
    def list_documents(self, project_id, doc_type=None):
        """List documents in project"""
        params = {}
        if doc_type:
            params['type'] = doc_type
        
        response = requests.get(
            f"{self.api_base}/projects/{project_id}/documents",
            headers=self.headers,
            params=params
        )
        return response.json()['documents']
    
    def update_document(self, doc_id, file_path, description=""):
        """Update document with new version"""
        with open(file_path, 'rb') as f:
            files = {
                'file': f,
                'description': (None, description)
            }
            
            response = requests.put(
                f"{self.api_base}/documents/{doc_id}",
                headers=self.headers,
                files=files
            )
        
        return response.json()
    
    def get_versions(self, doc_id):
        """Get document version history"""
        response = requests.get(
            f"{self.api_base}/documents/{doc_id}/versions",
            headers=self.headers
        )
        return response.json()['versions']
    
    def restore_version(self, doc_id, version):
        """Restore previous version"""
        response = requests.post(
            f"{self.api_base}/documents/{doc_id}/versions/{version}/restore",
            headers=self.headers
        )
        return response.json()
    
    def delete_document(self, doc_id):
        """Delete document"""
        response = requests.delete(
            f"{self.api_base}/documents/{doc_id}",
            headers=self.headers
        )
        return response.status_code == 204
    
    def cleanup_old_documents(self, project_id, days=30):
        """Delete documents older than specified days"""
        documents = self.list_documents(project_id)
        cutoff_date = datetime.now() - timedelta(days=days)
        
        deleted = []
        for doc in documents:
            upload_date = datetime.fromisoformat(doc['uploadedAt'].replace('Z', '+00:00'))
            if upload_date < cutoff_date:
                if self.delete_document(doc['id']):
                    deleted.append(doc['name'])
        
        return deleted

# Usage
manager = DocumentManager("https://api.example.com/v1", "your-token")

# List documents
docs = manager.list_documents("proj-1", doc_type="requirement")
print(f"Found {len(docs)} requirement documents")

# Update document
updated = manager.update_document("doc-123", "requirements-v2.md", "Updated requirements")
print(f"Updated document: {updated['id']}")

# View versions
versions = manager.get_versions("doc-123")
print(f"Document has {len(versions)} versions")

# Restore previous version
restored = manager.restore_version("doc-123", 1)
print(f"Restored version 1: {restored['id']}")
```

## Audit and Compliance

### Example 1: Audit Trail Query

**Scenario**: Query audit trail for compliance reporting

```bash
#!/bin/bash

API_BASE="https://api.example.com/v1"
TOKEN="your-auth-token"
PROJECT_ID="proj-1"

# Get all document operations in last 7 days
START_DATE=$(date -u -d '7 days ago' +%Y-%m-%dT%H:%M:%SZ)
END_DATE=$(date -u +%Y-%m-%dT%H:%M:%SZ)

echo "Audit trail from ${START_DATE} to ${END_DATE}:"
curl -s -X GET "${API_BASE}/projects/${PROJECT_ID}/audit-trail" \
  -H "Authorization: Bearer ${TOKEN}" \
  -G \
  --data-urlencode "startDate=${START_DATE}" \
  --data-urlencode "endDate=${END_DATE}" | jq '.events'

# Get only upload events
echo "Upload events:"
curl -s -X GET "${API_BASE}/projects/${PROJECT_ID}/audit-trail" \
  -H "Authorization: Bearer ${TOKEN}" \
  -G \
  --data-urlencode "eventType=upload" | jq '.events'

# Get events for specific document
echo "Events for document doc-123:"
curl -s -X GET "${API_BASE}/projects/${PROJECT_ID}/audit-trail" \
  -H "Authorization: Bearer ${TOKEN}" \
  -G \
  --data-urlencode "documentId=doc-123" | jq '.events'
```

### Example 2: Compliance Reporting with Python

**Scenario**: Generate compliance report from audit trail

```python
import requests
from datetime import datetime, timedelta
import json

class ComplianceReporter:
    def __init__(self, api_base, token):
        self.api_base = api_base
        self.token = token
        self.headers = {"Authorization": f"Bearer {token}"}
    
    def get_audit_trail(self, project_id, start_date=None, end_date=None, 
                       event_type=None, document_id=None):
        """Get audit trail events"""
        params = {}
        if start_date:
            params['startDate'] = start_date
        if end_date:
            params['endDate'] = end_date
        if event_type:
            params['eventType'] = event_type
        if document_id:
            params['documentId'] = document_id
        
        response = requests.get(
            f"{self.api_base}/projects/{project_id}/audit-trail",
            headers=self.headers,
            params=params
        )
        return response.json()['events']
    
    def generate_compliance_report(self, project_id, days=30):
        """Generate compliance report"""
        end_date = datetime.utcnow()
        start_date = end_date - timedelta(days=days)
        
        events = self.get_audit_trail(
            project_id,
            start_date=start_date.isoformat() + 'Z',
            end_date=end_date.isoformat() + 'Z'
        )
        
        # Analyze events
        report = {
            'period': f"{start_date.date()} to {end_date.date()}",
            'total_events': len(events),
            'events_by_type': {},
            'events_by_user': {},
            'documents_affected': set()
        }
        
        for event in events:
            # Count by type
            event_type = event['eventType']
            report['events_by_type'][event_type] = \
                report['events_by_type'].get(event_type, 0) + 1
            
            # Count by user
            user_id = event['userId']
            report['events_by_user'][user_id] = \
                report['events_by_user'].get(user_id, 0) + 1
            
            # Track documents
            if 'documentId' in event:
                report['documents_affected'].add(event['documentId'])
        
        report['documents_affected'] = list(report['documents_affected'])
        
        return report
    
    def export_compliance_report(self, project_id, output_file, days=30):
        """Export compliance report to file"""
        report = self.generate_compliance_report(project_id, days)
        
        with open(output_file, 'w') as f:
            json.dump(report, f, indent=2)
        
        return report

# Usage
reporter = ComplianceReporter("https://api.example.com/v1", "your-token")

# Generate report
report = reporter.generate_compliance_report("proj-1", days=30)
print(f"Compliance Report")
print(f"Period: {report['period']}")
print(f"Total Events: {report['total_events']}")
print(f"Events by Type: {report['events_by_type']}")
print(f"Events by User: {report['events_by_user']}")
print(f"Documents Affected: {len(report['documents_affected'])}")

# Export report
reporter.export_compliance_report("proj-1", "compliance-report.json")
print("Report exported to compliance-report.json")
```

## Advanced Scenarios

### Example 1: Automated Document Sync

**Scenario**: Sync documents from external source

```python
import requests
import os
from pathlib import Path

class DocumentSyncManager:
    def __init__(self, api_base, token, project_id):
        self.api_base = api_base
        self.token = token
        self.project_id = project_id
        self.headers = {"Authorization": f"Bearer {token}"}
    
    def sync_directory(self, directory_path, doc_type_mapping):
        """Sync documents from directory"""
        synced = []
        
        for file_path in Path(directory_path).glob('*'):
            if file_path.is_file():
                # Determine document type
                ext = file_path.suffix.lower()
                doc_type = doc_type_mapping.get(ext, 'sample')
                
                # Upload document
                with open(file_path, 'rb') as f:
                    files = {
                        'file': f,
                        'type': (None, doc_type),
                        'description': (None, f"Synced from {file_path.name}")
                    }
                    
                    response = requests.post(
                        f"{self.api_base}/projects/{self.project_id}/documents",
                        headers=self.headers,
                        files=files
                    )
                    
                    if response.status_code == 201:
                        synced.append(response.json())
        
        return synced
    
    def sync_from_git(self, repo_url, branch='main'):
        """Sync documents from Git repository"""
        # Clone repository
        import subprocess
        import tempfile
        
        with tempfile.TemporaryDirectory() as tmpdir:
            subprocess.run(['git', 'clone', '--branch', branch, repo_url, tmpdir])
            
            # Sync documents
            doc_type_mapping = {
                '.md': 'requirement',
                '.json': 'specification',
                '.svg': 'diagram',
                '.png': 'diagram',
                '.ts': 'sample',
                '.py': 'sample'
            }
            
            return self.sync_directory(tmpdir, doc_type_mapping)

# Usage
syncer = DocumentSyncManager(
    "https://api.example.com/v1",
    "your-token",
    "proj-1"
)

# Sync from directory
doc_type_mapping = {
    '.md': 'requirement',
    '.json': 'specification',
    '.svg': 'diagram'
}

synced = syncer.sync_directory('./docs', doc_type_mapping)
print(f"Synced {len(synced)} documents")
```

### Example 2: Document Quality Monitoring

**Scenario**: Monitor document quality and context coverage

```python
import requests
from datetime import datetime

class DocumentQualityMonitor:
    def __init__(self, api_base, token):
        self.api_base = api_base
        self.token = token
        self.headers = {"Authorization": f"Bearer {token}"}
    
    def check_context_quality(self, project_id):
        """Check context quality"""
        response = requests.get(
            f"{self.api_base}/projects/{project_id}/documents/context-summary",
            headers=self.headers
        )
        return response.json()
    
    def get_generation_coverage(self, project_id, limit=10):
        """Get generation context coverage"""
        response = requests.get(
            f"{self.api_base}/projects/{project_id}/generation-reports",
            headers=self.headers,
            params={'limit': limit}
        )
        
        reports = response.json()['reports']
        
        # Calculate average coverage
        total_coverage = sum(r['statistics']['contextCoverage'] for r in reports)
        avg_coverage = total_coverage / len(reports) if reports else 0
        
        return {
            'reports': reports,
            'average_coverage': avg_coverage
        }
    
    def generate_quality_alert(self, project_id, min_quality_score=50):
        """Generate alert if quality is low"""
        summary = self.check_context_quality(project_id)
        
        if summary['qualityScore'] < min_quality_score:
            return {
                'alert': True,
                'message': f"Low context quality: {summary['quality']} ({summary['qualityScore']}%)",
                'recommendations': summary['recommendations']
            }
        
        return {'alert': False}

# Usage
monitor = DocumentQualityMonitor("https://api.example.com/v1", "your-token")

# Check quality
quality = monitor.check_context_quality("proj-1")
print(f"Context Quality: {quality['quality']} ({quality['qualityScore']}%)")

# Check coverage
coverage = monitor.get_generation_coverage("proj-1")
print(f"Average Coverage: {coverage['average_coverage']:.1f}%")

# Check for alerts
alert = monitor.generate_quality_alert("proj-1", min_quality_score=75)
if alert['alert']:
    print(f"Alert: {alert['message']}")
    print("Recommendations:")
    for rec in alert['recommendations']:
        print(f"  - {rec}")
```

## Summary

Integration examples demonstrate:

- ✅ Basic document upload and retrieval
- ✅ Complete generation workflows
- ✅ Document lifecycle management
- ✅ Audit trail and compliance reporting
- ✅ Advanced automation scenarios
- ✅ Quality monitoring and alerts

---

**Last Updated**: November 21, 2025
**Version**: 1.0.0
