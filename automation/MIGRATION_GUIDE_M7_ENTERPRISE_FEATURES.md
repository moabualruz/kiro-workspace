# Migration Guide: M7 Enterprise Features

**Version**: 1.0.0  
**Last Updated**: November 2025

## Overview

This guide helps you migrate to M7 Enterprise Features. Since this is a new feature release with no breaking changes, migration is optional and primarily involves adopting new capabilities.

## For Existing Users

### No Action Required

M7 Enterprise Features are fully backward compatible. Existing projects and workflows continue to work without any changes.

### Optional: Adopt New Features

If you want to use the new Business Document Collection and Enterprise Boilerplates features:

1. **Update the CLI**:
   ```bash
   cargo install --path . --force
   ```

2. **Verify Installation**:
   ```bash
   wst --version
   wst document --help
   wst boilerplate --help
   ```

3. **Start Using New Features**:
   - Upload business documents to existing projects
   - Generate new projects from enterprise boilerplates
   - View audit trails for compliance

## For New Users

### Getting Started

1. **Install the CLI**:
   ```bash
   cargo install --path automation
   ```

2. **Create a Project**:
   ```bash
   wst project create --name my-project --technology typescript --architecture layered
   ```

3. **Upload Business Documents** (Optional):
   ```bash
   wst document upload --project my-project --file requirements.md --type requirement
   wst document upload --project my-project --file architecture.png --type diagram
   ```

4. **Generate from Enterprise Boilerplate**:
   ```bash
   wst boilerplate generate --boilerplate nestjs-enterprise --name my-app --output ./my-app
   ```

5. **Review Generated Project**:
   ```bash
   cd my-app
   ls -la
   cat README.md
   ```

## Data Migration

### Document Storage

If you have existing documents in a different system:

1. **Export Documents**:
   - Export documents from your current system
   - Ensure documents are in supported formats (PDF, MD, JSON, YAML, PNG, SVG, TXT)

2. **Upload to WST**:
   ```bash
   for file in documents/*; do
     wst document upload --project my-project --file "$file" --type requirement
   done
   ```

3. **Verify Upload**:
   ```bash
   wst document list --project my-project
   ```

### Audit Logs

If you have existing audit logs:

1. **Export Audit Logs**:
   - Export audit logs from your current system
   - Convert to JSON format if necessary

2. **Import to WST**:
   - Contact support for bulk import procedures
   - Provide audit logs in JSON format

3. **Verify Import**:
   ```bash
   wst document audit-trail --project my-project
   ```

## Configuration Migration

### Governance Rules

If you have existing governance rules:

1. **Export Rules**:
   - Export governance rules from your current system
   - Convert to WST format (YAML or JSON)

2. **Apply Rules**:
   ```bash
   wst standards import --file governance-rules.yaml
   ```

3. **Verify Rules**:
   ```bash
   wst standards list
   ```

### Compliance Frameworks

If you have existing compliance configurations:

1. **Export Compliance Config**:
   - Export compliance frameworks from your current system
   - Convert to WST format

2. **Apply Compliance Config**:
   ```bash
   wst compliance import --file compliance-config.yaml
   ```

3. **Verify Compliance**:
   ```bash
   wst compliance report --project my-project
   ```

## Feature Adoption Timeline

### Phase 1: Preparation (Week 1)

- [ ] Review M7 Enterprise Features documentation
- [ ] Plan document collection strategy
- [ ] Identify business documents to collect
- [ ] Plan boilerplate adoption

### Phase 2: Pilot (Week 2-3)

- [ ] Create a pilot project
- [ ] Upload sample business documents
- [ ] Generate a project from enterprise boilerplate
- [ ] Review generated project structure
- [ ] Test document retrieval and audit logging

### Phase 3: Rollout (Week 4-6)

- [ ] Migrate existing projects (optional)
- [ ] Upload business documents for existing projects
- [ ] Train team on new features
- [ ] Establish document management procedures
- [ ] Establish boilerplate usage guidelines

### Phase 4: Optimization (Week 7+)

- [ ] Monitor usage and performance
- [ ] Optimize document storage
- [ ] Refine governance rules
- [ ] Gather feedback from team
- [ ] Plan future enhancements

## Troubleshooting

### Document Upload Issues

**Problem**: Document upload fails with "File size exceeds maximum"

