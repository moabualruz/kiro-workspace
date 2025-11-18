# CI/CD Setup Guide

## Overview

This guide provides comprehensive CI/CD pipeline configurations for multiple platforms and technologies. Each example includes build steps, testing, linting, security scanning, and deployment automation.

## Table of Contents

- [GitHub Actions](#github-actions)
  - [Spring Boot + Kotlin Projects](#spring-boot--kotlin-projects)
  - [Flutter + Melos Projects](#flutter--melos-projects)
- [GitLab CI](#gitlab-ci)
- [Jenkins](#jenkins)
- [Azure DevOps](#azure-devops)
- [Best Practices](#best-practices)
- [Caching Strategies](#caching-strategies)
- [Security Scanning](#security-scanning)
- [Docker Image Building](#docker-image-building)
- [Helm Chart Linting and Testing](#helm-chart-linting-and-testing)
- [Multi-Tenant Testing](#multi-tenant-testing)
- [Contract Testing](#contract-testing)
- [Deployment Automation](#deployment-automation)
- [CI/CD Examples](#cicd-examples)

## GitHub Actions

### Spring Boot + Kotlin Projects

```yaml
name: Spring Boot + Kotlin CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  JAVA_VERSION: '21'
  GRADLE_VERSION: '8.x'

jobs:
  build-and-test-monolith:
    name: Build & Test (Monolith Mode)
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up JDK ${{ env.JAVA_VERSION }}
      uses: actions/setup-java@v4
      with:
        java-version: ${{ env.JAVA_VERSION }}
        distribution: 'temurin'
        cache: 'gradle'
    
    - name: Grant execute permission for gradlew
      run: chmod +x gradlew
    
    - name: Run ktlint (Kotlin linting)
      run: ./gradlew ktlintCheck --no-daemon
    
    - name: Run detekt (Kotlin static analysis)
      run: ./gradlew detekt --no-daemon
    
    - name: Build with Gradle (Monolith Mode)
      run: ./gradlew build -Dspring.profiles.active=local --no-daemon
    
    - name: Run unit tests (Monolith Mode)
      run: ./gradlew test -Dspring.profiles.active=local --no-daemon
    
    - name: Generate test report
      run: ./gradlew jacocoTestReport --no-daemon
    
    - name: Upload coverage to Codecov
      uses: codecov/codecov-action@v4
      with:
        files: ./build/reports/jacoco/test/jacocoTestReport.xml
        flags: unittests
        name: codecov-umbrella
    
    - name: Archive build artifacts
      uses: actions/upload-artifact@v4
      with:
        name: jar-files-monolith
        path: build/libs/*.jar
        retention-days: 7

  integration-tests-microservices:
    name: Integration Tests (Microservices Mode)
    runs-on: ubuntu-latest
    
    services:
      postgres:
        image: postgres:16-alpine
        env:
          POSTGRES_PASSWORD: postgres
          POSTGRES_DB: test_db
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 5432:5432
      
      kafka:
        image: confluentinc/cp-kafka:7.5.0
        env:
          KAFKA_BROKER_ID: 1
          KAFKA_ZOOKEEPER_CONNECT: zookeeper:2181
          KAFKA_ADVERTISED_LISTENERS: PLAINTEXT://kafka:29092,PLAINTEXT_HOST://localhost:9092
          KAFKA_LISTENER_SECURITY_PROTOCOL_MAP: PLAINTEXT:PLAINTEXT,PLAINTEXT_HOST:PLAINTEXT
          KAFKA_INTER_BROKER_LISTENER_NAME: PLAINTEXT
          KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR: 1
        ports:
          - 9092:9092
      
      redis:
        image: redis:7-alpine
        options: >-
          --health-cmd "redis-cli ping"
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 6379:6379
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up JDK ${{ env.JAVA_VERSION }}
      uses: actions/setup-java@v4
      with:
        java-version: ${{ env.JAVA_VERSION }}
        distribution: 'temurin'
        cache: 'gradle'
    
    - name: Grant execute permission for gradlew
      run: chmod +x gradlew
    
    - name: Run integration tests (Microservices Mode)
      run: ./gradlew integrationTest -Dspring.profiles.active=ci --no-daemon
      env:
        SPRING_DATASOURCE_URL: jdbc:postgresql://localhost:5432/test_db
        SPRING_DATASOURCE_USERNAME: postgres
        SPRING_DATASOURCE_PASSWORD: postgres
        KAFKA_BOOTSTRAP_SERVERS: localhost:9092
        REDIS_HOST: localhost
        REDIS_PORT: 6379
    
    - name: Archive integration test results
      if: always()
      uses: actions/upload-artifact@v4
      with:
        name: integration-test-results
        path: build/test-results/integrationTest/
        retention-days: 7

  contract-tests:
    name: Contract Tests
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up JDK ${{ env.JAVA_VERSION }}
      uses: actions/setup-java@v4
      with:
        java-version: ${{ env.JAVA_VERSION }}
        distribution: 'temurin'
        cache: 'gradle'
    
    - name: Grant execute permission for gradlew
      run: chmod +x gradlew
    
    - name: Run Pact consumer tests
      run: ./gradlew contractTest --no-daemon
    
    - name: Publish Pact contracts
      if: github.event_name == 'push' && github.ref == 'refs/heads/main'
      run: ./gradlew pactPublish --no-daemon
      env:
        PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
        PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}

  security-scan:
    name: Security Scanning
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up JDK ${{ env.JAVA_VERSION }}
      uses: actions/setup-java@v4
      with:
        java-version: ${{ env.JAVA_VERSION }}
        distribution: 'temurin'
        cache: 'gradle'
    
    - name: Grant execute permission for gradlew
      run: chmod +x gradlew
    
    - name: Run OWASP Dependency Check
      run: ./gradlew dependencyCheckAnalyze --no-daemon
    
    - name: Run Snyk security scan
      uses: snyk/actions/gradle@master
      env:
        SNYK_TOKEN: ${{ secrets.SNYK_TOKEN }}
      with:
        args: --severity-threshold=high

  build-docker-image:
    name: Build & Scan Docker Image
    runs-on: ubuntu-latest
    needs: [build-and-test-monolith, integration-tests-microservices, security-scan]
    if: github.event_name == 'push' && github.ref == 'refs/heads/main'
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up JDK ${{ env.JAVA_VERSION }}
      uses: actions/setup-java@v4
      with:
        java-version: ${{ env.JAVA_VERSION }}
        distribution: 'temurin'
        cache: 'gradle'
    
    - name: Grant execute permission for gradlew
      run: chmod +x gradlew
    
    - name: Build JAR
      run: ./gradlew build -x test --no-daemon
    
    - name: Set up Docker Buildx
      uses: docker/setup-buildx-action@v3
    
    - name: Login to Docker Hub
      uses: docker/login-action@v3
      with:
        username: ${{ secrets.DOCKERHUB_USERNAME }}
        password: ${{ secrets.DOCKERHUB_TOKEN }}
    
    - name: Build and push Docker image
      uses: docker/build-push-action@v5
      with:
        context: .
        file: ./Dockerfile.monolith
        push: true
        tags: |
          ${{ secrets.DOCKERHUB_USERNAME }}/myapp:latest
          ${{ secrets.DOCKERHUB_USERNAME }}/myapp:${{ github.sha }}
        cache-from: type=registry,ref=${{ secrets.DOCKERHUB_USERNAME }}/myapp:buildcache
        cache-to: type=registry,ref=${{ secrets.DOCKERHUB_USERNAME }}/myapp:buildcache,mode=max
    
    - name: Run Trivy vulnerability scanner
      uses: aquasecurity/trivy-action@master
      with:
        image-ref: ${{ secrets.DOCKERHUB_USERNAME }}/myapp:${{ github.sha }}
        format: 'sarif'
        output: 'trivy-results.sarif'
        severity: 'CRITICAL,HIGH'
    
    - name: Upload Trivy results to GitHub Security
      uses: github/codeql-action/upload-sarif@v3
      with:
        sarif_file: 'trivy-results.sarif'

  deploy:
    name: Deploy to Production
    runs-on: ubuntu-latest
    needs: build-docker-image
    if: github.event_name == 'push' && github.ref == 'refs/heads/main'
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Configure AWS credentials
      uses: aws-actions/configure-aws-credentials@v4
      with:
        aws-access-key-id: ${{ secrets.AWS_ACCESS_KEY_ID }}
        aws-secret-access-key: ${{ secrets.AWS_SECRET_ACCESS_KEY }}
        aws-region: us-east-1
    
    - name: Deploy to ECS
      run: |
        aws ecs update-service \
          --cluster production-cluster \
          --service myapp-service \
          --force-new-deployment
```

### Flutter + Melos Projects

```yaml
name: Flutter + Melos CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  FLUTTER_VERSION: '3.24.x'

jobs:
  analyze-and-test:
    name: Analyze & Test
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Flutter
      uses: subosito/flutter-action@v2
      with:
        flutter-version: ${{ env.FLUTTER_VERSION }}
        cache: true
    
    - name: Get dependencies
      run: melos bootstrap
    
    - name: Run analyzer
      run: melos analyze
    
    - name: Run format check
      run: melos format --set-exit-if-changed
    
    - name: Run linter
      run: melos lint
    
    - name: Run unit tests
      run: melos test
    
    - name: Generate coverage report
      run: melos coverage
    
    - name: Upload coverage to Codecov
      uses: codecov/codecov-action@v4
      with:
        files: ./coverage/lcov.info
        flags: flutter-unittests
        name: codecov-flutter

  widget-tests:
    name: Widget Tests
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Flutter
      uses: subosito/flutter-action@v2
      with:
        flutter-version: ${{ env.FLUTTER_VERSION }}
        cache: true
    
    - name: Get dependencies
      run: melos bootstrap
    
    - name: Run widget tests
      run: melos test:widget

  integration-tests:
    name: Integration Tests
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Flutter
      uses: subosito/flutter-action@v2
      with:
        flutter-version: ${{ env.FLUTTER_VERSION }}
        cache: true
    
    - name: Get dependencies
      run: melos bootstrap
    
    - name: Run integration tests
      run: melos test:integration

  build-web:
    name: Build Web
    runs-on: ubuntu-latest
    needs: [analyze-and-test, widget-tests]
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Flutter
      uses: subosito/flutter-action@v2
      with:
        flutter-version: ${{ env.FLUTTER_VERSION }}
        cache: true
    
    - name: Get dependencies
      run: melos bootstrap
    
    - name: Build web
      run: melos build:web
    
    - name: Archive web build
      uses: actions/upload-artifact@v4
      with:
        name: flutter-web-build
        path: apps/web_app/build/web/
        retention-days: 7

  build-mobile:
    name: Build Mobile
    runs-on: ubuntu-latest
    needs: [analyze-and-test, widget-tests]
    
    strategy:
      matrix:
        platform: [android, ios]
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Flutter
      uses: subosito/flutter-action@v2
      with:
        flutter-version: ${{ env.FLUTTER_VERSION }}
        cache: true
    
    - name: Get dependencies
      run: melos bootstrap
    
    - name: Build ${{ matrix.platform }}
      run: melos build:mobile -- --${{ matrix.platform }}
    
    - name: Archive ${{ matrix.platform }} build
      uses: actions/upload-artifact@v4
      with:
        name: flutter-${{ matrix.platform }}-build
        path: apps/mobile_app/build/${{ matrix.platform }}/
        retention-days: 7

  security-scan:
    name: Security Scanning
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Flutter
      uses: subosito/flutter-action@v2
      with:
        flutter-version: ${{ env.FLUTTER_VERSION }}
        cache: true
    
    - name: Get dependencies
      run: melos bootstrap
    
    - name: Run Snyk security scan
      uses: snyk/actions/flutter@master
      env:
        SNYK_TOKEN: ${{ secrets.SNYK_TOKEN }}
      with:
        args: --severity-threshold=high

  deploy-web:
    name: Deploy Web to Production
    runs-on: ubuntu-latest
    needs: [build-web, security-scan]
    if: github.event_name == 'push' && github.ref == 'refs/heads/main'
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Download web build
      uses: actions/download-artifact@v4
      with:
        name: flutter-web-build
        path: ./build/web
    
    - name: Configure AWS credentials
      uses: aws-actions/configure-aws-credentials@v4
      with:
        aws-access-key-id: ${{ secrets.AWS_ACCESS_KEY_ID }}
        aws-secret-access-key: ${{ secrets.AWS_SECRET_ACCESS_KEY }}
        aws-region: us-east-1
    
    - name: Deploy to S3
      run: |
        aws s3 sync ./build/web s3://my-flutter-app-bucket/ --delete
    
    - name: Invalidate CloudFront cache
      run: |
        aws cloudfront create-invalidation \
          --distribution-id ${{ secrets.CLOUDFRONT_DISTRIBUTION_ID }} \
          --paths "/*"
```

### Node.js / TypeScript Project

```yaml
name: Node.js CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  NODE_VERSION: '20.x'

jobs:
  build-and-test:
    runs-on: ubuntu-latest
    
    strategy:
      matrix:
        node-version: [18.x, 20.x]
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Setup Node.js ${{ matrix.node-version }}
      uses: actions/setup-node@v4
      with:
        node-version: ${{ matrix.node-version }}
        cache: 'npm'
    
    - name: Install dependencies
      run: npm ci
    
    - name: Lint
      run: npm run lint
    
    - name: Type check
      run: npm run type-check
    
    - name: Run tests
      run: npm test -- --coverage
    
    - name: Upload coverage
      uses: codecov/codecov-action@v3
      with:
        files: ./coverage/coverage-final.json
    
    - name: Build
      run: npm run build
    
    - name: Archive build artifacts
      uses: actions/upload-artifact@v3
      with:
        name: dist-${{ matrix.node-version }}
        path: dist/
        retention-days: 7

  security-scan:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    
    - name: Run npm audit
      run: npm audit --audit-level=moderate
    
    - name: Run Snyk security scan
      uses: snyk/actions/node@master
      env:
        SNYK_TOKEN: ${{ secrets.SNYK_TOKEN }}

  deploy:
    needs: [build-and-test, security-scan]
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Setup Node.js
      uses: actions/setup-node@v4
      with:
        node-version: '20.x'
        cache: 'npm'
    
    - name: Install dependencies
      run: npm ci
    
    - name: Build
      run: npm run build
    
    - name: Deploy to production
      env:
        DEPLOY_TOKEN: ${{ secrets.DEPLOY_TOKEN }}
      run: npm run deploy
```

### Python Project

```yaml
name: Python CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  PYTHON_VERSION: '3.11'

jobs:
  build-and-test:
    runs-on: ubuntu-latest
    
    strategy:
      matrix:
        python-version: ['3.10', '3.11', '3.12']
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Python ${{ matrix.python-version }}
      uses: actions/setup-python@v4
      with:
        python-version: ${{ matrix.python-version }}
        cache: 'pip'
    
    - name: Install dependencies
      run: |
        python -m pip install --upgrade pip
        pip install -r requirements.txt
        pip install -r requirements-dev.txt
    
    - name: Lint with flake8
      run: |
        flake8 . --count --select=E9,F63,F7,F82 --show-source --statistics
        flake8 . --count --exit-zero --max-complexity=10 --max-line-length=127 --statistics
    
    - name: Type check with mypy
      run: mypy src/
    
    - name: Run tests with pytest
      run: |
        pytest --cov=src --cov-report=xml --cov-report=html
    
    - name: Upload coverage
      uses: codecov/codecov-action@v3
      with:
        files: ./coverage.xml

  security-scan:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    
    - name: Run safety check
      run: |
        pip install safety
        safety check --json

    - name: Run bandit security linter
      run: |
        pip install bandit
        bandit -r src/ -f json -o bandit-report.json
```

### Rust Project

```yaml
name: Rust CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  CARGO_TERM_COLOR: always

jobs:
  build-and-test:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Install Rust toolchain
      uses: actions-rs/toolchain@v1
      with:
        profile: minimal
        toolchain: stable
        components: rustfmt, clippy
        override: true
    
    - name: Cache cargo registry
      uses: actions/cache@v3
      with:
        path: ~/.cargo/registry
        key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Cache cargo index
      uses: actions/cache@v3
      with:
        path: ~/.cargo/git
        key: ${{ runner.os }}-cargo-index-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Cache cargo build
      uses: actions/cache@v3
      with:
        path: target
        key: ${{ runner.os }}-cargo-build-target-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Check formatting
      run: cargo fmt -- --check
    
    - name: Run clippy
      run: cargo clippy -- -D warnings
    
    - name: Build
      run: cargo build --release --verbose
    
    - name: Run tests
      run: cargo test --verbose
    
    - name: Run doc tests
      run: cargo test --doc

  security-audit:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    
    - name: Install cargo-audit
      run: cargo install cargo-audit
    
    - name: Run security audit
      run: cargo audit
```

### Go Project

```yaml
name: Go CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  GO_VERSION: '1.21'

jobs:
  build-and-test:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up Go
      uses: actions/setup-go@v4
      with:
        go-version: ${{ env.GO_VERSION }}
        cache: true
    
    - name: Install dependencies
      run: go mod download
    
    - name: Verify dependencies
      run: go mod verify
    
    - name: Run go vet
      run: go vet ./...
    
    - name: Run staticcheck
      run: |
        go install honnef.co/go/tools/cmd/staticcheck@latest
        staticcheck ./...
    
    - name: Run tests
      run: go test -v -race -coverprofile=coverage.out ./...
    
    - name: Upload coverage
      uses: codecov/codecov-action@v3
      with:
        files: ./coverage.out
    
    - name: Build
      run: go build -v ./...

  lint:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    
    - name: Run golangci-lint
      uses: golangci/golangci-lint-action@v3
      with:
        version: latest
```

### Java/Kotlin with Gradle

```yaml
name: Java/Kotlin CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  JAVA_VERSION: '17'

jobs:
  build-and-test:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Set up JDK ${{ env.JAVA_VERSION }}
      uses: actions/setup-java@v3
      with:
        java-version: ${{ env.JAVA_VERSION }}
        distribution: 'temurin'
        cache: 'gradle'
    
    - name: Grant execute permission for gradlew
      run: chmod +x gradlew
    
    - name: Build with Gradle
      run: ./gradlew build --no-daemon
    
    - name: Run tests
      run: ./gradlew test --no-daemon
    
    - name: Run ktlint (Kotlin)
      run: ./gradlew ktlintCheck --no-daemon
    
    - name: Generate test report
      run: ./gradlew jacocoTestReport --no-daemon
    
    - name: Upload coverage
      uses: codecov/codecov-action@v3
      with:
        files: ./build/reports/jacoco/test/jacocoTestReport.xml
    
    - name: Archive build artifacts
      uses: actions/upload-artifact@v3
      with:
        name: jar-files
        path: build/libs/*.jar
```

### PHP with Composer

```yaml
name: PHP CI/CD

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  PHP_VERSION: '8.2'

jobs:
  build-and-test:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Setup PHP
      uses: shivammathur/setup-php@v2
      with:
        php-version: ${{ env.PHP_VERSION }}
        extensions: mbstring, xml, ctype, iconv, intl, pdo_sqlite
        coverage: xdebug
        tools: composer:v2
    
    - name: Get composer cache directory
      id: composer-cache
      run: echo "dir=$(composer config cache-files-dir)" >> $GITHUB_OUTPUT
    
    - name: Cache composer dependencies
      uses: actions/cache@v3
      with:
        path: ${{ steps.composer-cache.outputs.dir }}
        key: ${{ runner.os }}-composer-${{ hashFiles('**/composer.lock') }}
        restore-keys: ${{ runner.os }}-composer-
    
    - name: Install dependencies
      run: composer install --prefer-dist --no-progress
    
    - name: Run PHP CS Fixer
      run: vendor/bin/php-cs-fixer fix --dry-run --diff
    
    - name: Run PHPStan
      run: vendor/bin/phpstan analyse src tests --level=max
    
    - name: Run PHPUnit tests
      run: vendor/bin/phpunit --coverage-clover coverage.xml
    
    - name: Upload coverage
      uses: codecov/codecov-action@v3
      with:
        files: ./coverage.xml
```

## GitLab CI

### Node.js / TypeScript Project

```yaml
image: node:20

stages:
  - install
  - lint
  - test
  - build
  - security
  - deploy

cache:
  key: ${CI_COMMIT_REF_SLUG}
  paths:
    - node_modules/
    - .npm/

variables:
  npm_config_cache: "$CI_PROJECT_DIR/.npm"

install:
  stage: install
  script:
    - npm ci
  artifacts:
    paths:
      - node_modules/
    expire_in: 1 hour

lint:
  stage: lint
  dependencies:
    - install
  script:
    - npm run lint
    - npm run type-check

test:
  stage: test
  dependencies:
    - install
  script:
    - npm test -- --coverage
  coverage: '/All files[^|]*\|[^|]*\s+([\d\.]+)/'
  artifacts:
    reports:
      coverage_report:
        coverage_format: cobertura
        path: coverage/cobertura-coverage.xml

build:
  stage: build
  dependencies:
    - install
  script:
    - npm run build
  artifacts:
    paths:
      - dist/
    expire_in: 1 week

security:npm-audit:
  stage: security
  script:
    - npm audit --audit-level=moderate
  allow_failure: true

deploy:production:
  stage: deploy
  dependencies:
    - build
  script:
    - npm run deploy
  environment:
    name: production
    url: https://example.com
  only:
    - main
```

### Python Project

```yaml
image: python:3.11

stages:
  - install
  - lint
  - test
  - security
  - deploy

cache:
  key: ${CI_COMMIT_REF_SLUG}
  paths:
    - .cache/pip

variables:
  PIP_CACHE_DIR: "$CI_PROJECT_DIR/.cache/pip"

before_script:
  - python -m pip install --upgrade pip
  - pip install -r requirements.txt
  - pip install -r requirements-dev.txt

lint:flake8:
  stage: lint
  script:
    - flake8 src/ tests/

lint:mypy:
  stage: lint
  script:
    - mypy src/

test:
  stage: test
  script:
    - pytest --cov=src --cov-report=xml --cov-report=term
  coverage: '/(?i)total.*? (100(?:\.0+)?\%|[1-9]?\d(?:\.\d+)?\%)$/'
  artifacts:
    reports:
      coverage_report:
        coverage_format: cobertura
        path: coverage.xml

security:safety:
  stage: security
  script:
    - pip install safety
    - safety check --json
  allow_failure: true

security:bandit:
  stage: security
  script:
    - pip install bandit
    - bandit -r src/
  allow_failure: true

deploy:production:
  stage: deploy
  script:
    - echo "Deploying to production"
    - python deploy.py
  environment:
    name: production
  only:
    - main
```

### Rust Project

```yaml
image: rust:latest

stages:
  - check
  - test
  - build
  - security

variables:
  CARGO_HOME: $CI_PROJECT_DIR/.cargo

cache:
  key: ${CI_COMMIT_REF_SLUG}
  paths:
    - .cargo/
    - target/

check:format:
  stage: check
  script:
    - rustup component add rustfmt
    - cargo fmt -- --check

check:clippy:
  stage: check
  script:
    - rustup component add clippy
    - cargo clippy -- -D warnings

test:
  stage: test
  script:
    - cargo test --verbose
    - cargo test --doc

build:
  stage: build
  script:
    - cargo build --release --verbose
  artifacts:
    paths:
      - target/release/
    expire_in: 1 week

security:audit:
  stage: security
  script:
    - cargo install cargo-audit
    - cargo audit
  allow_failure: true
```

## Jenkins

### Declarative Pipeline for Node.js

```groovy
pipeline {
    agent any
    
    environment {
        NODE_VERSION = '20'
        npm_config_cache = 'npm-cache'
    }
    
    tools {
        nodejs "NodeJS-${NODE_VERSION}"
    }
    
    stages {
        stage('Checkout') {
            steps {
                checkout scm
            }
        }
        
        stage('Install Dependencies') {
            steps {
                sh 'npm ci'
            }
        }
        
        stage('Lint') {
            steps {
                sh 'npm run lint'
                sh 'npm run type-check'
            }
        }
        
        stage('Test') {
            steps {
                sh 'npm test -- --coverage'
            }
            post {
                always {
                    junit 'test-results/**/*.xml'
                    publishCoverage adapters: [coberturaAdapter('coverage/cobertura-coverage.xml')]
                }
            }
        }
        
        stage('Security Scan') {
            steps {
                sh 'npm audit --audit-level=moderate'
            }
        }
        
        stage('Build') {
            steps {
                sh 'npm run build'
            }
        }
        
        stage('Archive Artifacts') {
            steps {
                archiveArtifacts artifacts: 'dist/**/*', fingerprint: true
            }
        }
        
        stage('Deploy') {
            when {
                branch 'main'
            }
            steps {
                withCredentials([string(credentialsId: 'deploy-token', variable: 'DEPLOY_TOKEN')]) {
                    sh 'npm run deploy'
                }
            }
        }
    }
    
    post {
        always {
            cleanWs()
        }
        success {
            echo 'Pipeline succeeded!'
        }
        failure {
            echo 'Pipeline failed!'
            mail to: 'team@example.com',
                 subject: "Failed Pipeline: ${currentBuild.fullDisplayName}",
                 body: "Something is wrong with ${env.BUILD_URL}"
        }
    }
}
```

### Declarative Pipeline for Python

```groovy
pipeline {
    agent any
    
    environment {
        PYTHON_VERSION = '3.11'
    }
    
    stages {
        stage('Checkout') {
            steps {
                checkout scm
            }
        }
        
        stage('Setup Python') {
            steps {
                sh '''
                    python${PYTHON_VERSION} -m venv venv
                    . venv/bin/activate
                    pip install --upgrade pip
                    pip install -r requirements.txt
                    pip install -r requirements-dev.txt
                '''
            }
        }
        
        stage('Lint') {
            steps {
                sh '''
                    . venv/bin/activate
                    flake8 src/ tests/
                    mypy src/
                '''
            }
        }
        
        stage('Test') {
            steps {
                sh '''
                    . venv/bin/activate
                    pytest --cov=src --cov-report=xml --cov-report=html --junitxml=test-results/junit.xml
                '''
            }
            post {
                always {
                    junit 'test-results/junit.xml'
                    publishCoverage adapters: [coberturaAdapter('coverage.xml')]
                }
            }
        }
        
        stage('Security Scan') {
            steps {
                sh '''
                    . venv/bin/activate
                    pip install safety bandit
                    safety check
                    bandit -r src/
                '''
            }
        }
        
        stage('Deploy') {
            when {
                branch 'main'
            }
            steps {
                sh '''
                    . venv/bin/activate
                    python deploy.py
                '''
            }
        }
    }
    
    post {
        always {
            cleanWs()
        }
    }
}
```

## Azure DevOps

### Node.js Pipeline

```yaml
trigger:
  branches:
    include:
      - main
      - develop

pool:
  vmImage: 'ubuntu-latest'

variables:
  nodeVersion: '20.x'

stages:
- stage: Build
  jobs:
  - job: BuildAndTest
    steps:
    - task: NodeTool@0
      inputs:
        versionSpec: $(nodeVersion)
      displayName: 'Install Node.js'
    
    - task: Cache@2
      inputs:
        key: 'npm | "$(Agent.OS)" | package-lock.json'
        path: $(npm_config_cache)
      displayName: 'Cache npm'
    
    - script: npm ci
      displayName: 'Install dependencies'
    
    - script: npm run lint
      displayName: 'Run linter'
    
    - script: npm run type-check
      displayName: 'Type check'
    
    - script: npm test -- --coverage --ci
      displayName: 'Run tests'
    
    - task: PublishTestResults@2
      condition: succeededOrFailed()
      inputs:
        testResultsFormat: 'JUnit'
        testResultsFiles: '**/test-results/*.xml'
      displayName: 'Publish test results'
    
    - task: PublishCodeCoverageResults@1
      inputs:
        codeCoverageTool: 'Cobertura'
        summaryFileLocation: '$(System.DefaultWorkingDirectory)/coverage/cobertura-coverage.xml'
      displayName: 'Publish coverage'
    
    - script: npm run build
      displayName: 'Build'
    
    - task: PublishBuildArtifacts@1
      inputs:
        PathtoPublish: 'dist'
        ArtifactName: 'dist'
      displayName: 'Publish artifacts'

- stage: Security
  dependsOn: Build
  jobs:
  - job: SecurityScan
    steps:
    - script: npm audit --audit-level=moderate
      displayName: 'npm audit'

- stage: Deploy
  dependsOn: Security
  condition: and(succeeded(), eq(variables['Build.SourceBranch'], 'refs/heads/main'))
  jobs:
  - deployment: DeployProduction
    environment: 'production'
    strategy:
      runOnce:
        deploy:
          steps:
          - download: current
            artifact: dist
          
          - script: |
              # Deploy commands here
              echo "Deploying to production"
            displayName: 'Deploy to production'
```

## Best Practices

### Multi-Stage Builds

Use multi-stage builds to optimize Docker images and reduce build times:

```yaml
# Example for Node.js
FROM node:20-alpine AS builder
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM node:20-alpine AS production
WORKDIR /app
COPY --from=builder /app/dist ./dist
COPY --from=builder /app/node_modules ./node_modules
COPY package*.json ./
EXPOSE 3000
CMD ["node", "dist/main.js"]
```

### Parallel Execution

Run independent jobs in parallel to reduce pipeline time:

```yaml
# GitHub Actions example
jobs:
  lint:
    runs-on: ubuntu-latest
    steps: [...]
  
  test:
    runs-on: ubuntu-latest
    steps: [...]
  
  security:
    runs-on: ubuntu-latest
    steps: [...]
  
  # These run in parallel, then deploy waits for all
  deploy:
    needs: [lint, test, security]
    runs-on: ubuntu-latest
    steps: [...]
```

### Matrix Builds

Test across multiple versions:

```yaml
strategy:
  matrix:
    node-version: [18.x, 20.x, 21.x]
    os: [ubuntu-latest, windows-latest, macos-latest]
```

## Caching Strategies

### Node.js / npm

```yaml
# GitHub Actions
- uses: actions/setup-node@v4
  with:
    node-version: '20.x'
    cache: 'npm'

# GitLab CI
cache:
  key: ${CI_COMMIT_REF_SLUG}
  paths:
    - node_modules/
    - .npm/
```

### Python / pip

```yaml
# GitHub Actions
- uses: actions/setup-python@v4
  with:
    python-version: '3.11'
    cache: 'pip'

# GitLab CI
cache:
  key: ${CI_COMMIT_REF_SLUG}
  paths:
    - .cache/pip
```

### Rust / Cargo

```yaml
# GitHub Actions
- uses: actions/cache@v3
  with:
    path: |
      ~/.cargo/registry
      ~/.cargo/git
      target
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
```

### Go Modules

```yaml
# GitHub Actions
- uses: actions/setup-go@v4
  with:
    go-version: '1.21'
    cache: true
```

### Gradle

```yaml
# GitHub Actions
- uses: actions/setup-java@v3
  with:
    java-version: '17'
    distribution: 'temurin'
    cache: 'gradle'
```

## Security Scanning

### Dependency Scanning

**Node.js:**

```yaml
- name: Run npm audit
  run: npm audit --audit-level=moderate

- name: Run Snyk
  uses: snyk/actions/node@master
  env:
    SNYK_TOKEN: ${{ secrets.SNYK_TOKEN }}
```

**Python:**

```yaml
- name: Run safety check
  run: |
    pip install safety
    safety check

- name: Run bandit
  run: |
    pip install bandit
    bandit -r src/
```

**Rust:**

```yaml
- name: Run cargo audit
  run: |
    cargo install cargo-audit
    cargo audit
```

**Go:**

```yaml
- name: Run govulncheck
  run: |
    go install golang.org/x/vuln/cmd/govulncheck@latest
    govulncheck ./...
```

### SAST (Static Application Security Testing)

```yaml
# SonarQube
- name: SonarQube Scan
  uses: sonarsource/sonarqube-scan-action@master
  env:
    SONAR_TOKEN: ${{ secrets.SONAR_TOKEN }}
    SONAR_HOST_URL: ${{ secrets.SONAR_HOST_URL }}

# CodeQL
- name: Initialize CodeQL
  uses: github/codeql-action/init@v2
  with:
    languages: javascript, python

- name: Perform CodeQL Analysis
  uses: github/codeql-action/analyze@v2
```

### Container Scanning

```yaml
# Trivy
- name: Run Trivy vulnerability scanner
  uses: aquasecurity/trivy-action@master
  with:
    image-ref: 'myapp:${{ github.sha }}'
    format: 'sarif'
    output: 'trivy-results.sarif'

- name: Upload Trivy results to GitHub Security
  uses: github/codeql-action/upload-sarif@v2
  with:
    sarif_file: 'trivy-results.sarif'
```

## Docker Image Building

### Multi-Stage Build Best Practices

Multi-stage builds optimize Docker images by separating build-time dependencies from runtime dependencies:

```dockerfile
# Spring Boot + Kotlin multi-stage build
FROM eclipse-temurin:21-jdk-alpine AS builder
WORKDIR /app
COPY gradle/ gradle/
COPY gradlew build.gradle.kts settings.gradle.kts ./
RUN chmod +x gradlew && ./gradlew dependencies --no-daemon
COPY . .
RUN ./gradlew build -x test --no-daemon

FROM eclipse-temurin:21-jre-alpine AS production
WORKDIR /app
# Copy only the built JAR from builder stage
COPY --from=builder /app/build/libs/*.jar app.jar
# Create non-root user for security
RUN addgroup -g 1000 appuser && adduser -D -u 1000 -G appuser appuser
USER appuser
EXPOSE 8080
ENTRYPOINT ["java", "-jar", "app.jar"]
```

```dockerfile
# Flutter web multi-stage build
FROM node:20-alpine AS builder
WORKDIR /app
RUN npm install -g flutter_web_build
COPY . .
RUN flutter pub get
RUN flutter build web --release

FROM nginx:alpine AS production
COPY --from=builder /app/build/web /usr/share/nginx/html
COPY nginx.conf /etc/nginx/nginx.conf
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
```

### Docker Image Scanning in CI/CD

**Trivy Scanning:**

```yaml
- name: Run Trivy vulnerability scanner
  uses: aquasecurity/trivy-action@master
  with:
    image-ref: 'myapp:${{ github.sha }}'
    format: 'sarif'
    output: 'trivy-results.sarif'
    severity: 'CRITICAL,HIGH'
    exit-code: '1'  # Fail on vulnerabilities

- name: Upload Trivy results
  uses: github/codeql-action/upload-sarif@v3
  with:
    sarif_file: 'trivy-results.sarif'
```

**Snyk Container Scanning:**

```yaml
- name: Build Docker image
  run: docker build -t myapp:${{ github.sha }} .

- name: Run Snyk container scan
  uses: snyk/actions/docker@master
  env:
    SNYK_TOKEN: ${{ secrets.SNYK_TOKEN }}
  with:
    image: myapp:${{ github.sha }}
    args: --severity-threshold=high --file=Dockerfile
```

**Grype Scanning:**

```yaml
- name: Run Grype vulnerability scanner
  uses: anchore/scan-action@v3
  with:
    image: myapp:${{ github.sha }}
    fail-build: true
    severity-cutoff: high
```

### Docker Build Optimization

```yaml
- name: Set up Docker Buildx
  uses: docker/setup-buildx-action@v3

- name: Build and push with caching
  uses: docker/build-push-action@v5
  with:
    context: .
    push: true
    tags: myapp:latest,myapp:${{ github.sha }}
    # Use registry cache for faster builds
    cache-from: type=registry,ref=myapp:buildcache
    cache-to: type=registry,ref=myapp:buildcache,mode=max
    # Build for multiple platforms
    platforms: linux/amd64,linux/arm64
```

## Helm Chart Linting and Testing

### Helm Chart Linting

```yaml
- name: Lint Helm charts
  run: |
    helm lint ./helm/charts/myapp
    helm lint ./helm/charts/myapp --strict

- name: Template validation
  run: |
    helm template myapp ./helm/charts/myapp \
      --values ./helm/values.yaml \
      --debug
```

### Chart Testing (ct) Integration

```yaml
- name: Set up chart-testing
  uses: helm/chart-testing-action@v2.6.1

- name: List changed charts
  id: list-changed
  run: |
    changed=$(ct list-changed --target-branch main)
    if [[ -n "$changed" ]]; then
      echo "changed=true" >> $GITHUB_OUTPUT
    fi

- name: Lint changed charts
  run: ct lint --target-branch main

- name: Create kind cluster
  uses: helm/kind-action@v1.7.0
  if: steps.list-changed.outputs.changed == 'true'

- name: Test changed charts
  run: ct install --target-branch main
```

### Helm Unit Testing

```yaml
- name: Install helm-unittest plugin
  run: helm plugin install https://github.com/helm-unittest/helm-unittest

- name: Run Helm unit tests
  run: helm unittest ./helm/charts/myapp -t 'tests/**/*.yaml'
```

### Complete Helm CI/CD Workflow

```yaml
name: Helm Chart CI/CD

on:
  push:
    branches: [ main, develop ]
    paths:
      - 'helm/charts/**'
  pull_request:
    branches: [ main ]
    paths:
      - 'helm/charts/**'

jobs:
  lint-and-test:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
      with:
        fetch-depth: 0
    
    - name: Set up Helm
      uses: azure/setup-helm@v3
      with:
        version: 'v3.13.0'
    
    - name: Add Helm repositories
      run: |
        helm repo add stable https://charts.helm.sh/stable
        helm repo add bitnami https://charts.bitnami.com/bitnami
        helm repo update
    
    - name: Lint Helm charts
      run: |
        for chart in helm/charts/*/; do
          echo "Linting $chart"
          helm lint "$chart" --strict
        done
    
    - name: Set up chart-testing
      uses: helm/chart-testing-action@v2.6.1
    
    - name: Lint changed charts
      run: ct lint --target-branch main
    
    - name: Install helm-unittest
      run: helm plugin install https://github.com/helm-unittest/helm-unittest
    
    - name: Run unit tests
      run: |
        for chart in helm/charts/*/; do
          echo "Testing $chart"
          helm unittest "$chart" -t 'tests/**/*.yaml'
        done
    
    - name: Create kind cluster
      uses: helm/kind-action@v1.7.0
    
    - name: Test chart installation
      run: ct install --target-branch main
    
    - name: Validate chart values
      run: |
        for chart in helm/charts/*/; do
          helm template test "$chart" \
            --values "$chart/values.yaml" \
            --values "$chart/values-prod.yaml" > /dev/null
        done

  security-scan:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Scan Helm charts for security issues
      run: |
        # Check for hardcoded secrets
        grep -r "password:" helm/charts/ && exit 1 || true
        grep -r "apiKey:" helm/charts/ && exit 1 || true
        grep -r "secret:" helm/charts/ && exit 1 || true
    
    - name: Validate RBAC configurations
      run: |
        for chart in helm/charts/*/; do
          helm template test "$chart" | \
            grep -E "kind: (Role|ClusterRole|RoleBinding|ClusterRoleBinding)" || true
        done
```

## Multi-Tenant Testing

### Schema Isolation in CI

```yaml
- name: Run multi-tenant tests
  run: ./gradlew test -Dtest.type=multi-tenant --no-daemon
  env:
    # Create separate schemas for each test
    SPRING_JPA_HIBERNATE_DDL_AUTO: create-drop
    SPRING_DATASOURCE_URL: jdbc:postgresql://localhost:5432/test_db
    # Enable multi-tenant mode
    MULTI_TENANT_ENABLED: 'true'
    TENANT_ISOLATION_STRATEGY: 'schema-per-tenant'
```

### Test Data Management

```yaml
- name: Prepare test data
  run: |
    # Create test tenants
    psql -h localhost -U postgres -d test_db -c "
      CREATE SCHEMA tenant_1;
      CREATE SCHEMA tenant_2;
      CREATE SCHEMA tenant_3;
    "
    
    # Load test fixtures
    ./gradlew loadTestFixtures --no-daemon

- name: Run integration tests with multiple tenants
  run: ./gradlew integrationTest --no-daemon
  env:
    TEST_TENANTS: 'tenant_1,tenant_2,tenant_3'
```

## Contract Testing

### Pact Consumer-Driven Contracts

```yaml
- name: Run Pact consumer tests
  run: ./gradlew contractTest --no-daemon

- name: Publish Pact contracts to broker
  if: github.event_name == 'push' && github.ref == 'refs/heads/main'
  run: ./gradlew pactPublish --no-daemon
  env:
    PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
    PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}
    PACT_CONSUMER_VERSION: ${{ github.sha }}
```

### Spring Cloud Contract

```yaml
- name: Run Spring Cloud Contract tests
  run: ./gradlew contractTest --no-daemon

- name: Generate contract stubs
  run: ./gradlew generateClientStubs --no-daemon

- name: Publish stubs to artifact repository
  if: github.event_name == 'push' && github.ref == 'refs/heads/main'
  run: ./gradlew publishStubs --no-daemon
```

## Deployment Automation

### Environment Configuration

```yaml
# GitHub Actions - Multiple environments
deploy-staging:
  runs-on: ubuntu-latest
  environment:
    name: staging
    url: https://staging.example.com
  steps:
    - name: Deploy to staging
      run: ./deploy.sh staging

deploy-production:
  needs: deploy-staging
  runs-on: ubuntu-latest
  environment:
    name: production
    url: https://example.com
  steps:
    - name: Deploy to production
      run: ./deploy.sh production
```

### Secrets Management

```yaml
# Using secrets in GitHub Actions
- name: Deploy
  env:
    API_KEY: ${{ secrets.API_KEY }}
    DATABASE_URL: ${{ secrets.DATABASE_URL }}
    AWS_ACCESS_KEY_ID: ${{ secrets.AWS_ACCESS_KEY_ID }}
    AWS_SECRET_ACCESS_KEY: ${{ secrets.AWS_SECRET_ACCESS_KEY }}
  run: ./deploy.sh
```

### Docker Build and Push

```yaml
- name: Set up Docker Buildx
  uses: docker/setup-buildx-action@v2

- name: Login to Docker Hub
  uses: docker/login-action@v2
  with:
    username: ${{ secrets.DOCKERHUB_USERNAME }}
    password: ${{ secrets.DOCKERHUB_TOKEN }}

- name: Build and push
  uses: docker/build-push-action@v4
  with:
    context: .
    push: true
    tags: |
      myapp:latest
      myapp:${{ github.sha }}
    cache-from: type=registry,ref=myapp:buildcache
    cache-to: type=registry,ref=myapp:buildcache,mode=max
```

### Kubernetes Deployment

```yaml
- name: Set up kubectl
  uses: azure/setup-kubectl@v3

- name: Configure kubectl
  run: |
    echo "${{ secrets.KUBE_CONFIG }}" | base64 -d > kubeconfig
    export KUBECONFIG=kubeconfig

- name: Deploy to Kubernetes
  run: |
    kubectl set image deployment/myapp myapp=myapp:${{ github.sha }}
    kubectl rollout status deployment/myapp
```

### AWS Deployment

```yaml
- name: Configure AWS credentials
  uses: aws-actions/configure-aws-credentials@v2
  with:
    aws-access-key-id: ${{ secrets.AWS_ACCESS_KEY_ID }}
    aws-secret-access-key: ${{ secrets.AWS_SECRET_ACCESS_KEY }}
    aws-region: us-east-1

- name: Deploy to ECS
  run: |
    aws ecs update-service --cluster my-cluster --service my-service --force-new-deployment
```

## Artifact Storage

### GitHub Actions

```yaml
- name: Upload build artifacts
  uses: actions/upload-artifact@v3
  with:
    name: build-artifacts
    path: |
      dist/
      build/
    retention-days: 7

- name: Download artifacts
  uses: actions/download-artifact@v3
  with:
    name: build-artifacts
```

### GitLab CI

```yaml
build:
  script:
    - npm run build
  artifacts:
    paths:
      - dist/
    expire_in: 1 week

deploy:
  dependencies:
    - build
  script:
    - ./deploy.sh
```

## Code Quality Checks

### SonarQube Integration

```yaml
# GitHub Actions
- name: SonarQube Scan
  uses: sonarsource/sonarqube-scan-action@master
  env:
    SONAR_TOKEN: ${{ secrets.SONAR_TOKEN }}
    SONAR_HOST_URL: ${{ secrets.SONAR_HOST_URL }}
  with:
    args: >
      -Dsonar.projectKey=my-project
      -Dsonar.sources=src
      -Dsonar.tests=tests
      -Dsonar.javascript.lcov.reportPaths=coverage/lcov.info

- name: SonarQube Quality Gate check
  uses: sonarsource/sonarqube-quality-gate-action@master
  timeout-minutes: 5
  env:
    SONAR_TOKEN: ${{ secrets.SONAR_TOKEN }}
```

### ESLint with Annotations

```yaml
- name: Run ESLint
  run: npm run lint -- --format=json --output-file=eslint-report.json
  continue-on-error: true

- name: Annotate code with ESLint results
  uses: ataylorme/eslint-annotate-action@v2
  with:
    repo-token: ${{ secrets.GITHUB_TOKEN }}
    report-json: eslint-report.json
```

## Notifications

### Slack Notifications

```yaml
- name: Slack Notification on Success
  if: success()
  uses: rtCamp/action-slack-notify@v2
  env:
    SLACK_WEBHOOK: ${{ secrets.SLACK_WEBHOOK }}
    SLACK_CHANNEL: deployments
    SLACK_COLOR: good
    SLACK_MESSAGE: 'Deployment succeeded :rocket:'
    SLACK_TITLE: Deployment Status

- name: Slack Notification on Failure
  if: failure()
  uses: rtCamp/action-slack-notify@v2
  env:
    SLACK_WEBHOOK: ${{ secrets.SLACK_WEBHOOK }}
    SLACK_CHANNEL: deployments
    SLACK_COLOR: danger
    SLACK_MESSAGE: 'Deployment failed :x:'
    SLACK_TITLE: Deployment Status
```

### Email Notifications (Jenkins)

```groovy
post {
    failure {
        mail to: 'team@example.com',
             subject: "Failed Pipeline: ${currentBuild.fullDisplayName}",
             body: "Build failed. Check console output at ${env.BUILD_URL}"
    }
    success {
        mail to: 'team@example.com',
             subject: "Successful Pipeline: ${currentBuild.fullDisplayName}",
             body: "Build succeeded!"
    }
}
```

## Performance Optimization Tips

1. **Use caching aggressively** - Cache dependencies, build artifacts, and Docker layers
2. **Run jobs in parallel** - Execute independent stages simultaneously
3. **Use matrix builds wisely** - Only test critical version combinations
4. **Optimize Docker builds** - Use multi-stage builds and layer caching
5. **Skip unnecessary steps** - Use conditional execution based on changed files
6. **Use self-hosted runners** - For better performance and cost control
7. **Minimize artifact size** - Only store necessary files
8. **Use incremental builds** - Build only what changed when possible

## Troubleshooting

### Common Issues

**Slow builds:**

- Enable caching for dependencies
- Use parallel execution
- Optimize Docker layer caching
- Consider self-hosted runners

**Flaky tests:**

- Increase timeouts
- Add retry logic
- Fix non-deterministic tests
- Use test isolation

**Out of memory:**

- Increase runner resources
- Optimize build process
- Split large jobs
- Clean up artifacts

**Authentication failures:**

- Verify secrets are set correctly
- Check token expiration
- Ensure proper permissions
- Rotate credentials if compromised

## CI/CD Examples

### Example Directory Structure

Create a `ci-examples/` directory in your repository with the following structure:

```
ci-examples/
├── github-actions/
│   ├── spring-boot-kotlin.yml
│   ├── flutter-melos.yml
│   ├── docker-build-scan.yml
│   ├── helm-chart-testing.yml
│   └── multi-tenant-testing.yml
├── gitlab-ci/
│   ├── spring-boot-kotlin.yml
│   ├── flutter-melos.yml
│   └── docker-build-scan.yml
├── jenkins/
│   ├── Jenkinsfile.spring-boot
│   ├── Jenkinsfile.flutter
│   └── Jenkinsfile.docker
└── README.md
```

### Monolith Mode for Unit Tests

**Benefits:**

- Faster test execution (single JVM process)
- Simpler debugging (single log stream)
- Lower resource usage
- Easier CI/CD setup

**Configuration:**

```yaml
# .github/workflows/unit-tests.yml
- name: Run unit tests (Monolith Mode)
  run: ./gradlew test -Dspring.profiles.active=local --no-daemon
  env:
    DEPLOYMENT_MODE: monolith
    SPRING_PROFILES_ACTIVE: local
```

### Microservices Mode for Integration Tests

**Benefits:**

- Tests production-like deployment
- Validates inter-service communication
- Tests Kafka event handling
- Validates distributed tracing

**Configuration:**

```yaml
# .github/workflows/integration-tests.yml
- name: Run integration tests (Microservices Mode)
  run: ./gradlew integrationTest -Dspring.profiles.active=ci --no-daemon
  env:
    DEPLOYMENT_MODE: microservices
    SPRING_PROFILES_ACTIVE: ci
    KAFKA_BOOTSTRAP_SERVERS: localhost:9092
```

### Matrix Build Strategy

Test across multiple configurations efficiently:

```yaml
strategy:
  matrix:
    java-version: ['17', '21']
    gradle-version: ['8.x']
    os: [ubuntu-latest]
  fail-fast: false  # Continue testing other versions if one fails

steps:
- name: Set up JDK ${{ matrix.java-version }}
  uses: actions/setup-java@v4
  with:
    java-version: ${{ matrix.java-version }}
    distribution: 'temurin'
    cache: 'gradle'
```

### Caching Strategy for Faster Builds

```yaml
# Gradle cache
- uses: actions/setup-java@v4
  with:
    java-version: '21'
    distribution: 'temurin'
    cache: 'gradle'

# Docker layer caching
- uses: docker/build-push-action@v5
  with:
    cache-from: type=registry,ref=myapp:buildcache
    cache-to: type=registry,ref=myapp:buildcache,mode=max

# npm cache
- uses: actions/setup-node@v4
  with:
    node-version: '20.x'
    cache: 'npm'

# Flutter cache
- uses: subosito/flutter-action@v2
  with:
    flutter-version: '3.24.x'
    cache: true
```

### Conditional Deployment

Deploy only on main branch and after all checks pass:

```yaml
deploy:
  needs: [build-and-test, security-scan, contract-tests]
  runs-on: ubuntu-latest
  if: |
    github.event_name == 'push' &&
    github.ref == 'refs/heads/main' &&
    success()
  
  steps:
    - name: Deploy to production
      run: ./deploy.sh production
```

### Artifact Management

```yaml
# Upload artifacts
- name: Upload build artifacts
  uses: actions/upload-artifact@v4
  with:
    name: build-${{ matrix.java-version }}
    path: build/libs/*.jar
    retention-days: 7

# Download artifacts in dependent job
- name: Download artifacts
  uses: actions/download-artifact@v4
  with:
    name: build-21
    path: ./build/libs/
```

### Secrets Management Best Practices

```yaml
# Use GitHub Secrets for sensitive data
- name: Deploy with secrets
  env:
    AWS_ACCESS_KEY_ID: ${{ secrets.AWS_ACCESS_KEY_ID }}
    AWS_SECRET_ACCESS_KEY: ${{ secrets.AWS_SECRET_ACCESS_KEY }}
    DATABASE_PASSWORD: ${{ secrets.DATABASE_PASSWORD }}
    DOCKER_TOKEN: ${{ secrets.DOCKERHUB_TOKEN }}
  run: ./deploy.sh

# Use environment-specific secrets
- name: Deploy to staging
  environment:
    name: staging
  env:
    DEPLOY_URL: ${{ secrets.STAGING_DEPLOY_URL }}
  run: ./deploy.sh staging

- name: Deploy to production
  environment:
    name: production
  env:
    DEPLOY_URL: ${{ secrets.PRODUCTION_DEPLOY_URL }}
  run: ./deploy.sh production
```

### Notification and Reporting

```yaml
# Slack notifications
- name: Notify Slack on success
  if: success()
  uses: rtCamp/action-slack-notify@v2
  env:
    SLACK_WEBHOOK: ${{ secrets.SLACK_WEBHOOK }}
    SLACK_MESSAGE: 'Build succeeded! Deployed to production.'
    SLACK_COLOR: good

- name: Notify Slack on failure
  if: failure()
  uses: rtCamp/action-slack-notify@v2
  env:
    SLACK_WEBHOOK: ${{ secrets.SLACK_WEBHOOK }}
    SLACK_MESSAGE: 'Build failed! Check logs for details.'
    SLACK_COLOR: danger

# Test report publishing
- name: Publish test results
  if: always()
  uses: EnricoMi/publish-unit-test-result-action@v2
  with:
    files: build/test-results/**/*.xml
    check_name: Test Results
```

### Performance Monitoring

```yaml
# Track build time
- name: Record build time
  run: |
    echo "Build completed in $(date -d @$SECONDS -u +%H:%M:%S)"

# Monitor artifact size
- name: Check artifact size
  run: |
    du -sh build/libs/*.jar
    if [ $(du -s build/libs/*.jar | cut -f1) -gt 500000 ]; then
      echo "Warning: JAR size exceeds 500MB"
    fi

# Track test coverage
- name: Comment PR with coverage
  if: github.event_name == 'pull_request'
  uses: romeovs/lcov-reporter-action@v0.3.1
  with:
    lcov-file: ./coverage/lcov.info
```
