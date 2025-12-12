# Configuration Profiles: Mode Switching

## Overview

Configuration profiles enable switching between monolith and microservices modes using Spring Boot profiles. This document covers profile setup, configuration strategies, and best practices.

## Profile Structure

```
src/main/resources/
├── application.yml                    # Base configuration
├── application-local.yml              # Local development (monolith)
├── application-ci.yml                 # CI/CD (monolith)
├── application-staging.yml            # Staging (microservices)
├── application-prod.yml               # Production (microservices)
├── application-prod-monolith.yml      # Production monolith (optional)
└── application-prod-microservices.yml # Production microservices (optional)
```

## Base Configuration

```yaml
# application.yml
spring:
  application:
    name: enterprise-platform
  
  # JPA/Hibernate
  jpa:
    hibernate:
      ddl-auto: validate
    properties:
      hibernate:
        dialect: org.hibernate.dialect.PostgreSQL16Dialect
        format_sql: true
        use_sql_comments: true
  
  # Logging
  logging:
    level:
      root: INFO
      com.example.project: DEBUG
    pattern:
      console: "%d{yyyy-MM-dd HH:mm:ss} - %msg%n"
      file: "%d{yyyy-MM-dd HH:mm:ss} [%thread] %-5level %logger{36} - %msg%n"

# Application configuration
app:
  name: Enterprise Platform
  version: 1.0.0
  environment: unknown
```

## Monolith Mode Profiles

### Local Development Profile

```yaml
# application-local.yml
spring:
  profiles:
    active: local
  
  datasource:
    url: jdbc:postgresql://localhost:5432/enterprise_dev
    username: postgres
    password: postgres
    hikari:
      maximum-pool-size: 5
  
  jpa:
    hibernate:
      ddl-auto: create-drop
    show-sql: true
  
  kafka:
    bootstrap-servers: localhost:9092
    producer:
      acks: all
    consumer:
      group-id: local-group
      auto-offset-reset: earliest
  
  redis:
    host: localhost
    port: 6379
  
  logging:
    level:
      root: INFO
      com.example.project: DEBUG
      org.springframework.web: DEBUG
      org.hibernate.SQL: DEBUG
      org.hibernate.type.descriptor.sql.BasicBinder: TRACE

# Deployment mode
app:
  deployment-mode: monolith
  event-publisher: spring-events
  
  # Disable external services
  email:
    enabled: false
  sms:
    enabled: false
  external-api:
    enabled: false
  
  # Development settings
  debug: true
  cache:
    enabled: false
```

### CI/CD Profile

```yaml
# application-ci.yml
spring:
  profiles:
    active: ci
  
  datasource:
    url: jdbc:postgresql://postgres:5432/enterprise_test
    username: test
    password: test
    hikari:
      maximum-pool-size: 2
  
  jpa:
    hibernate:
      ddl-auto: create-drop
    show-sql: false
  
  kafka:
    bootstrap-servers: kafka:9092
    producer:
      acks: 1
    consumer:
      group-id: ci-group
      auto-offset-reset: earliest
  
  redis:
    host: redis
    port: 6379
  
  logging:
    level:
      root: WARN
      com.example.project: INFO

# Deployment mode
app:
  deployment-mode: monolith
  event-publisher: spring-events
  
  # Disable external services
  email:
    enabled: false
  sms:
    enabled: false
  external-api:
    enabled: false
  
  # CI settings
  debug: false
  cache:
    enabled: false
```

## Microservices Mode Profiles

### Staging Profile

```yaml
# application-staging.yml
spring:
  profiles:
    active: staging
  
  datasource:
    url: jdbc:postgresql://postgres-staging:5432/enterprise_staging
    username: staging_user
    password: ${DB_PASSWORD}
    hikari:
      maximum-pool-size: 20
  
  jpa:
    hibernate:
      ddl-auto: validate
    show-sql: false
  
  kafka:
    bootstrap-servers: kafka-staging:9092
    producer:
      acks: all
      retries: 3
    consumer:
      group-id: staging-group
      auto-offset-reset: earliest
      max-poll-records: 100
  
  redis:
    host: redis-staging
    port: 6379
    timeout: 2000
  
  logging:
    level:
      root: INFO
      com.example.project: INFO
    file:
      name: /var/log/enterprise-platform/app.log
      max-size: 100MB
      max-history: 30

# Deployment mode
app:
  deployment-mode: microservices
  event-publisher: kafka
  
  # Enable external services
  email:
    enabled: true
    provider: sendgrid
  sms:
    enabled: true
    provider: twilio
  external-api:
    enabled: true
  
  # Staging settings
  debug: false
  cache:
    enabled: true
    ttl: 3600
```