**Solution**:
- Maximum file size is 100MB
- Split large documents into smaller files
- Compress documents before upload

**Problem**: Document upload fails with "Unsupported file type"

**Solution**:
- Supported formats: PDF, MD, JSON, YAML, PNG, SVG, TXT
- Convert documents to supported format
- Contact support for additional format support

### Boilerplate Generation Issues

**Problem**: Boilerplate generation fails with "Feature compatibility error"

**Solution**:
- Check feature dependencies
- Disable incompatible features
- Use `wst boilerplate info` to see feature details
- Contact support for feature compatibility issues

**Problem**: Generated project has missing files

**Solution**:
- Verify boilerplate version is correct
- Check available disk space
- Retry generation
- Contact support if issue persists

### Audit Logging Issues

**Problem**: Audit trail is empty

**Solution**:
- Verify audit logging is enabled
- Check audit log storage location
- Verify permissions on audit log directory
- Contact support for audit logging issues

## Performance Optimization

### Document Storage

1. **Optimize Storage Location**:
   ```bash
   # Use fast SSD for document storage
   export WST_DOCUMENT_STORAGE=/mnt/fast-ssd/documents
   ```

2. **Enable Caching**:
   ```bash
   # Enable document caching for faster retrieval
   export WST_DOCUMENT_CACHE_ENABLED=true
   export WST_DOCUMENT_CACHE_SIZE=1GB
   ```

3. **Archive Old Documents**:
   ```bash
   # Archive documents older than 1 year
   wst document archive --older-than 365 --destination /archive
   ```

### Boilerplate Generation

1. **Cache Boilerplates**:
   ```bash
   # Pre-cache boilerplates for faster generation
   wst boilerplate cache --all
   ```

2. **Parallel Generation**:
   ```bash
   # Enable parallel feature injection
   export WST_BOILERPLATE_PARALLEL=true
   ```

3. **Optimize Standards Validation**:
   ```bash
   # Cache standards validation results
   export WST_STANDARDS_CACHE_ENABLED=true
   ```

### Audit Logging

1. **Enable Log Batching**:
   ```bash
   # Batch audit log writes for better performance
   export WST_AUDIT_BATCH_SIZE=100
   export WST_AUDIT_BATCH_TIMEOUT=5s
   ```

2. **Archive Old Logs**:
   ```bash
   # Archive audit logs older than 90 days
   wst audit archive --older-than 90 --destination /archive
   ```

3. **Optimize Log Queries**:
   ```bash
   # Create indexes for faster queries
   wst audit index --create
   ```

## Rollback Plan

If you need to rollback to a previous version:

1. **Stop the Application**:
   ```bash
   pkill -f wst
   ```

2. **Uninstall Current Version**:
   ```bash
   cargo uninstall wst
   ```

3. **Install Previous Version**:
   ```bash
   cargo install --version <previous-version> wst
   ```

4. **Restore Data** (if necessary):
   ```bash
   # Restore from backup
   cp -r /backup/documents ~/.wst/documents
   cp -r /backup/audit-logs ~/.wst/audit-logs
   ```

5. **Verify Rollback**:
   ```bash
   wst --version
   wst project list
   ```

## Support and Resources

### Documentation
- **User Guide**: `docs/business-document-collection-user-guide.md`
- **API Reference**: `docs/business-document-collection-api-reference.md`
- **Troubleshooting**: `docs/business-document-collection-troubleshooting.md`
- **FAQ**: `docs/business-document-collection-faq.md`

### Getting Help
- **GitHub Issues**: https://github.com/your-org/automation/issues
- **Email Support**: support@your-org.com
- **Community Forum**: https://forum.your-org.com
- **Slack Channel**: #enterprise-features

### Training
- **Video Tutorials**: https://videos.your-org.com/m7-enterprise-features
- **Webinars**: Scheduled weekly on Thursdays at 2 PM UTC
- **Documentation**: Comprehensive guides available online
- **Hands-on Workshop**: Available upon request

## Feedback

We'd love to hear your feedback on M7 Enterprise Features:

- **Feature Requests**: https://github.com/your-org/automation/discussions
- **Bug Reports**: https://github.com/your-org/automation/issues
- **General Feedback**: feedback@your-org.com

---

**Last Updated**: November 2025
