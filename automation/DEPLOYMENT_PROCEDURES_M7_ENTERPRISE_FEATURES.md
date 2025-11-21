# Deployment Procedures: M7 Enterprise Features

**Version**: 1.0.0  
**Last Updated**: November 2025

## Pre-Deployment Checklist

### System Requirements

- [ ] Rust 1.70 or later installed
- [ ] Cargo package manager available
- [ ] 2GB minimum disk space for boilerplate templates
- [ ] 1GB minimum disk space for document storage
- [ ] 500MB minimum disk space for audit logs
- [ ] Network connectivity for downloading dependencies
- [ ] Administrator access for system-wide installation

### Environment Preparation

- [ ] Review release notes
- [ ] Review migration guide
- [ ] Backup existing data
- [ ] Notify team of deployment
- [ ] Schedule deployment window
- [ ] Prepare rollback plan

### Testing

- [ ] Run unit tests: `cargo test --lib`
- [ ] Run integration tests: `cargo test --test '*'`
- [ ] Run CLI tests: `cargo test --bin wst`
- [ ] Verify all tests pass
- [ ] Test document upload/download
- [ ] Test boilerplate generation
- [ ] Test audit logging

## Deployment Steps

### Step 1: Build the Project

```bash
# Navigate to project directory
cd automation

# Clean previous builds
cargo clean

# Build release binary
cargo build --release

# Verify build succeeded
ls -lh target/release/wst
```

### Step 2: Run Pre-Deployment Tests

```bash
# Run all tests
cargo test --release

# Run specific test suites
cargo test --release --lib document
cargo test --release --lib boilerplate
cargo test --release --test cli_document_boilerplate_integration_tests

# Verify all tests pass
echo "Exit code: $?"
```

### Step 3: Install the Binary

```bash
# Option 1: Install to system (requires sudo)
sudo cargo install --path . --force

# Option 2: Install to user directory
cargo install --path . --force

# Verify installation
wst --version
which wst
```

### Step 4: Configure Storage Locations

```bash
# Create storage directories
mkdir -p ~/.wst/documents
mkdir -p ~/.wst/boilerplates
mkdir -p ~/.wst/audit-logs
mkdir -p ~/.wst/cache

# Set permissions
chmod 700 ~/.wst
chmod 700 ~/.wst/documents
chmod 700 ~/.wst/audit-logs

# Verify directories
ls -la ~/.wst/
```

### Step 5: Configure Environment Variables

```bash
# Add to ~/.bashrc or ~/.zshrc
export WST_DOCUMENT_STORAGE=~/.wst/documents
export WST_BOILERPLATE_CACHE=~/.wst/boilerplates
export WST_AUDIT_LOG_PATH=~/.wst/audit-logs
export WST_CACHE_DIR=~/.wst/cache

# Optional: Enable debug logging
export WST_LOG_LEVEL=info

# Optional: Configure observability
export WST_METRICS_ENABLED=true
export WST_TRACING_ENABLED=true

# Reload shell configuration
source ~/.bashrc  # or source ~/.zshrc
```

### Step 6: Verify Installation

```bash
# Check version
wst --version

# Check help
wst --help

# Check document commands
wst document --help

# Check boilerplate commands
wst boilerplate --help

# List available boilerplates
wst boilerplate list

# Verify storage directories
ls -la ~/.wst/
```

### Step 7: Run Post-Deployment Tests

```bash
# Test document upload
wst document upload --project test-proj --file README.md --type requirement

# Test document list
wst document list --project test-proj

# Test boilerplate list
wst boilerplate list

# Test boilerplate info
wst boilerplate info nestjs-enterprise

# Verify audit logging
wst document audit-trail --project test-proj
```

## Deployment Environments

### Development Environment

```bash
# Build with debug symbols
cargo build

# Run with debug logging
WST_LOG_LEVEL=debug wst document list --project test-proj

# Run tests with output
cargo test -- --nocapture
```

### Staging Environment

```bash
# Build release binary
cargo build --release

# Run with info logging
WST_LOG_LEVEL=info wst boilerplate generate --boilerplate nestjs-enterprise --name test-app

# Run integration tests
cargo test --release --test '*'
```

### Production Environment

```bash
# Build optimized release binary
cargo build --release --opt-level 3

# Install to system
sudo cargo install --path . --force

# Run with minimal logging
WST_LOG_LEVEL=warn wst document list --project prod-proj

# Monitor performance
wst metrics --project prod-proj
```

## Deployment Verification

### Functional Verification

```bash
# Test 1: Document Management
echo "Testing document management..."
wst document upload --project verify-proj --file test.md --type requirement
wst document list --project verify-proj
wst document audit-trail --project verify-proj

# Test 2: Boilerplate Generation
echo "Testing boilerplate generation..."
wst boilerplate list
wst boilerplate info nestjs-enterprise
wst boilerplate generate --boilerplate nestjs-enterprise --name verify-app --non-interactive

# Test 3: Standards Compliance
echo "Testing standards compliance..."
wst standards list
wst compliance report --project verify-proj

# Test 4: Audit Logging
echo "Testing audit logging..."
wst audit list --project verify-proj
wst audit export --project verify-proj --output audit-export.json
```

