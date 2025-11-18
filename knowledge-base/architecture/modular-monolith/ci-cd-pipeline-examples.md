# CI/CD Pipeline Examples: Monolith and Microservices Stages

## Overview

This document provides CI/CD pipeline examples showing how to test in monolith mode for unit tests and microservices mode for integration tests.

## GitHub Actions Pipeline

### Complete Pipeline

```yaml
# .github/workflows/ci-cd.yml
name: CI/CD Pipeline

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main, develop ]

env:
  REGISTRY: ghcr.io
  IMAGE_NAME: ${{ github.repository }}

jobs:
  # Stage 1: Unit Tests (Monolith Mode)
  unit-tests:
    name: Unit Tests
    runs-on: ubuntu-latest
    
    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_DB: enterprise_test
          POSTGRES_USER: test
          POSTGRES_PASSWORD: test
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 5432:5432
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Set up JDK 21
        uses: actions/setup-java@v4
        with:
          java-version: '21'
          distribution: 'temurin'
          cache: gradle
      
      - name: Run unit tests (Monolith Mode)
        env:
          SPRING_PROFILES_ACTIVE: ci
          TEST_TYPE: unit
        run: |
          ./gradlew test \
            --tests "*UnitTest" \
            -Dspring.profiles.active=ci \
            -Dtest.type=unit \
            > test-results.log 2>&1
      
      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: unit-test-results
          path: build/test-results/
      
      - name: Publish test report
        if: always()
        uses: dorny/test-reporter@v1
        with:
          name: Unit Test Results
          path: 'build/test-results/test/*.xml'
          reporter: 'java-junit'

  # Stage 2: Component Tests (Monolith Mode)
  component-tests:
    name: Component Tests
    runs-on: ubuntu-latest
    needs: unit-tests
    
    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_DB: enterprise_test
          POSTGRES_USER: test
          POSTGRES_PASSWORD: test
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 5432:5432
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Set up JDK 21
        uses: actions/setup-java@v4
        with:
          java-version: '21'
          distribution: 'temurin'
          cache: gradle
      
      - name: Run component tests (Monolith Mode)
        env:
          SPRING_PROFILES_ACTIVE: ci
          TEST_TYPE: component
        run: |
          ./gradlew test \
            --tests "*ComponentTest" \
            -Dspring.profiles.active=ci \
            -Dtest.type=component \
            > component-test-results.log 2>&1
      
      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: component-test-results
          path: build/test-results/

  # Stage 3: Code Quality
  code-quality:
    name: Code Quality
    runs-on: ubuntu-latest
    needs: unit-tests
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Set up JDK 21
        uses: actions/setup-java@v4
        with:
          java-version: '21'
          distribution: 'temurin'
          cache: gradle
      
      - name: Run SonarQube analysis
        env:
          SONAR_TOKEN: ${{ secrets.SONAR_TOKEN }}
        run: |
          ./gradlew sonarqube \
            -Dsonar.projectKey=enterprise-platform \
            -Dsonar.host.url=https://sonarqube.example.com \
            -Dsonar.login=$SONAR_TOKEN

  # Stage 4: Build Docker Image
  build-image:
    name: Build Docker Image
    runs-on: ubuntu-latest
    needs: [ unit-tests, component-tests, code-quality ]
    permissions:
      contents: read
      packages: write
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Set up Docker Buildx
        uses: docker/setup-buildx-action@v3
      
      - name: Log in to Container Registry
        uses: docker/login-action@v3
        with:
          registry: ${{ env.REGISTRY }}
          username: ${{ github.actor }}
          password: ${{ secrets.GITHUB_TOKEN }}
      
      - name: Extract metadata
        id: meta
        uses: docker/metadata-action@v5
        with:
          images: ${{ env.REGISTRY }}/${{ env.IMAGE_NAME }}
          tags: |
            type=ref,event=branch
            type=semver,pattern={{version}}
            type=semver,pattern={{major}}.{{minor}}
            type=sha
      
      - name: Build and push Docker image
        uses: docker/build-push-action@v5
        with:
          context: .
          push: ${{ github.event_name != 'pull_request' }}
          tags: ${{ steps.meta.outputs.tags }}
          labels: ${{ steps.meta.outputs.labels }}
          cache-from: type=gha
          cache-to: type=gha,mode=max

  # Stage 5: Integration Tests (Microservices Mode)
  integration-tests:
    name: Integration Tests
    runs-on: ubuntu-latest
    needs: build-image
    if: github.event_name == 'push' || github.event.pull_request.draft == false
    
    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_DB: enterprise_test
          POSTGRES_USER: test
          POSTGRES_PASSWORD: test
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
          KAFKA_ADVERTISED_LISTENERS: PLAINTEXT://kafka:9092
          KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR: 1
        ports:
          - 9092:9092
      
      redis:
        image: redis:7
        options: >-
          --health-cmd "redis-cli ping"
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 6379:6379
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Set up JDK 21
        uses: actions/setup-java@v4
        with:
          java-version: '21'
          distribution: 'temurin'
          cache: gradle
      
      - name: Run integration tests (Microservices Mode)
        env:
          SPRING_PROFILES_ACTIVE: staging
          TEST_TYPE: integration
          KAFKA_BROKERS: kafka:9092
          REDIS_HOST: redis
        run: |
          ./gradlew integrationTest \
            --tests "*IntegrationTest" \
            -Dspring.profiles.active=staging \
            -Dtest.type=integration \
            > integration-test-results.log 2>&1
      
      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: integration-test-results
          path: build/test-results/

  # Stage 6: Contract Tests
  contract-tests:
    name: Contract Tests
    runs-on: ubuntu-latest
    needs: build-image
    if: github.event_name == 'push' || github.event.pull_request.draft == false
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Set up JDK 21
        uses: actions/setup-java@v4
        with:
          java-version: '21'
          distribution: 'temurin'
          cache: gradle
      
      - name: Run contract tests
        run: |
          ./gradlew contractTest \
            > contract-test-results.log 2>&1
      
      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: contract-test-results
          path: build/test-results/

  # Stage 7: E2E Tests (Microservices Mode)
  e2e-tests:
    name: E2E Tests
    runs-on: ubuntu-latest
    needs: [ integration-tests, contract-tests ]
    if: github.event_name == 'push'
    
    services:
      postgres:
        image: postgres:16
        env:
          POSTGRES_DB: enterprise_test
          POSTGRES_USER: test
          POSTGRES_PASSWORD: test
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
          KAFKA_ADVERTISED_LISTENERS: PLAINTEXT://kafka:9092
          KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR: 1
        ports:
          - 9092:9092
      
      redis:
        image: redis:7
        options: >-
          --health-cmd "redis-cli ping"
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 6379:6379
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Set up JDK 21
        uses: actions/setup-java@v4
        with:
          java-version: '21'
          distribution: 'temurin'
          cache: gradle
      
      - name: Run E2E tests (Microservices Mode)
        env:
          SPRING_PROFILES_ACTIVE: staging
          TEST_TYPE: e2e
        run: |
          ./gradlew e2eTest \
            --tests "*E2ETest" \
            -Dspring.profiles.active=staging \
            -Dtest.type=e2e \
            > e2e-test-results.log 2>&1
      
      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: e2e-test-results
          path: build/test-results/

  # Stage 8: Deploy to Staging
  deploy-staging:
    name: Deploy to Staging
    runs-on: ubuntu-latest
    needs: e2e-tests
    if: github.ref == 'refs/heads/main' && github.event_name == 'push'
    environment:
      name: staging
      url: https://staging.example.com
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Deploy to staging
        env:
          DEPLOY_KEY: ${{ secrets.STAGING_DEPLOY_KEY }}
          DEPLOY_HOST: staging.example.com
        run: |
          mkdir -p ~/.ssh
          echo "$DEPLOY_KEY" > ~/.ssh/deploy_key
          chmod 600 ~/.ssh/deploy_key
          ssh -i ~/.ssh/deploy_key deploy@$DEPLOY_HOST \
            "cd /opt/enterprise-platform && \
             docker-compose -f docker-compose.microservices.yml pull && \
             docker-compose -f docker-compose.microservices.yml up -d"
      
      - name: Run smoke tests
        run: |
          ./gradlew smokeTest \
            -Dspring.profiles.active=staging \
            > smoke-test-results.log 2>&1

  # Stage 9: Deploy to Production
  deploy-production:
    name: Deploy to Production
    runs-on: ubuntu-latest
    needs: deploy-staging
    if: github.ref == 'refs/heads/main' && github.event_name == 'push'
    environment:
      name: production
      url: https://example.com
    
    steps:
      - uses: actions/checkout@v4
      
      - name: Deploy to production
        env:
          DEPLOY_KEY: ${{ secrets.PROD_DEPLOY_KEY }}
          DEPLOY_HOST: prod.example.com
        run: |
          mkdir -p ~/.ssh
          echo "$DEPLOY_KEY" > ~/.ssh/deploy_key
          chmod 600 ~/.ssh/deploy_key
          ssh -i ~/.ssh/deploy_key deploy@$DEPLOY_HOST \
            "cd /opt/enterprise-platform && \
             docker-compose -f docker-compose.microservices.yml pull && \
             docker-compose -f docker-compose.microservices.yml up -d"
      
      - name: Verify deployment
        run: |
          curl -f https://example.com/health || exit 1
```

