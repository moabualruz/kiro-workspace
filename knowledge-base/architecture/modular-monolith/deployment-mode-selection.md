# Deployment Mode Selection Logic

## Overview

This document provides the logic and code for automatically selecting between monolith and microservices deployment modes based on environment, test type, and configuration.

## Mode Selection Logic

### Decision Tree

```
┌─ Is local development? ──→ MONOLITH
│
├─ Is CI/CD pipeline?
│  ├─ Unit tests? ──→ MONOLITH
│  ├─ Component tests? ──→ MONOLITH
│  ├─ Integration tests? ──→ MICROSERVICES
│  ├─ E2E tests? ──→ MICROSERVICES
│  └─ Contract tests? ──→ MICROSERVICES
│
├─ Is Kubernetes? ──→ MICROSERVICES
│
├─ Is staging? ──→ MICROSERVICES
│
├─ Is production? ──→ MICROSERVICES
│
└─ Default ──→ MONOLITH
```

## Implementation

### Kotlin Implementation

```kotlin
// src/main/kotlin/com/example/project/config/DeploymentModeSelector.kt
package com.example.project.config

import org.springframework.boot.SpringApplication
import org.springframework.boot.env.EnvironmentPostProcessor
import org.springframework.core.env.ConfigurableEnvironment
import org.springframework.core.env.MapPropertySource
import java.util.*

class DeploymentModeSelector : EnvironmentPostProcessor {
    
    override fun postProcessEnvironment(
        environment: ConfigurableEnvironment,
        application: SpringApplication
    ) {
        val mode = selectDeploymentMode(environment)
        val properties = mapOf(
            "app.deployment-mode" to mode.name.lowercase(),
            "app.event-publisher" to when (mode) {
                DeploymentMode.MONOLITH -> "spring-events"
                DeploymentMode.MICROSERVICES -> "kafka"
            }
        )
        
        environment.propertySources.addFirst(
            MapPropertySource("deployment-mode", properties)
        )
    }
    
    private fun selectDeploymentMode(environment: ConfigurableEnvironment): DeploymentMode {
        // Check explicit configuration
        val explicitMode = environment.getProperty("app.deployment-mode")
        if (explicitMode != null) {
            return DeploymentMode.valueOf(explicitMode.uppercase())
        }
        
        // Check active profiles
        val activeProfiles = environment.activeProfiles
        
        // Local development
        if (activeProfiles.contains("local")) {
            return DeploymentMode.MONOLITH
        }
        
        // CI/CD pipeline
        if (activeProfiles.contains("ci")) {
            val testType = System.getenv("TEST_TYPE") ?: "unit"
            return when (testType) {
                "unit", "component" -> DeploymentMode.MONOLITH
                "integration", "e2e", "contract" -> DeploymentMode.MICROSERVICES
                else -> DeploymentMode.MONOLITH
            }
        }
        
        // Kubernetes
        if (System.getenv("KUBERNETES_SERVICE_HOST") != null) {
            return DeploymentMode.MICROSERVICES
        }
        
        // Staging/Production
        if (activeProfiles.contains("staging") || activeProfiles.contains("prod")) {
            return DeploymentMode.MICROSERVICES
        }
        
        // Default to monolith
        return DeploymentMode.MONOLITH
    }
}

enum class DeploymentMode {
    MONOLITH,
    MICROSERVICES
}
```

### Spring Boot Configuration

```kotlin
// src/main/kotlin/com/example/project/config/DeploymentModeConfiguration.kt
package com.example.project.config

import org.springframework.boot.autoconfigure.condition.ConditionalOnProperty
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration
import org.springframework.kafka.core.KafkaTemplate
import org.springframework.kafka.support.KafkaHeaders
import org.springframework.messaging.support.MessageBuilder
import org.springframework.stereotype.Service

@Configuration
class DeploymentModeConfiguration {
    
    @Bean
    fun deploymentMode(environment: org.springframework.core.env.Environment): DeploymentMode {
        val mode = environment.getProperty("app.deployment-mode", "monolith")
        return DeploymentMode.valueOf(mode.uppercase())
    }
}

// Event Publisher abstraction
interface EventPublisher {
    fun publish(event: Any)
}

// Spring Events implementation (Monolith mode)
@Service
@ConditionalOnProperty(
    name = "app.event-publisher",
    havingValue = "spring-events"
)
class SpringEventPublisher(
    private val applicationEventPublisher: org.springframework.context.ApplicationEventPublisher
) : EventPublisher {
    
    override fun publish(event: Any) {
        applicationEventPublisher.publishEvent(event)
    }
}

// Kafka implementation (Microservices mode)
@Service
@ConditionalOnProperty(
    name = "app.event-publisher",
    havingValue = "kafka"
)
class KafkaEventPublisher(
    private val kafkaTemplate: KafkaTemplate<String, Any>
) : EventPublisher {
    
    override fun publish(event: Any) {
        val topic = event::class.simpleName?.let { 
            it.replace("Event", "").lowercase() + "-events"
        } ?: "domain-events"
        
        kafkaTemplate.send(topic, event)
    }
}
```

