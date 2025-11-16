# Contract Testing CI/CD Integration

This guide shows how to integrate contract testing into your CI/CD pipeline.

## Overview

Contract testing should be integrated into your CI/CD pipeline to:

- **Catch breaking changes early**: Detect contract violations before deployment
- **Prevent deployments**: Block deployments if contracts are broken
- **Track verification**: Monitor contract verification over time
- **Enable fast feedback**: Provide quick feedback to developers

## Pipeline Stages

### Stage 1: Consumer Tests (Mock Provider)

Run consumer contract tests against mock provider:

```yaml
consumer-tests:
  stage: test
  script:
    - ./gradlew consumerContractTest
  artifacts:
    paths:
      - target/pacts/
    expire_in: 1 week
```

**Purpose**: Verify consumer expectations are met

**Duration**: ~2-5 minutes

**Failure**: Block deployment

### Stage 2: Publish Contracts

Publish contracts to Pact Broker or artifact repository:

```yaml
publish-contracts:
  stage: publish
  script:
    - ./gradlew pactPublish
  environment:
    PACT_BROKER_URL: $PACT_BROKER_URL
    PACT_BROKER_TOKEN: $PACT_BROKER_TOKEN
  only:
    - main
```

**Purpose**: Make contracts available to providers

**Duration**: ~1 minute

**Failure**: Non-blocking (log warning)

### Stage 3: Provider Tests (Verify Contracts)

Run provider contract tests to verify contracts are implemented:

```yaml
provider-tests:
  stage: test
  script:
    - ./gradlew contractTest
  artifacts:
    paths:
      - target/test-results/
    expire_in: 1 week
```

**Purpose**: Verify provider implements contracts

**Duration**: ~5-10 minutes

**Failure**: Block deployment

### Stage 4: Publish Verification Results

Publish verification results to Pact Broker:

```yaml
publish-verification:
  stage: publish
  script:
    - ./gradlew pactPublishResults
  environment:
    PACT_BROKER_URL: $PACT_BROKER_URL
    PACT_BROKER_TOKEN: $PACT_BROKER_TOKEN
  only:
    - main
```

**Purpose**: Track verification over time

**Duration**: ~1 minute

**Failure**: Non-blocking (log warning)

## GitHub Actions Example

```yaml
name: Contract Testing Pipeline

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main, develop]

jobs:
  consumer-tests:
    name: Consumer Contract Tests
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up JDK
        uses: actions/setup-java@v3
        with:
          java-version: '17'
          distribution: 'temurin'
      
      - name: Run consumer contract tests
        run: ./gradlew consumerContractTest
      
      - name: Upload pacts
        if: always()
        uses: actions/upload-artifact@v3
        with:
          name: pacts
          path: target/pacts/
      
      - name: Publish test results
        if: always()
        uses: EnricoMi/publish-unit-test-result-action@v2
        with:
          files: target/test-results/**/*.xml

  publish-contracts:
    name: Publish Contracts
    needs: consumer-tests
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up JDK
        uses: actions/setup-java@v3
        with:
          java-version: '17'
          distribution: 'temurin'
      
      - name: Download pacts
        uses: actions/download-artifact@v3
        with:
          name: pacts
          path: target/pacts/
      
      - name: Publish contracts to Pact Broker
        run: ./gradlew pactPublish
        env:
          PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
          PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}

  provider-tests:
    name: Provider Contract Tests
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up JDK
        uses: actions/setup-java@v3
        with:
          java-version: '17'
          distribution: 'temurin'
      
      - name: Run provider contract tests
        run: ./gradlew contractTest
        env:
          PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
          PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}
      
      - name: Upload test results
        if: always()
        uses: actions/upload-artifact@v3
        with:
          name: provider-test-results
          path: target/test-results/
      
      - name: Publish test results
        if: always()
        uses: EnricoMi/publish-unit-test-result-action@v2
        with:
          files: target/test-results/**/*.xml

  publish-verification:
    name: Publish Verification Results
    needs: provider-tests
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up JDK
        uses: actions/setup-java@v3
        with:
          java-version: '17'
          distribution: 'temurin'
      
      - name: Publish verification results
        run: ./gradlew pactPublishResults
        env:
          PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
          PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}
          GIT_COMMIT: ${{ github.sha }}

  deploy:
    name: Deploy
    needs: [consumer-tests, provider-tests]
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - uses: actions/checkout@v3
      
      - name: Deploy to production
        run: |
          echo "Deploying to production..."
          # Add your deployment steps here
```

## GitLab CI Example

```yaml
stages:
  - test
  - publish
  - deploy

variables:
  GRADLE_OPTS: "-Dorg.gradle.daemon=false"

consumer-tests:
  stage: test
  image: gradle:7.6-jdk17
  script:
    - gradle consumerContractTest
  artifacts:
    paths:
      - target/pacts/
    expire_in: 1 week
  only:
    - merge_requests
    - main
    - develop

provider-tests:
  stage: test
  image: gradle:7.6-jdk17
  script:
    - gradle contractTest
  artifacts:
    paths:
      - target/test-results/
    expire_in: 1 week
  only:
    - merge_requests
    - main
    - develop

publish-contracts:
  stage: publish
  image: gradle:7.6-jdk17
  script:
    - gradle pactPublish
  environment:
    name: pact-broker
  only:
    - main
  allow_failure: true

publish-verification:
  stage: publish
  image: gradle:7.6-jdk17
  script:
    - gradle pactPublishResults
  environment:
    name: pact-broker
  only:
    - main
  allow_failure: true

deploy:
  stage: deploy
  image: alpine:latest
  script:
    - echo "Deploying to production..."
  only:
    - main
  when: manual
```