## Pipeline Stages Explained

### Stage 1: Unit Tests (Monolith Mode)

- **Duration**: 2-3 minutes
- **Profile**: `ci` (monolith mode)
- **Purpose**: Fast feedback on code changes
- **Parallelization**: Can run in parallel with other stages

### Stage 2: Component Tests (Monolith Mode)

- **Duration**: 3-5 minutes
- **Profile**: `ci` (monolith mode)
- **Purpose**: Verify module functionality
- **Depends on**: Unit tests pass

### Stage 3: Code Quality

- **Duration**: 2-3 minutes
- **Purpose**: SonarQube analysis
- **Parallelization**: Can run in parallel with component tests

### Stage 4: Build Docker Image

- **Duration**: 5-10 minutes
- **Purpose**: Build and push Docker image
- **Depends on**: All previous stages pass

### Stage 5: Integration Tests (Microservices Mode)

- **Duration**: 10-15 minutes
- **Profile**: `staging` (microservices mode)
- **Purpose**: Test service-to-service communication
- **Services**: PostgreSQL, Kafka, Redis

### Stage 6: Contract Tests

- **Duration**: 5-10 minutes
- **Purpose**: Verify service contracts
- **Parallelization**: Can run in parallel with integration tests

### Stage 7: E2E Tests (Microservices Mode)