### Configuration Properties

```yaml
# application.yml
app:
  deployment-mode: ${APP_DEPLOYMENT_MODE:monolith}
  event-publisher: ${APP_EVENT_PUBLISHER:spring-events}

# application-local.yml
app:
  deployment-mode: monolith
  event-publisher: spring-events

# application-ci.yml
app:
  deployment-mode: monolith
  event-publisher: spring-events

# application-staging.yml
app:
  deployment-mode: microservices
  event-publisher: kafka

# application-prod.yml
app:
  deployment-mode: microservices
  event-publisher: kafka
```

## Environment Variables

### Local Development

```bash
# No environment variables needed
# Uses defaults from application-local.yml
```

### CI/CD Pipeline

```bash
# Unit tests (Monolith mode)
export SPRING_PROFILES_ACTIVE=ci
export TEST_TYPE=unit

# Component tests (Monolith mode)
export SPRING_PROFILES_ACTIVE=ci
export TEST_TYPE=component

# Integration tests (Microservices mode)
export SPRING_PROFILES_ACTIVE=ci
export TEST_TYPE=integration

# E2E tests (Microservices mode)
export SPRING_PROFILES_ACTIVE=ci
export TEST_TYPE=e2e

# Contract tests (Microservices mode)
export SPRING_PROFILES_ACTIVE=ci
export TEST_TYPE=contract
```

### Kubernetes

```bash
# Kubernetes automatically sets KUBERNETES_SERVICE_HOST
# Application will detect and use microservices mode
```

### Staging

```bash
export SPRING_PROFILES_ACTIVE=staging
export APP_DEPLOYMENT_MODE=microservices
export APP_EVENT_PUBLISHER=kafka
```

### Production

```bash
export SPRING_PROFILES_ACTIVE=prod
export APP_DEPLOYMENT_MODE=microservices
export APP_EVENT_PUBLISHER=kafka
```

## Logging Mode Selection

```kotlin
// src/main/kotlin/com/example/project/config/ModeLogger.kt
package com.example.project.config

import org.slf4j.LoggerFactory
import org.springframework.boot.ApplicationRunner
import org.springframework.stereotype.Component

@Component
class ModeLogger(
    private val deploymentMode: DeploymentMode,
    private val environment: org.springframework.core.env.Environment
) : ApplicationRunner {
    
    private val logger = LoggerFactory.getLogger(ModeLogger::class.java)
    
    override fun run(args: org.springframework.boot.ApplicationArguments?) {
        val eventPublisher = environment.getProperty("app.event-publisher")
        val activeProfiles = environment.activeProfiles.joinToString(", ")
        
        logger.info("═══════════════════════════════════════════════════════")
        logger.info("Deployment Mode: ${deploymentMode.name}")
        logger.info("Event Publisher: $eventPublisher")
        logger.info("Active Profiles: $activeProfiles")
        logger.info("═══════════════════════════════════════════════════════")
        
        when (deploymentMode) {
            DeploymentMode.MONOLITH -> {
                logger.info("✓ Running in MONOLITH mode")
                logger.info("  - All modules in single JVM")
                logger.info("  - Using Spring Events for communication")
                logger.info("  - Ideal for development and testing")
            }
            DeploymentMode.MICROSERVICES -> {
                logger.info("✓ Running in MICROSERVICES mode")
                logger.info("  - Each module as separate service")
                logger.info("  - Using Kafka for communication")
                logger.info("  - Ideal for production deployment")
            }
        }
    }
}
```

## Testing Mode Selection