### Production Profile

```yaml
# application-prod.yml
spring:
  profiles:
    active: prod
  
  datasource:
    url: jdbc:postgresql://${DB_HOST}:5432/${DB_NAME}
    username: ${DB_USER}
    password: ${DB_PASSWORD}
    hikari:
      maximum-pool-size: 50
      minimum-idle: 10
      connection-timeout: 30000
      idle-timeout: 600000
      max-lifetime: 1800000
  
  jpa:
    hibernate:
      ddl-auto: validate
    show-sql: false
    properties:
      hibernate:
        jdbc:
          batch_size: 20
          fetch_size: 50
        order_inserts: true
        order_updates: true
  
  kafka:
    bootstrap-servers: ${KAFKA_BROKERS}
    producer:
      acks: all
      retries: 3
      compression-type: snappy
    consumer:
      group-id: prod-group
      auto-offset-reset: earliest
      max-poll-records: 500
  
  redis:
    host: ${REDIS_HOST}
    port: 6379
    timeout: 2000
    password: ${REDIS_PASSWORD}
  
  logging:
    level:
      root: WARN
      com.example.project: INFO
    file:
      name: /var/log/enterprise-platform/app.log
      max-size: 500MB
      max-history: 90
    pattern:
      file: "%d{yyyy-MM-dd HH:mm:ss} [%thread] %-5level %logger{36} - %msg%n"

# Deployment mode
app:
  deployment-mode: microservices
  event-publisher: kafka
  
  # Enable external services
  email:
    enabled: true
    provider: sendgrid
  sms:
    enabled: true
    provider: twilio
  external-api:
    enabled: true
  
  # Production settings
  debug: false
  cache:
    enabled: true
    ttl: 7200
  
  # Security
  security:
    require-https: true
    cors:
      allowed-origins: ${CORS_ORIGINS}
```

## Environment Variables

### Local Development

```bash
# No environment variables needed
# Uses defaults from application-local.yml
```

### CI/CD

```bash
# CI/CD environment variables
export SPRING_PROFILES_ACTIVE=ci
export TEST_TYPE=unit  # or component, integration, e2e
```

### Staging

```bash
# Staging environment variables
export SPRING_PROFILES_ACTIVE=staging
export DB_HOST=postgres-staging
export DB_PASSWORD=<staging-password>
export KAFKA_BROKERS=kafka-staging:9092
export REDIS_HOST=redis-staging
export CORS_ORIGINS=https://staging.example.com
```

### Production

```bash
# Production environment variables
export SPRING_PROFILES_ACTIVE=prod
export DB_HOST=postgres-prod
export DB_NAME=enterprise_prod
export DB_USER=prod_user
export DB_PASSWORD=<prod-password>
export KAFKA_BROKERS=kafka-prod-1:9092,kafka-prod-2:9092,kafka-prod-3:9092
export REDIS_HOST=redis-prod
export REDIS_PASSWORD=<redis-password>
export CORS_ORIGINS=https://example.com,https://www.example.com
```

## Mode-Aware Configuration

### Deployment Mode Detection

```kotlin
@Configuration
class DeploymentModeConfiguration {
    
    @Bean
    fun deploymentMode(environment: Environment): DeploymentMode {
        return when {
            environment.activeProfiles.contains("local") -> DeploymentMode.MONOLITH
            environment.activeProfiles.contains("ci") -> DeploymentMode.MONOLITH
            environment.activeProfiles.contains("staging") -> DeploymentMode.MICROSERVICES
            environment.activeProfiles.contains("prod") -> DeploymentMode.MICROSERVICES
            else -> DeploymentMode.MONOLITH  // Default
        }
    }
}

enum class DeploymentMode {
    MONOLITH,
    MICROSERVICES
}
```

### Conditional Beans

```kotlin
@Configuration
class EventPublisherConfiguration {
    
    @Bean
    @ConditionalOnProperty(
        name = "app.event-publisher",
        havingValue = "spring-events"
    )
    fun springEventPublisher(
        applicationEventPublisher: ApplicationEventPublisher
    ): EventPublisher {
        return SpringEventPublisher(applicationEventPublisher)
    }
    
    @Bean
    @ConditionalOnProperty(
        name = "app.event-publisher",
        havingValue = "kafka"
    )
    fun kafkaEventPublisher(
        kafkaTemplate: KafkaTemplate<String, DomainEvent>
    ): EventPublisher {
        return KafkaEventPublisher(kafkaTemplate)
    }
}
```