## Jenkins Pipeline Example

```groovy
pipeline {
    agent any
    
    environment {
        PACT_BROKER_URL = credentials('pact-broker-url')
        PACT_BROKER_TOKEN = credentials('pact-broker-token')
    }
    
    stages {
        stage('Consumer Tests') {
            steps {
                sh './gradlew consumerContractTest'
            }
        }
        
        stage('Provider Tests') {
            steps {
                sh './gradlew contractTest'
            }
        }
        
        stage('Publish Contracts') {
            when {
                branch 'main'
            }
            steps {
                sh './gradlew pactPublish'
            }
        }
        
        stage('Publish Verification') {
            when {
                branch 'main'
            }
            steps {
                sh './gradlew pactPublishResults'
            }
        }
        
        stage('Deploy') {
            when {
                branch 'main'
            }
            steps {
                echo 'Deploying to production...'
                // Add deployment steps
            }
        }
    }
    
    post {
        always {
            junit 'target/test-results/**/*.xml'
            archiveArtifacts artifacts: 'target/pacts/**', allowEmptyArchive: true
        }
    }
}
```

## Configuration

### Gradle Configuration

```gradle
plugins {
    id 'spring-cloud-contract'
    id 'au.com.dius.pact'
}

contracts {
    testFramework = 'JUNIT5'
    baseClassForTests = 'com.example.contract.ContractTestBase'
    contractsDslDir = 'src/test/resources/contracts'
}

pact {
    broker {
        pactBrokerUrl = System.getenv('PACT_BROKER_URL') ?: 'http://localhost:8080'
        pactBrokerToken = System.getenv('PACT_BROKER_TOKEN') ?: ''
    }
    publish {
        pactDirectory = 'target/pacts'
        consumerVersion = System.getenv('GIT_COMMIT') ?: 'unknown'
        tags = ['main']
    }
}
```

### Environment Variables

Set these in your CI/CD system:

- `PACT_BROKER_URL`: URL to Pact Broker
- `PACT_BROKER_TOKEN`: Authentication token for Pact Broker
- `GIT_COMMIT`: Git commit SHA (for versioning)

## Failure Handling

### Consumer Tests Fail

1. Review contract definition
2. Check mock provider configuration
3. Verify request/response format
4. Update consumer code if needed

### Provider Tests Fail

1. Review contract requirements
2. Check provider implementation
3. Verify test data setup
4. Update provider code if needed

### Deployment Blocked

1. Review contract violations
2. Decide if breaking change is necessary
3. Coordinate with consumer teams
4. Update contracts if needed

## Best Practices

### 1. Test Execution

- **Run early**: Execute contract tests before integration tests
- **Fail fast**: Catch contract violations immediately
- **Parallel execution**: Run consumer and provider tests in parallel
- **Timeout**: Set reasonable timeouts for tests

### 2. Artifact Management

- **Archive artifacts**: Save test results and pacts
- **Retention**: Keep artifacts for debugging
- **Cleanup**: Remove old artifacts periodically
- **Versioning**: Version artifacts with commit SHA

### 3. Notifications

- **Slack notifications**: Notify team of failures
- **Email alerts**: Send alerts for critical failures
- **Dashboard**: Display contract verification status
- **Metrics**: Track contract verification trends

### 4. Deployment Gates

- **Block deployments**: Fail deployment if contracts broken
- **Manual approval**: Require approval for breaking changes
- **Gradual rollout**: Use canary deployments for risky changes
- **Rollback**: Have rollback plan for failed deployments

## Monitoring

### Pact Broker Dashboard

Access Pact Broker dashboard to:

- View contract verification status
- Track verification trends
- Identify breaking changes
- Monitor consumer/provider compatibility

URL: `http://pact-broker-url/`

### Metrics

Track these metrics:

- **Contract verification rate**: % of contracts verified
- **Breaking changes**: Number of breaking changes per release
- **Deployment frequency**: How often deployments succeed
- **Mean time to recovery**: Time to fix broken contracts

## Troubleshooting

### Contracts Not Published

1. Check Pact Broker URL is correct
2. Verify authentication token
3. Check network connectivity
4. Review Pact Broker logs

### Verification Fails

1. Check provider implements contracts
2. Verify test data setup
3. Check for tenant context issues
4. Review error messages

### Deployment Blocked

1. Review contract violations
2. Coordinate with teams
3. Update contracts if needed
4. Retry deployment

## Related Documentation

- [Pact Broker](https://docs.pactflow.io/)
- [GitHub Actions](https://docs.github.com/en/actions)
- [GitLab CI](https://docs.gitlab.com/ee/ci/)
- [Jenkins](https://www.jenkins.io/doc/)
