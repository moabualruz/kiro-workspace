# CI/CD Examples

This directory contains example CI/CD workflows for different platforms and technologies.

## Directory Structure

```
ci-examples/
├── github-actions/          # GitHub Actions workflows
│   ├── spring-boot-kotlin.yml
│   ├── flutter-melos.yml
│   ├── docker-build-scan.yml
│   ├── helm-chart-testing.yml
│   └── multi-tenant-testing.yml
├── gitlab-ci/               # GitLab CI configurations
│   ├── spring-boot-kotlin.yml
│   ├── flutter-melos.yml
│   └── docker-build-scan.yml
├── jenkins/                 # Jenkins Declarative Pipelines
│   ├── Jenkinsfile.spring-boot
│   ├── Jenkinsfile.flutter
│   └── Jenkinsfile.docker
└── README.md
```

## Quick Start

### GitHub Actions

Copy the desired workflow to your repository:

```bash
# For Spring Boot + Kotlin projects
cp ci-examples/github-actions/spring-boot-kotlin.yml .github/workflows/

# For Flutter + Melos projects
cp ci-examples/github-actions/flutter-melos.yml .github/workflows/

# For Docker builds with security scanning
cp ci-examples/github-actions/docker-build-scan.yml .github/workflows/
```

### GitLab CI

Copy the desired configuration to your repository:

```bash
# For Spring Boot + Kotlin projects
cp ci-examples/gitlab-ci/spring-boot-kotlin.yml .gitlab-ci.yml
```

### Jenkins

Copy the Jenkinsfile to your repository:

```bash
# For Spring Boot + Kotlin projects
cp ci-examples/jenkins/Jenkinsfile.spring-boot Jenkinsfile
```

## Workflow Features

### Spring Boot + Kotlin Workflow

- ✅ Monolith mode unit tests (fast feedback)
- ✅ Microservices mode integration tests (production-like)
- ✅ Contract testing (Pact)
- ✅ Security scanning (OWASP, Snyk)
- ✅ Docker image building and scanning (Trivy)
- ✅ Deployment automation

### Flutter + Melos Workflow

- ✅ Code analysis and formatting
- ✅ Unit tests with coverage
- ✅ Widget tests
- ✅ Integration tests
- ✅ Multi-platform builds (web, iOS, Android)
- ✅ Security scanning
- ✅ Web deployment to S3/CloudFront

### Docker Build & Scan Workflow

- ✅ Multi-stage builds for optimization
- ✅ Layer caching for faster builds
- ✅ Trivy vulnerability scanning
- ✅ Snyk container scanning
- ✅ Multi-platform builds (amd64, arm64)
- ✅ Registry push with tags

### Helm Chart Testing Workflow

- ✅ Helm lint validation
- ✅ Chart-testing (ct) integration
- ✅ Unit tests with helm-unittest
- ✅ Kind cluster creation
- ✅ Chart installation testing
- ✅ Security scanning for hardcoded secrets

### Multi-Tenant Testing Workflow

- ✅ Schema isolation per test
- ✅ Test data management
- ✅ Multiple tenant testing
- ✅ Tenant-specific configurations

## Configuration

### Secrets

Set up the following secrets in your CI/CD platform:

**GitHub Actions:**

- `DOCKERHUB_USERNAME` - Docker Hub username
- `DOCKERHUB_TOKEN` - Docker Hub access token
- `AWS_ACCESS_KEY_ID` - AWS access key
- `AWS_SECRET_ACCESS_KEY` - AWS secret key
- `SNYK_TOKEN` - Snyk API token
- `PACT_BROKER_URL` - Pact Broker URL
- `PACT_BROKER_TOKEN` - Pact Broker token
- `SLACK_WEBHOOK` - Slack webhook for notifications

### Environment Variables

Configure environment-specific variables:

```yaml
# For staging
DEPLOY_URL: https://staging.example.com
DATABASE_URL: postgresql://staging-db:5432/app

# For production
DEPLOY_URL: https://example.com
DATABASE_URL: postgresql://prod-db:5432/app
```

## Best Practices

### 1. Matrix Builds

Test across multiple versions efficiently:

```yaml
strategy:
  matrix:
    java-version: ['17', '21']
    os: [ubuntu-latest]
```

### 2. Caching

Enable caching for faster builds:

```yaml
- uses: actions/setup-java@v4
  with:
    java-version: '21'
    cache: 'gradle'
```

### 3. Conditional Execution

Run jobs only when needed:

```yaml
if: github.event_name == 'push' && github.ref == 'refs/heads/main'
```

### 4. Artifact Management

Upload and download artifacts between jobs:

```yaml
- uses: actions/upload-artifact@v4
  with:
    name: build-artifacts
    path: build/libs/
    retention-days: 7
```

### 5. Security Scanning

Scan for vulnerabilities in dependencies and containers:

```yaml
- name: Run Snyk scan
  uses: snyk/actions/gradle@master
  env:
    SNYK_TOKEN: ${{ secrets.SNYK_TOKEN }}
```

## Troubleshooting

### Build Timeout

Increase timeout or optimize build:

```yaml
timeout-minutes: 30
```

### Out of Memory

Increase JVM memory:

```yaml
- name: Build with increased memory
  run: ./gradlew build -Dorg.gradle.jvmargs="-Xmx2g"
```

### Cache Issues

Clear cache if experiencing issues:

```bash
# GitHub Actions: Use Actions tab to delete cache
# GitLab CI: Use CI/CD > Pipelines > Clear runner caches
```

### Flaky Tests

Add retry logic:

```yaml
- name: Run tests with retry
  run: |
    for i in {1..3}; do
      ./gradlew test && break || true
    done
```

## References

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [GitLab CI Documentation](https://docs.gitlab.com/ee/ci/)
- [Jenkins Documentation](https://www.jenkins.io/doc/)
- [Helm Chart Testing](https://github.com/helm/chart-testing)
- [Trivy Vulnerability Scanner](https://github.com/aquasecurity/trivy)
- [Snyk Security Scanning](https://snyk.io/)

## Contributing

To add new examples:

1. Create a new workflow file in the appropriate directory
2. Follow the naming convention: `<technology>-<purpose>.yml`
3. Include comments explaining key sections
4. Update this README with the new example
5. Test the workflow in your repository

## License

These examples are provided as-is for use in your CI/CD pipelines.