## Profile Activation

### Command Line

```bash
# Run with specific profile
./gradlew bootRun --args='--spring.profiles.active=local'

# Run with multiple profiles
./gradlew bootRun --args='--spring.profiles.active=prod,monitoring'
```

### Environment Variable

```bash
# Set active profiles
export SPRING_PROFILES_ACTIVE=local

# Run application
./gradlew bootRun
```

### Application Properties

```yaml
# application.yml
spring:
  profiles:
    active: local
```

### IDE Configuration

**IntelliJ IDEA:**

1. Run → Edit Configurations
2. Add VM options: `-Dspring.profiles.active=local`
3. Or set environment variable: `SPRING_PROFILES_ACTIVE=local`

**VS Code:**

```json
{
  "launch": {
    "configurations": [
      {
        "name": "Spring Boot Local",
        "type": "java",
        "args": "--spring.profiles.active=local"
      }
    ]
  }
}
```

## Testing with Profiles

### Unit Tests (Monolith Mode)

```kotlin
@SpringBootTest(
    properties = [
        "spring.profiles.active=ci",
        "app.deployment-mode=monolith"
    ]
)
class UserServiceUnitTest {
    // Tests run in monolith mode
}
```

### Integration Tests (Microservices Mode)

```kotlin
@SpringBootTest(
    properties = [
        "spring.profiles.active=staging",
        "app.deployment-mode=microservices"
    ]
)
@Testcontainers
class UserServiceIntegrationTest {
    // Tests run in microservices mode
}
```

## Profile Composition

### Combining Profiles

```yaml
# application-prod-monitoring.yml
# Extends application-prod.yml with monitoring configuration

spring:
  profiles:
    include:
      - prod
      - monitoring

# Additional monitoring configuration
management:
  endpoints:
    web:
      exposure:
        include: health,metrics,prometheus
  metrics:
    export:
      prometheus:
        enabled: true
```

### Profile Groups

```yaml
# application.yml
spring:
  profiles:
    group:
      local:
        - local
        - debug
      staging:
        - staging
        - monitoring
      prod:
        - prod
        - monitoring
        - security
```

## Best Practices

### 1. Use Consistent Profile Names

```yaml
# Good: Clear, consistent naming
local, ci, staging, prod

# Bad: Inconsistent naming
dev, test, stage, production
```

### 2. Externalize Sensitive Configuration

```yaml
# Good: Use environment variables
spring:
  datasource:
    password: ${DB_PASSWORD}

# Bad: Hardcode passwords
spring:
  datasource:
    password: secret123
```

### 3. Document Profile Purpose

```yaml
# application-local.yml
# Purpose: Local development configuration
# Usage: ./gradlew bootRun --args='--spring.profiles.active=local'
# Features:
#   - In-memory database (H2)
#   - Debug logging enabled
#   - External services disabled
```

### 4. Use Profile-Specific Beans

```kotlin
@Configuration
@Profile("local")
class LocalConfiguration {
    @Bean
    fun mockEmailService(): EmailService {
        return MockEmailService()
    }
}

@Configuration
@Profile("prod")
class ProductionConfiguration {
    @Bean
    fun realEmailService(): EmailService {
        return SendGridEmailService()
    }
}
```

### 5. Validate Configuration on Startup

```kotlin
@Component
class ConfigurationValidator(
    private val environment: Environment
) : ApplicationRunner {
    
    override fun run(args: ApplicationArguments?) {
        val mode = environment.getProperty("app.deployment-mode")
        val publisher = environment.getProperty("app.event-publisher")
        
        logger.info("Deployment mode: $mode")
        logger.info("Event publisher: $publisher")
        
        // Validate configuration
        if (mode == "microservices" && publisher != "kafka") {
            throw IllegalStateException(
                "Microservices mode requires Kafka event publisher"
            )
        }
    }
}
```

## Key Takeaways

1. **Use profiles for mode switching** - Easy configuration management
2. **Externalize sensitive data** - Use environment variables
3. **Document profile purpose** - Clear usage instructions
4. **Validate configuration** - Catch issues early
5. **Use conditional beans** - Different implementations per mode
6. **Test with profiles** - Ensure compatibility
7. **Compose profiles** - Reuse common configuration

## Related Documentation

- [When to Use Each Mode](when-to-use-each-mode.md)
- [Communication Patterns](communication-patterns-both-modes.md)
- [Deployment Mode Selection](deployment-mode-selection.md)