- **Duration**: 15-20 minutes
- **Profile**: `staging` (microservices mode)
- **Purpose**: Test complete user workflows
- **Depends on**: Integration and contract tests pass

### Stage 8: Deploy to Staging

- **Duration**: 5-10 minutes
- **Purpose**: Deploy to staging environment
- **Depends on**: E2E tests pass

### Stage 9: Deploy to Production

- **Duration**: 5-10 minutes
- **Purpose**: Deploy to production environment
- **Depends on**: Staging deployment successful

## Pipeline Execution Time

```
Total Pipeline Time: ~60-90 minutes

Parallel Execution:
- Unit Tests (2-3 min)
- Component Tests (3-5 min) - depends on unit tests
- Code Quality (2-3 min) - parallel with component tests
- Build Image (5-10 min) - depends on all above
- Integration Tests (10-15 min) - parallel with contract tests
- Contract Tests (5-10 min) - parallel with integration tests
- E2E Tests (15-20 min) - depends on integration + contract tests
- Deploy Staging (5-10 min) - depends on E2E tests
- Deploy Production (5-10 min) - depends on staging deployment
```

## Gradle Configuration

```gradle
// build.gradle.kts

tasks.register<Test>("unitTest") {
    useJUnitPlatform {
        includeTags("unit")
    }
    systemProperty("spring.profiles.active", "ci")
}

tasks.register<Test>("componentTest") {
    useJUnitPlatform {
        includeTags("component")
    }
    systemProperty("spring.profiles.active", "ci")
    dependsOn("unitTest")
}

tasks.register<Test>("integrationTest") {
    useJUnitPlatform {
        includeTags("integration")
    }
    systemProperty("spring.profiles.active", "staging")
}

tasks.register<Test>("contractTest") {
    useJUnitPlatform {
        includeTags("contract")
    }
}

tasks.register<Test>("e2eTest") {
    useJUnitPlatform {
        includeTags("e2e")
    }
    systemProperty("spring.profiles.active", "staging")
}

tasks.register<Test>("smokeTest") {
    useJUnitPlatform {
        includeTags("smoke")
    }
    systemProperty("spring.profiles.active", "staging")
}
```

## Test Tagging

```kotlin
// src/test/kotlin/com/example/project/UserServiceUnitTest.kt
@Tag("unit")
@SpringBootTest(properties = ["spring.profiles.active=ci"])
class UserServiceUnitTest {
    // Unit tests
}

// src/test/kotlin/com/example/project/UserServiceComponentTest.kt
@Tag("component")
@SpringBootTest(properties = ["spring.profiles.active=ci"])
class UserServiceComponentTest {
    // Component tests
}

// src/test/kotlin/com/example/project/UserServiceIntegrationTest.kt
@Tag("integration")
@SpringBootTest(properties = ["spring.profiles.active=staging"])
class UserServiceIntegrationTest {
    // Integration tests
}

// src/test/kotlin/com/example/project/UserServiceE2ETest.kt
@Tag("e2e")
@SpringBootTest(properties = ["spring.profiles.active=staging"])
class UserServiceE2ETest {
    // E2E tests
}
```

## Key Takeaways

1. **Monolith mode for fast feedback** - Unit and component tests
2. **Microservices mode for comprehensive testing** - Integration and E2E tests
3. **Parallel execution** - Speed up pipeline
4. **Clear stage dependencies** - Fail fast on errors
5. **Artifact collection** - Store test results
6. **Progressive deployment** - Staging before production
7. **Smoke tests** - Verify deployment success

## Related Documentation

- [When to Use Each Mode](when-to-use-each-mode.md)
- [Monolith Mode Testing](monolith-mode-testing.md)
- [Microservices Mode Testing](microservices-mode-testing.md)
- [Configuration Profiles](configuration-profiles.md)