### Performance Verification

```bash
# Measure document upload performance
time wst document upload --project perf-proj --file large-file.pdf --type requirement

# Measure boilerplate generation performance
time wst boilerplate generate --boilerplate nestjs-enterprise --name perf-app --non-interactive

# Measure audit query performance
time wst audit list --project perf-proj --limit 10000

# Check resource usage
ps aux | grep wst
du -sh ~/.wst/
```

### Security Verification

```bash
# Verify document encryption
file ~/.wst/documents/*

# Verify audit log immutability
ls -la ~/.wst/audit-logs/
stat ~/.wst/audit-logs/*

# Verify access control
getfacl ~/.wst/documents/
getfacl ~/.wst/audit-logs/

# Test unauthorized access
sudo -u nobody wst document list --project test-proj  # Should fail
```

## Rollback Procedures

### If Deployment Fails

1. **Stop the Application**:
   ```bash
   pkill -f wst
   ```

2. **Uninstall Current Version**:
   ```bash
   cargo uninstall wst
   ```

3. **Restore Previous Version**:
   ```bash
   # Option 1: From backup
   cp /backup/wst-binary /usr/local/bin/wst
   
   # Option 2: From cargo
   cargo install --version <previous-version> wst
   ```

4. **Restore Data**:
   ```bash
   # Restore from backup
   cp -r /backup/documents ~/.wst/documents
   cp -r /backup/audit-logs ~/.wst/audit-logs
   ```

5. **Verify Rollback**:
   ```bash
   wst --version
   wst document list --project test-proj
   ```

### If Issues Occur Post-Deployment

1. **Identify the Issue**:
   ```bash
   # Check logs
   tail -f ~/.wst/logs/wst.log
   
   # Check error messages
   wst document list --project test-proj 2>&1 | head -20
   ```

2. **Attempt Fix**:
   ```bash
   # Clear cache
   rm -rf ~/.wst/cache/*
   
   # Rebuild indexes
   wst audit index --rebuild
   
   # Verify storage
   wst storage verify
   ```

3. **If Fix Fails, Rollback**:
   ```bash
   # Follow rollback procedures above
   ```

## Post-Deployment Tasks

### Day 1

- [ ] Monitor system performance
- [ ] Check error logs
- [ ] Verify all features working
- [ ] Gather initial feedback
- [ ] Document any issues

### Week 1

- [ ] Monitor performance metrics
- [ ] Review audit logs
- [ ] Verify compliance reporting
- [ ] Train team on new features
- [ ] Establish usage guidelines

### Month 1

- [ ] Analyze usage patterns
- [ ] Optimize performance
- [ ] Refine governance rules
- [ ] Plan future enhancements
- [ ] Gather comprehensive feedback

## Monitoring and Maintenance

### Daily Monitoring

```bash
# Check system health
wst health check

# Monitor performance
wst metrics --interval 60

# Check storage usage
du -sh ~/.wst/

# Review error logs
tail -100 ~/.wst/logs/wst.log
```

### Weekly Maintenance

```bash
# Archive old audit logs
wst audit archive --older-than 30

# Optimize database
wst storage optimize

# Verify backups
ls -la /backup/

# Review compliance reports
wst compliance report --all
```

### Monthly Maintenance

```bash
# Full system verification
wst verify --full

# Performance analysis
wst metrics --analyze

# Capacity planning
wst storage capacity --forecast

# Security audit
wst security audit
```

## Support and Escalation

### Common Issues

**Issue**: Document upload fails with permission error

**Solution**:
```bash
# Check permissions
ls -la ~/.wst/documents/

# Fix permissions
chmod 700 ~/.wst/documents/
```

**Issue**: Boilerplate generation is slow

**Solution**:
```bash
# Clear cache
rm -rf ~/.wst/cache/*

# Pre-cache boilerplates
wst boilerplate cache --all

# Check disk space
df -h ~/.wst/
```

**Issue**: Audit logging not working

**Solution**:
```bash
# Check audit log directory
ls -la ~/.wst/audit-logs/

# Verify audit logging is enabled
wst config get audit.enabled

# Enable if disabled
wst config set audit.enabled true
```

### Escalation Path

1. **Level 1**: Check logs and documentation
2. **Level 2**: Run diagnostic commands
3. **Level 3**: Contact support team
4. **Level 4**: Escalate to engineering team

### Support Contacts

- **Email**: support@your-org.com
- **Slack**: #enterprise-features
- **GitHub**: https://github.com/your-org/automation/issues
- **Phone**: +1-XXX-XXX-XXXX (emergency only)

## Documentation

- **User Guide**: `docs/business-document-collection-user-guide.md`
- **API Reference**: `docs/business-document-collection-api-reference.md`
- **Troubleshooting**: `docs/business-document-collection-troubleshooting.md`
- **FAQ**: `docs/business-document-collection-faq.md`

---

**Last Updated**: November 2025