```kotlin
// src/test/kotlin/com/example/project/ModeAwareTest.kt
package com.example.project

import org.junit.jupiter.api.BeforeEach
import org.springframework.boot.test.context.SpringBootTest
import org.springframework.core.env.Environment
import org.springframework.test.context.ActiveProfiles

@SpringBootTest
@ActiveProfiles("ci")
abstract class ModeAwareTest {
    
    protected lateinit var environment: Environment
    protected lateinit var deploymentMode: DeploymentMode
    
    @BeforeEach
    fun setupMode() {
        val testType = System.getenv("TEST_TYPE") ?: "unit"
        deploymentMode = when (testType) {
            "unit", "component" -> DeploymentMode.MONOLITH
            "integration", "e2e", "contract" -> DeploymentMode.MICROSERVICES
            else -> DeploymentMode.MONOLITH
        }
    }
    
    protected fun isMonolithMode(): Boolean = deploymentMode == DeploymentMode.MONOLITH
    protected fun isMicroservicesMode(): Boolean = deploymentMode == DeploymentMode.MICROSERVICES
}

// Usage in tests
@SpringBootTest(properties = ["spring.profiles.active=ci"])
class UserServiceTest : ModeAwareTest() {
    
    @Test
    fun testUserCreation() {
        if (isMonolithMode()) {
            // Test with Spring Events
            testWithSpringEvents()
        } else {
            // Test with Kafka
            testWithKafka()
        }
    }
    
    private fun testWithSpringEvents() {
        // Monolith mode test
    }
    
    private fun testWithKafka() {
        // Microservices mode test
    }
}
```

## Docker Compose Mode Selection

### Monolith Mode

```yaml
# docker-compose.yml
version: '3.8'

services:
  app:
    build: .
    ports:
      - "8080:8080"
    environment:
      SPRING_PROFILES_ACTIVE: local
      APP_DEPLOYMENT_MODE: monolith
      APP_EVENT_PUBLISHER: spring-events
    depends_on:
      - postgres
      - redis
  
  postgres:
    image: postgres:16
    environment:
      POSTGRES_DB: enterprise_dev
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
    ports:
      - "5432:5432"
  
  redis:
    image: redis:7
    ports:
      - "6379:6379"
```

### Microservices Mode

```yaml
# docker-compose.microservices.yml
version: '3.8'

services:
  identity-service:
    build:
      context: .
      dockerfile: Dockerfile.service
      args:
        SERVICE: identity
    ports:
      - "8081:8080"
    environment:
      SPRING_PROFILES_ACTIVE: staging
      APP_DEPLOYMENT_MODE: microservices
      APP_EVENT_PUBLISHER: kafka
      SERVICE_NAME: identity
    depends_on:
      - postgres
      - kafka
      - redis
  
  orders-service:
    build:
      context: .
      dockerfile: Dockerfile.service
      args:
        SERVICE: orders
    ports:
      - "8082:8080"
    environment:
      SPRING_PROFILES_ACTIVE: staging
      APP_DEPLOYMENT_MODE: microservices
      APP_EVENT_PUBLISHER: kafka
      SERVICE_NAME: orders
    depends_on:
      - postgres
      - kafka
      - redis
  
  postgres:
    image: postgres:16
    environment:
      POSTGRES_DB: enterprise_staging
      POSTGRES_USER: staging_user
      POSTGRES_PASSWORD: staging_password
    ports:
      - "5432:5432"
  
  kafka:
    image: confluentinc/cp-kafka:7.5.0
    environment:
      KAFKA_BROKER_ID: 1
      KAFKA_ZOOKEEPER_CONNECT: zookeeper:2181
      KAFKA_ADVERTISED_LISTENERS: PLAINTEXT://kafka:9092
      KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR: 1
    ports:
      - "9092:9092"
    depends_on:
      - zookeeper
  
  zookeeper:
    image: confluentinc/cp-zookeeper:7.5.0
    environment:
      ZOOKEEPER_CLIENT_PORT: 2181
    ports:
      - "2181:2181"
  
  redis:
    image: redis:7
    ports:
      - "6379:6379"
```

## Gradle Task Configuration

```gradle
// build.gradle.kts

tasks.register<Test>("testMonolith") {
    description = "Run tests in monolith mode"
    systemProperty("spring.profiles.active", "ci")
    systemProperty("app.deployment-mode", "monolith")
    systemProperty("app.event-publisher", "spring-events")
}

tasks.register<Test>("testMicroservices") {
    description = "Run tests in microservices mode"
    systemProperty("spring.profiles.active", "staging")
    systemProperty("app.deployment-mode", "microservices")
    systemProperty("app.event-publisher", "kafka")
}

tasks.register<Test>("testAll") {
    description = "Run all tests in both modes"
    dependsOn("testMonolith", "testMicroservices")
}
```

## Key Takeaways

1. **Automatic mode detection** - Based on environment and profiles
2. **Explicit configuration** - Can override with environment variables
3. **Test-type aware** - Different modes for different test types
4. **Kubernetes aware** - Detects Kubernetes environment
5. **Logging** - Clear indication of selected mode
6. **Abstraction layer** - Same code works in both modes
7. **Configuration driven** - Easy to change without code changes

## Related Documentation

- [When to Use Each Mode](when-to-use-each-mode.md)
- [Configuration Profiles](configuration-profiles.md)
- [Communication Patterns](communication-patterns-both-modes.md)
