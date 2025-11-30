# Enterprise Workspace Enhancement - Design Document

## Overview

This design document outlines the architecture and implementation approach for enhancing the workspace with comprehensive resources to support enterprise-grade, multi-tenant platform development. The enhancement will provide boilerplates, knowledge base articles, templates, best practices, operations guides, and checklists that are domain-agnostic and reusable across any project type (healthcare, education, ERP, e-commerce, fintech, etc.).

## Research-First Implementation Approach

**CRITICAL PRINCIPLE**: All implementations MUST begin with research of current best practices, latest versions, and industry-standard approaches.

### Research Requirements Before Implementation

Before implementing any component, the development team MUST:

1. **Search for Latest Best Practices**: Use web search to find current industry standards, recommended patterns, and recent articles (within last 1-2 years)
2. **Verify Library Versions**: Check for latest stable versions of all dependencies and frameworks
3. **Review Multiple Sources**: Consult official documentation, community best practices, and expert blog posts
4. **Identify Trade-offs**: Understand pros/cons of different approaches before selecting implementation strategy
5. **Check for Breaking Changes**: Review changelogs and migration guides for major version updates
6. **Validate Security Practices**: Ensure security patterns follow current OWASP and industry standards

### Research Areas by Component

**Spring Boot Enterprise Boilerplate**:

- Spring Boot 3.4 + Kotlin 2.0 latest features and best practices
- Spring Modulith patterns for modular monolith architecture
- Multi-tenant schema-per-tenant vs RLS performance benchmarks
- GraphQL persisted queries implementation strategies
- OpenTelemetry + Micrometer integration patterns
- Testcontainers best practices for multi-mode testing

**Flutter Melos Monorepo**:

- Flutter 3.24 + Dart 3.5 latest features and performance improvements
- Melos monorepo organization and script optimization
- Material 3 theming and design token systems
- Offline-first architecture with drift (latest sync strategies)
- Riverpod vs Bloc state management comparison (2024-2025)
- WalletConnect v2 integration patterns

**Multi-Tenant PostgreSQL**:

- PostgreSQL 16 multi-tenancy patterns and performance optimization
- PgBouncer configuration for high-concurrency multi-tenant apps
- Schema-per-tenant vs RLS: latest performance comparisons
- Zero-downtime migration strategies (expand-contract pattern)
- Tenant data isolation and compliance requirements

**Observability Stack**:

- OpenTelemetry SDK latest versions and OTLP exporter configuration
- Prometheus metric naming conventions and cardinality best practices
- Grafana dashboard design patterns and provisioning strategies
- Loki LogQL query optimization and log correlation techniques
- Tempo distributed tracing sampling strategies

**Kafka Event-Driven Architecture**:

- Kafka latest version features and performance improvements
- Event schema design patterns (JSON Schema vs Avro vs Protobuf)
- Idempotency and exactly-once semantics implementation
- Outbox pattern with Spring Boot and transactional messaging
- Kafka Streams vs ksqlDB for stream processing

**MinIO Object Storage**:

- MinIO latest version features and S3 API compatibility
- Object locking (WORM) and compliance features
- Encryption at rest and in transit best practices
- High availability with erasure coding and replication
- Healthcare compliance (HIPAA, GDPR) requirements

**Workflow & BPM**:

- BPMN 2.0 latest implementations and workflow engines
- JSON workflow definition language standards
- Workflow state persistence and recovery strategies
- Human task management and escalation patterns

**Healthcare Interoperability**:

- FHIR R4 vs R5 feature comparison and migration paths
- FHIR validation libraries and profiling tools
- HL7 v2 to FHIR conversion patterns
- SMART on FHIR authorization latest specifications

**Web3 Capability**:

- Web3j latest version and Ethereum integration patterns
- SIWE (Sign-In with Ethereum) implementation best practices
- Multi-chain support patterns (Ethereum, Polygon, Arbitrum, Base)
- Smart contract security audit checklists
- WalletConnect v2 vs v1 migration and best practices
- IPFS integration patterns (Pinata, NFT.Storage)

**Kubernetes & Helm**:

- Helm 3 latest features and chart best practices
- Kubernetes multi-tenancy patterns and namespace isolation
- ConfigMaps/Secrets management (external secrets operators)
- HPA with custom metrics and KEDA event-driven autoscaling
- Service mesh comparison (Istio vs Linkerd vs Cilium)

**Contract Testing**:

- Pact latest version and consumer-driven contract testing
- Spring Cloud Contract patterns and stub generation
- GraphQL schema validation and breaking change detection

**API Versioning**:

- API versioning strategies comparison (URL vs header vs content negotiation)
- Semantic versioning for APIs and deprecation policies
- Backward compatibility guidelines and breaking change management

**Compliance & Security**:

- HIPAA compliance latest requirements and technical safeguards
- GDPR compliance and privacy by design principles
- SOC 2 Type II control objectives and evidence collection
- ISO 27001 latest standards and certification processes
- PCI DSS v4.0 requirements and payment security

**Ansible Automation**:

- Ansible latest version features and best practices
- Role organization patterns and Galaxy best practices
- Multi-tenant infrastructure provisioning automation
- Idempotency patterns and error handling

**White-Labeling & Theming**:

- Runtime theme configuration and multi-tenant branding
- Flutter Material 3 theming and design token systems
- CSS custom properties and design token standards
- Custom domain mapping and SSL certificate automation

**Feature Flags & Usage Metering**:

- Feature flag patterns (LaunchDarkly, Unleash, custom)
- Usage metering and billing system architectures
- Quota enforcement and rate limiting strategies
- Anomaly detection algorithms for usage patterns

**Database Migrations**:

- Flyway vs Liquibase comparison and multi-tenant patterns
- Zero-downtime migration strategies (expand-contract, blue-green)
- Schema versioning per tenant and migration testing

**Event Sourcing & CQRS**:

- Event sourcing patterns and event store implementations
- CQRS command/query separation strategies
- Snapshot strategies and projection rebuilding
- Event versioning and upcasting patterns

**Microservices Communication**:

- Synchronous vs asynchronous communication trade-offs
- Service mesh patterns and traffic management
- Circuit breaker patterns (Resilience4j) and retry strategies
- API gateway patterns and service discovery

**Modular Monolith**:

- Spring Modulith latest features and module boundary enforcement
- Monolith vs microservices decision frameworks
- Module testing strategies and ArchUnit patterns
- Migration path from monolith to microservices

**Real-Time Bidirectional Communication**:

- Latest WebSocket vs WebRTC vs gRPC streaming vs MQTT vs SSE comparison (2024-2025)
- Current Spring Boot WebSocket STOMP best practices and multi-tenant message routing
- Recent Flutter WebSocket (web_socket_channel) and WebRTC (flutter_webrtc) integration patterns
- Latest WebRTC signaling patterns, STUN/TURN configuration, and SFU architectures
- Current gRPC bidirectional streaming patterns and reactive gRPC with Spring WebFlux
- Recent MQTT broker patterns (HiveMQ, Mosquitto, EMQX), QoS levels, and topic design
- Latest Server-Sent Events (SSE) patterns with Spring SseEmitter and automatic reconnection
- Current WebSocket scaling strategies (Redis pub/sub, Kafka backplane, sticky sessions, ALB/NGINX)
- Recent WebSocket security patterns (JWT authentication, STOMP authorization, rate limiting, CORS)
- Latest real-time communication observability patterns (connection metrics, message throughput, latency tracking)
- Current WebRTC quality metrics (packet loss, jitter, bitrate, RTCP feedback)
- Recent load testing tools for WebSocket (Gatling, K6, Artillery) and concurrent connection benchmarks

### Research Documentation

All research findings MUST be documented in:

- Implementation comments explaining why specific approaches were chosen
- README files with references to sources and decision rationale
- Architecture Decision Records (ADRs) for significant design choices
- Links to official documentation and authoritative sources

## Architecture

### Directory Structure

The workspace will be organized into the following top-level directories:

```
workspace/
├── boilerplates/              # Project scaffolding templates
│   ├── kotlin-spring-boot-enterprise/  # NEW: Enhanced Spring Boot 3.4 + Kotlin 2.0
│   ├── flutter-melos-monorepo/         # NEW: Flutter + Melos structure
│   └── [existing boilerplates...]
├── knowledge-base/            # Technical documentation and guides
│   ├── architecture/
│   │   ├── multi-tenancy/     # NEW: Multi-tenant patterns
│   │   ├── event-driven/      # NEW: Event-driven architecture
│   │   └── microservices/     # NEW: Microservices patterns
│   ├── databases/             # NEW: Database patterns
│   │   ├── postgresql-multi-tenant/
│   │   └── migrations/
│   ├── messaging/             # NEW: Event streaming
│   │   └── kafka/
│   ├── observability/         # NEW: Monitoring and tracing
│   │   ├── opentelemetry/
│   │   ├── prometheus-grafana/
│   │   └── loki-tempo/
│   ├── storage/               # NEW: Object storage
│   │   └── minio/
│   ├── workflows/             # NEW: BPM and orchestration
│   │   └── bpmn-patterns/
│   ├── healthcare/            # NEW: Healthcare-specific (optional)
│   │   └── fhir/
│   └── [existing knowledge base...]
├── templates/                 # Code templates
│   ├── domain/
│   │   └── events/            # NEW: Domain event templates
│   ├── infrastructure/
│   │   ├── kafka/             # NEW: Kafka producers/consumers
│   │   ├── graphql/           # NEW: GraphQL schemas
│   │   └── multi-tenant/      # NEW: Tenant context management
│   ├── workflows/             # NEW: Workflow definitions
│   └── ui-compositions/       # NEW: UI composition schemas
├── best-practices/            # Universal guidelines
│   ├── api-design/            # NEW: REST + GraphQL patterns
│   ├── event-driven/          # NEW: Event-driven best practices
│   ├── multi-tenancy/         # NEW: Tenant isolation patterns
│   ├── white-labeling/        # NEW: Branding and theming
│   └── [existing best practices...]
├── operations/                # Operational procedures
│   ├── ansible/               # NEW: Ansible playbooks
│   │   ├── multi-tenant-provisioning/
│   │   ├── monitoring-stack/
│   │   └── database-setup/
│   ├── kubernetes/            # NEW: K8s and Helm
│   │   ├── helm-charts/
│   │   └── deployment-strategies/
│   ├── observability/         # NEW: Monitoring setup
│   │   ├── prometheus-setup/
│   │   ├── grafana-dashboards/
│   │   └── sentry-self-hosted/
│   └── [existing operations...]
├── checklists/                # Workflow checklists
│   ├── compliance/            # NEW: Regulatory checklists
│   │   ├── hipaa/
│   │   ├── gdpr/
│   │   ├── soc2/
│   │   ├── iso27001/
│   │   ├── pci-dss/
│   │   └── ferpa/
│   └── [existing checklists...]
└── style-guides/              # Language-specific guides
    └── [existing style guides...]
```

## Modular Monolith Principles

**All monolith projects in this workspace are modular monoliths, never "big ball of mud" architectures.**

### Key Principles

1. **Module Boundaries**: Every module has clear boundaries enforced by package structure and Spring Modulith
2. **Module Independence**: Modules communicate via events or APIs, never direct method calls across modules
3. **Module Cohesion**: Each module represents a bounded context with high cohesion
4. **Module Testing**: Each module can be tested independently
5. **Migration Ready**: Modules can be extracted to microservices with minimal changes

### Enforcement Mechanisms

- **Spring Modulith**: Validates module boundaries at compile time
- **ArchUnit Tests**: Enforce architectural rules (no cross-module dependencies)
- **Package Structure**: `com.example.project.{module}.{layer}` prevents accidental coupling
- **Module APIs**: Each module exposes explicit API interfaces
- **Event-Driven**: Inter-module communication via domain events (in-process or Kafka)

### Module Structure

**Required Modules**:

```
modules/
└── shared/           # REQUIRED: Shared kernel (domain-agnostic)
    ├── events/       # Domain event interfaces
    ├── types/        # Value objects (Email, Money, etc.)
    └── tenant/       # Tenant context management
```

**Example Modules** (Optional, for demonstration):

```
modules/
├── identity/          # EXAMPLE: Identity & Auth module
│   ├── domain/       # Domain logic (private)
│   ├── application/  # Use cases (private)
│   ├── infrastructure/ # Persistence, messaging (private)
│   └── interfaces/   # REST/GraphQL controllers (public)
└── orders/           # EXAMPLE: Orders module
    ├── domain/
    ├── application/
    ├── infrastructure/
    └── interfaces/
```

**Design Principles**:

- **Shared Module**: Contains only domain-agnostic components (events, value objects, tenant context)
- **Example Modules**: Demonstrate hexagonal architecture patterns but are NOT required for all projects
- **Module Privacy**: Only `interfaces` layer is accessible to other modules via Spring Modulith
- **Easy Removal**: Example modules can be deleted without breaking the core framework

## Components

### 1. Spring Boot 3.4 + Kotlin 2.0 Modular Architecture Boilerplate

**Purpose**: Provide a production-ready boilerplate that starts as a modular monolith for fast development velocity and can migrate to microservices when needed, with multi-tenancy, event-driven architecture, and comprehensive observability.

**Key Features**:

- **Modular Monolith by Default**: All modules run in single process for faster development, testing, and debugging
- **Microservices Ready**: Same codebase can be deployed as separate services with minimal configuration changes
- **Module Boundary Enforcement**: Uses Spring Modulith patterns to maintain clean boundaries even in monolith mode
- Dual API support: REST (OpenAPI 3.1) + GraphQL (with persisted queries)
- Event-driven by default with configurable backend (Kafka for microservices, Spring Events for monoliths)
- Multi-tenant support with schema-per-tenant pattern
- Hexagonal architecture (domain, application, infrastructure, interfaces) organized as modules
- OpenTelemetry instrumentation
- Security: Argon2id, MFA, RBAC
- Testcontainers integration tests that work in both modes

**Technology Stack**:

- Spring Boot 3.4.x
- Kotlin 2.0.x
- Gradle Kotlin DSL
- PostgreSQL 16 with Flyway
- Redis + Caffeine caching
- Kafka (optional, configurable)
- OpenTelemetry + Micrometer

**Directory Structure** (Modular Organization):

```
kotlin-spring-boot-enterprise/
├── gradle/
├── modules/                          # Modular structure
│   ├── shared/                       # REQUIRED: Shared kernel (domain-agnostic)
│   │   └── src/main/kotlin/
│   │       └── com/example/shared/
│   │           ├── events/           # Domain event interfaces
│   │           ├── types/            # Value objects (Email, Money, etc.)
│   │           └── tenant/           # Multi-tenant context
│   ├── identity/                     # EXAMPLE: Identity module (optional)
│   │   └── src/main/kotlin/
│   │       └── com/example/identity/
│   │           ├── domain/           # Domain layer
│   │           ├── application/      # Application layer
│   │           ├── infrastructure/   # Infrastructure layer
│   │           └── interfaces/       # Interface layer (REST, GraphQL)
│   └── orders/                       # EXAMPLE: Orders module (optional)
│       └── src/main/kotlin/
│           └── com/example/orders/
│               ├── domain/
│               ├── application/
│               ├── infrastructure/
│               └── interfaces/
├── app/                              # REQUIRED: Application entry point
│   └── src/
│       ├── main/
│       │   ├── kotlin/
│       │   │   └── com/example/
│       │   │       ├── Application.kt  # Main class
│       │   │       └── config/         # Infrastructure configuration
│       │   └── resources/
│       │       ├── application.yml              # Base configuration
│       │       ├── application-local.yml        # Local/monolith mode
│       │       ├── application-prod.yml         # Production/microservices mode
│       │       ├── application-prod-monolith.yml
│       │       ├── application-prod-microservices.yml
│       │       ├── db/migration/                # Flyway migrations
│       │       └── graphql/                     # GraphQL schemas
│       └── test/
│           ├── kotlin/
│           │   └── com/example/project/
│           │       ├── integration/      # Integration tests
│           │       ├── modulith/         # Module integration tests
│           │       ├── contract/         # Contract tests
│           │       └── unit/             # Unit tests
│           └── resources/
│               └── testcontainers/       # Test configurations
├── docker-compose.yml                    # Monolith mode (default)
├── docker-compose.microservices.yml      # Microservices mode
├── Dockerfile.monolith                   # Single application image
├── Dockerfile.service                    # Per-service image template
├── build.gradle.kts                      # Root build file
├── settings.gradle.kts                   # Module configuration
├── MIGRATION.md                          # Monolith to microservices guide
└── README.md
```

**Architecture Modes**:

The boilerplate supports running microservices in two modes with the same codebase:

1. **Monolith Mode** (Development, Testing, CI/CD):
   - **When to Use**:
     - Local development (faster startup, no Docker overhead, easier debugging)
     - CI/CD pipelines (faster test execution, simpler setup, lower resource usage)
     - Integration testing (test cross-service interactions without network complexity)
     - Developer onboarding (simpler setup, single IDE debug session)
     - Troubleshooting/debugging (step through entire request flow, single log stream)
   - **Characteristics**:
     - All services run in single JVM process
     - Inter-service communication via Spring Events (in-process, synchronous)
     - Shared database with service-specific schemas (or separate databases if needed)
     - Startup time: ~5-10 seconds (vs 30-60 seconds for multiple containers)
     - Memory usage: ~500MB-1GB (vs 2-4GB for multiple containers)
     - Single log stream (easier to follow request flow)
     - Breakpoints work across all services in single debug session
     - No network latency between services
     - No Docker/Kubernetes required

2. **Microservices Mode** (Production, Staging):
   - **When to Use**:
     - Production deployment (independent scaling, fault isolation)
     - Staging environment (production-like testing)
     - Load testing (test individual service scaling)
     - Team autonomy (different teams deploy independently)
   - **Characteristics**:
     - Each service runs as separate process/container
     - Inter-service communication via Kafka (asynchronous) or REST/gRPC (synchronous)
     - Separate databases per service (true data isolation)
     - Independent scaling and deployment
     - Fault isolation (one service failure doesn't crash others)
     - Technology diversity per service (if needed)
     - Distributed tracing required for debugging

**Configuration Profiles**:

- `local`: Monolith mode for local development (default)
- `ci`: Monolith mode for CI/CD pipelines (fast tests)
- `integration-test`: Monolith mode for integration testing
- `staging`: Microservices mode (production-like environment)
- `production`: Microservices mode (full distribution)

**Mode Selection Logic**:

```kotlin
// Automatic mode detection based on environment and test type
val deploymentMode = when {
    // Local development
    System.getenv("SPRING_PROFILES_ACTIVE")?.contains("local") == true -> DeploymentMode.MONOLITH
    
    // CI/CD - depends on test type
    System.getenv("TEST_TYPE") == "unit" -> DeploymentMode.MONOLITH
    System.getenv("TEST_TYPE") == "component" -> DeploymentMode.MONOLITH
    System.getenv("TEST_TYPE") == "integration" -> DeploymentMode.MICROSERVICES
    System.getenv("TEST_TYPE") == "e2e" -> DeploymentMode.MICROSERVICES
    System.getenv("TEST_TYPE") == "contract" -> DeploymentMode.MICROSERVICES
    
    // Kubernetes = always microservices
    System.getenv("KUBERNETES_SERVICE_HOST") != null -> DeploymentMode.MICROSERVICES
    
    // Staging/Production
    System.getenv("SPRING_PROFILES_ACTIVE")?.contains("staging") == true -> DeploymentMode.MICROSERVICES
    System.getenv("SPRING_PROFILES_ACTIVE")?.contains("prod") == true -> DeploymentMode.MICROSERVICES
    
    // Default to monolith for simplicity (local dev)
    else -> DeploymentMode.MONOLITH
}
```

### 2. Flutter + Melos Monorepo Boilerplate

**Purpose**: Provide a scalable Flutter monorepo structure for building multi-platform applications (web, desktop, mobile) with shared packages and domain-specific overlays.

**Key Features**:

- Melos workspace management
- Shared UI kit with theming
- API client with GraphQL code generation
- Offline-first architecture with SQLite
- State management (Riverpod/Bloc)
- PKCE OAuth2 authentication
- White-label theming support
- OpenTelemetry + Sentry integration

**Directory Structure**:

```
flutter-melos-monorepo/
├── melos.yaml                    # Melos configuration
├── packages/
│   ├── core/                     # Core packages
│   │   ├── api_client/           # GraphQL/REST client
│   │   ├── auth/                 # Authentication
│   │   ├── storage/              # Local storage (SQLite)
│   │   ├── models/               # Shared data models
│   │   └── ui_kit/               # Design system
│   ├── features/                 # Feature packages
│   │   ├── dashboard/
│   │   ├── settings/
│   │   └── profile/
│   └── overlays/                 # Domain-specific overlays
│       ├── healthcare/           # Healthcare features (optional)
│       ├── education/            # Education features (optional)
│       └── ecommerce/            # E-commerce features (optional)
├── apps/
│   ├── admin_app/                # Admin console
│   ├── mobile_app/               # Mobile app
│   └── web_app/                  # Web app
├── tools/
│   └── code_generation/          # Code gen scripts
├── pubspec.yaml
└── README.md
```

**Melos Scripts**:

- `melos bootstrap`: Link all packages
- `melos test`: Run all tests
- `melos lint`: Lint all packages
- `melos build:web`: Build web apps
- `melos build:mobile`: Build mobile apps
- `melos generate`: Run code generation

### 3. Multi-Tenant PostgreSQL Knowledge Base

**Purpose**: Comprehensive documentation on implementing multi-tenant PostgreSQL databases with proper isolation, performance, and security.

**Topics Covered**:

1. **Schema-per-Tenant Pattern**
   - Tenant routing via headers/JWT
   - Dynamic schema switching
   - Connection pooling with PgBouncer
   - Schema provisioning automation

2. **Row-Level Security (RLS) Pattern**
   - RLS policies for tenant isolation
   - Performance considerations
   - When to use RLS vs schema-per-tenant

3. **Tenant Management**
   - Onboarding workflows
   - Data migration strategies
   - Backup and restore per tenant
   - Tenant deprovisioning

4. **Performance Optimization**
   - Connection pooling strategies
   - Query optimization for multi-tenant
   - Index strategies
   - Partitioning considerations

5. **Code Examples**
   - Kotlin/Spring Boot tenant context
   - Flyway multi-tenant migrations
   - Testcontainers multi-tenant tests

### 4. Healthcare Interoperability Knowledge Base

**Purpose**: Documentation for implementing healthcare data exchange using FHIR and related standards (optional, for healthcare projects).

**Topics Covered**:

1. **FHIR Fundamentals**
   - FHIR R4 and R5 resource models
   - RESTful API patterns
   - Search parameters
   - Capability statements

2. **Common Resources**
   - Patient, Practitioner, Organization
   - Observation, Condition, Medication
   - Encounter, Appointment
   - DocumentReference, DiagnosticReport

3. **Integration Patterns**
   - HL7 v2 to FHIR conversion
   - C-CDA document generation
   - DICOM integration
   - Bulk Data export

4. **Security and Compliance**
   - SMART on FHIR authorization
   - HIPAA compliance
   - Audit logging
   - Consent management

5. **Code Examples**
   - FHIR resource creation in Kotlin
   - FHIR validation
   - FHIR search implementation

### 5. BPM and Workflow Orchestration Knowledge Base

**Purpose**: Documentation for implementing business process management and workflow orchestration using JSON-based definitions.

**Topics Covered**:

1. **BPMN Concepts**
   - Process models
   - Tasks (user, service, script)
   - Gateways (exclusive, parallel, inclusive)
   - Events (start, end, timer, message)
   - Subprocesses and compensation

2. **JSON Workflow Definition Language**
   - Schema structure
   - Node types and properties
   - Edge definitions and conditions
   - Variable bindings
   - Form definitions

3. **Execution Engine Architecture**
   - State machine design
   - Persistence strategies
   - Recovery and retry
   - Versioning and migration

4. **Human Task Management**
   - Task assignment strategies
   - Inbox patterns
   - Escalation and delegation
   - Form rendering

5. **Monitoring and Analytics**
   - Process metrics
   - SLA tracking
   - Bottleneck detection
   - Audit trails

6. **Code Examples**
   - Workflow definition examples
   - Kotlin workflow engine implementation
   - Task handler patterns

### 6. Observability Stack Knowledge Base

**Purpose**: Comprehensive guide for implementing full-stack observability with OpenTelemetry, Prometheus, Grafana, Loki, and Tempo.

**Topics Covered**:

1. **OpenTelemetry Integration**
   - SDK setup for Spring Boot
   - SDK setup for Flutter
   - OTLP exporter configuration
   - Context propagation
   - Baggage and attributes

2. **Metrics with Prometheus**
   - Metric types (counter, gauge, histogram)
   - Custom metrics in Spring Boot
   - Prometheus configuration
   - Alerting rules
   - Recording rules

3. **Dashboards with Grafana**
   - Dashboard design principles
   - Provisioning dashboards
   - Variables and templating
   - Alerting configuration
   - Example dashboards for microservices

4. **Logs with Loki**
   - Structured logging (ECS format)
   - Log aggregation
   - LogQL queries
   - Log correlation with traces

5. **Traces with Tempo**
   - Distributed tracing
   - Span design
   - Trace sampling strategies
   - Trace-to-metrics correlation

6. **Tenant-Aware Observability**
   - Tenant labels in metrics
   - Tenant filtering in dashboards
   - Per-tenant alerting

7. **Code Examples**
   - OpenTelemetry instrumentation
   - Custom metrics
   - Structured logging
   - Correlation IDs

### 7. MinIO Object Storage Knowledge Base

**Purpose**: Documentation for implementing S3-compatible object storage with MinIO, including compliance features.

**Topics Covered**:

1. **MinIO Fundamentals**
   - S3 API compatibility
   - Bucket and object operations
   - Multipart uploads
   - Presigned URLs

2. **Security and Compliance**
   - Object locking (WORM)
   - Versioning
   - Encryption at rest
   - Encryption in transit
   - Bucket policies and IAM

3. **Audit and Governance**
   - Audit logging
   - Lifecycle policies
   - Retention policies
   - Legal holds

4. **High Availability**
   - Replication
   - Erasure coding
   - Disaster recovery
   - Backup strategies

5. **Healthcare Compliance**
   - HIPAA requirements
   - GDPR considerations
   - Audit trail requirements

6. **Code Examples**
   - MinIO client in Kotlin
   - Bucket policy templates
   - Lifecycle configuration

### 8. Kafka Event-Driven Architecture Knowledge Base

**Purpose**: Comprehensive guide for implementing event-driven architecture with Kafka.

**Topics Covered**:

1. **Kafka Fundamentals**
   - Topics, partitions, replicas
   - Producers and consumers
   - Consumer groups
   - Offset management

2. **Event Design**
   - Event schema design
   - Event versioning
   - Event naming conventions
   - Tenant-aware topics

3. **Patterns**
   - Event sourcing
   - CQRS with Kafka
   - Outbox pattern
   - Saga pattern
   - Change Data Capture (CDC)

4. **Reliability**
   - Idempotency
   - Exactly-once semantics
   - Dead letter queues
   - Retry strategies
   - Circuit breakers

5. **Kafka Streams**
   - Stream processing
   - Stateful operations
   - Windowing
   - Joins

6. **Monitoring**
   - Kafka metrics
   - Consumer lag monitoring
   - Alerting strategies

7. **Code Examples**
   - Kafka producer in Kotlin
   - Kafka consumer with error handling
   - Event schema templates
   - Outbox pattern implementation

### 9. Ansible Multi-Tenant Provisioning Operations

**Purpose**: Ansible playbooks for automating multi-tenant infrastructure provisioning.

**Playbooks Included**:

1. **PostgreSQL Multi-Tenant Setup**
   - Schema provisioning per tenant
   - User and role creation
   - Connection pooling setup
   - Backup configuration

2. **Kafka Topic Management**
   - Topic creation with tenant prefixes
   - ACL configuration
   - Retention policies
   - Monitoring setup

3. **MinIO Bucket Provisioning**
   - Bucket creation per tenant
   - Policy assignment
   - Encryption configuration
   - Lifecycle rules

4. **Redis Configuration**
   - Namespace setup
   - Eviction policies
   - Persistence configuration

5. **Monitoring Stack Deployment**
   - Prometheus installation
   - Grafana setup with datasources
   - Loki deployment
   - Tempo configuration
   - Dashboard provisioning

6. **Sentry Self-Hosted**
   - Sentry deployment
   - Project creation
   - DSN management
   - Integration configuration

7. **Tenant Onboarding Workflow**
   - End-to-end tenant provisioning
   - Database schema creation
   - Kafka topics
   - Storage buckets
   - Initial configuration

8. **Tenant Offboarding**
   - Data archival
   - Resource cleanup
   - Audit trail preservation

**Inventory Structure**:

```
ansible/
├── inventories/
│   ├── dev/
│   ├── staging/
│   └── production/
├── playbooks/
│   ├── tenant-onboarding.yml
│   ├── tenant-offboarding.yml
│   ├── postgresql-setup.yml
│   ├── kafka-setup.yml
│   ├── minio-setup.yml
│   ├── monitoring-stack.yml
│   └── sentry-setup.yml
├── roles/
│   ├── postgresql/
│   ├── kafka/
│   ├── minio/
│   ├── redis/
│   ├── prometheus/
│   ├── grafana/
│   ├── loki/
│   ├── tempo/
│   └── sentry/
└── group_vars/
    ├── all.yml
    ├── dev.yml
    ├── staging.yml
    └── production.yml
```

### 10. White-Labeling and Theming Best Practices

**Purpose**: Documentation for implementing tenant-specific branding and theming.

**Topics Covered**:

1. **Runtime Theme Configuration**
   - Theme data models
   - Theme storage strategies
   - Theme caching
   - Theme versioning

2. **Frontend Theming**
   - Flutter theme switching
   - CSS custom properties
   - Design tokens
   - Component theming

3. **Asset Management**
   - Logo and image storage
   - CDN integration
   - Asset versioning
   - Fallback strategies

4. **Custom Domains**
   - Domain mapping
   - SSL certificate management
   - DNS configuration
   - Subdomain strategies

5. **Email and PDF Branding**
   - Email template customization
   - PDF watermarks and headers
   - Dynamic content injection

6. **Code Examples**
   - Theme loading in Flutter
   - Theme API endpoints
   - Branding configuration schemas

### 11. Real-Time Bidirectional Communication Patterns

**Purpose**: Comprehensive documentation and implementation patterns for real-time bidirectional communication supporting chat, gaming, voice/video, IoT, live collaboration, and real-time notifications.

**Technology Coverage**:

- **WebSocket**: Full-duplex bidirectional communication with STOMP/SockJS
- **WebRTC**: Peer-to-peer audio/video and data channels
- **gRPC Streaming**: Bidirectional streaming for service-to-service communication
- **MQTT**: Lightweight pub/sub for IoT and mobile devices
- **Server-Sent Events (SSE)**: Unidirectional server-to-client streaming

**Topics Covered**:

1. **WebSocket Patterns**
   - STOMP protocol for pub/sub messaging
   - Multi-tenant message routing and isolation
   - Connection lifecycle management (connect, disconnect, reconnect)
   - Message acknowledgment and delivery guarantees
   - Scaling with Redis pub/sub or Kafka backplane
   - Sticky sessions vs session replication
   - Authentication and authorization (JWT in handshake)
   - User-specific and broadcast messaging
   - Heartbeat and timeout configuration

2. **WebRTC Patterns**
   - Peer-to-peer audio/video communication
   - Data channels for low-latency gaming and file transfer
   - Signaling server implementation (WebSocket-based)
   - STUN/TURN server configuration
   - SFU (Selective Forwarding Unit) for multi-party calls
   - Screen sharing and media stream management
   - Bandwidth optimization and adaptive bitrate
   - NAT traversal and firewall handling

3. **gRPC Bidirectional Streaming**
   - Client streaming, server streaming, and bidirectional streaming
   - Reactive gRPC with Spring WebFlux
   - Protobuf schema design for streaming
   - Flow control and backpressure handling
   - Multi-tenant context propagation in streams
   - Error handling and retry strategies
   - Load balancing for streaming RPCs

4. **MQTT Patterns**
   - Lightweight pub/sub for IoT and mobile devices
   - QoS levels (0, 1, 2) and delivery guarantees
   - Topic design and hierarchical naming
   - Retained messages and last will testament
   - MQTT over WebSocket for browser clients
   - Multi-tenant topic isolation
   - Broker clustering and load balancing

5. **Server-Sent Events (SSE)**
   - Unidirectional server-to-client streaming
   - Automatic reconnection and event IDs
   - Use cases (live feeds, notifications, progress updates)
   - Multi-tenant event filtering
   - Connection timeout and retry configuration

6. **Protocol Selection Decision Matrix**
   - **WebSocket**: Chat, gaming, collaboration, real-time dashboards (50-100ms latency)
   - **WebRTC**: Voice/video calls, peer-to-peer gaming, screen sharing (20-50ms latency)
   - **gRPC**: Service-to-service streaming, high-throughput pipelines (10-50ms latency)
   - **MQTT**: IoT devices, mobile apps, telemetry (100-200ms latency, QoS guarantees)
   - **SSE**: Live feeds, notifications, one-way server push (100-200ms latency)

7. **Multi-Tenant Considerations**
   - Tenant-specific WebSocket endpoints or topic prefixes
   - Tenant context propagation in WebSocket sessions
   - Tenant-aware message routing and filtering
   - Tenant isolation in shared connections
   - Per-tenant connection limits and rate limiting
   - Tenant-specific TURN/STUN configuration for WebRTC

8. **Scaling and High Availability**
   - Horizontal scaling with Redis pub/sub or Kafka for WebSocket
   - Load balancer configuration (ALB, NGINX) for WebSocket
   - WebRTC SFU architecture for multi-party calls
   - MQTT broker clustering
   - Connection pooling and resource management
   - Session affinity strategies

9. **Security Patterns**
   - WebSocket authentication (JWT in handshake, STOMP headers)
   - Authorization for topics/channels
   - Message encryption for sensitive data
   - Rate limiting and DDoS protection
   - CORS configuration for WebSocket
   - WebRTC security (DTLS-SRTP, secure signaling)

10. **Observability**
    - WebSocket connection metrics (active connections, messages/sec)
    - WebRTC quality metrics (packet loss, jitter, bitrate)
    - gRPC streaming metrics (stream duration, message rate)
    - MQTT broker metrics (subscriptions, throughput)
    - Distributed tracing for real-time message flows
    - Alerting for connection failures and latency spikes

11. **Spring Boot Implementation**
    - WebSocket with STOMP configuration
    - Multi-tenant message broker setup
    - User-specific and broadcast messaging
    - Redis pub/sub for horizontal scaling
    - gRPC bidirectional streaming services
    - SSE with SseEmitter
    - Example chat and notification implementations

12. **Flutter Implementation**
    - web_socket_channel package integration
    - Socket.IO client for STOMP compatibility
    - flutter_webrtc for audio/video
    - Automatic reconnection logic
    - Message queuing during disconnection
    - Example chat, video call, and live feed UIs

13. **Testing Strategies**
    - WebSocket integration tests with Testcontainers
    - Load testing for concurrent connections (Gatling, K6)
    - WebRTC testing with mock peers
    - gRPC streaming tests with reactive utilities
    - MQTT broker testing with Mosquitto

14. **Use Case Examples**
    - Real-time chat application (WebSocket + STOMP)
    - Video conferencing (WebRTC + WebSocket signaling)
    - Live gaming with voice chat (WebRTC data channels + audio)
    - IoT telemetry dashboard (MQTT + SSE)
    - Collaborative document editing (WebSocket + operational transforms)
    - Live notifications and feeds (SSE or WebSocket)
    - Real-time analytics dashboard (WebSocket or SSE)

15. **Code Examples**
    - Kotlin WebSocket controller with STOMP
    - Kotlin gRPC bidirectional streaming service
    - Kotlin SSE endpoint with SseEmitter
    - Dart WebSocket client with reconnection
    - Dart WebRTC peer connection management
    - MQTT topic design for multi-tenant IoT

## Data Models

### Tenant Context

```kotlin
data class TenantContext(
    val tenantId: UUID,
    val schema: String,
    val features: Set<String>,
    val branding: BrandingConfig?

data class BrandingConfig(
    val primaryColor: String,
    val secondaryColor: String,
    val logoUrl: String,
    val faviconUrl: String,
    val customDomain: String?
```

### Domain Event

```kotlin
sealed interface DomainEvent {
    val eventId: UUID
    val tenantId: UUID
    val occurredAt: Instant
    val aggregateId: UUID
    val aggregateType: String
    val eventType: String
    val version: Int
}

data class UserCreatedEvent(
    override val eventId: UUID = UUID.randomUUID(),
    override val tenantId: UUID,
    override val occurredAt: Instant = Instant.now(),
    override val aggregateId: UUID,
    override val aggregateType: String = "User",
    override val eventType: String = "UserCreated",
    override val version: Int = 1,
    val userId: UUID,
    val email: String,
    val name: String
) : DomainEvent
```

### Workflow Definition (JSON Schema)

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "required": ["id", "version", "metadata", "graph"],
  "properties": {
    "id": { "type": "string" },
    "version": { "type": "string" },
    "metadata": {
      "type": "object",
      "properties": {
        "name": { "type": "string" },
        "description": { "type": "string" },
        "tags": { "type": "array", "items": { "type": "string" } }
      }
    },
    "context": {
      "type": "object",
      "properties": {
        "inputs": { "type": "object" },
        "outputs": { "type": "object" },
        "variables": { "type": "object" }
      }
    },
    "graph": {
      "type": "object",
      "required": ["nodes", "edges"],
      "properties": {
        "nodes": {
          "type": "array",
          "items": {
            "type": "object",
            "required": ["id", "type"],
            "properties": {
              "id": { "type": "string" },
              "type": { "enum": ["start.event", "end.event", "user.task", "service.task", "exclusive.gateway", "parallel.gateway"] },
              "name": { "type": "string" },
              "config": { "type": "object" }
            }
          }
        },
        "edges": {
          "type": "array",
          "items": {
            "type": "object",
            "required": ["from", "to"],
            "properties": {
              "from": { "type": "string" },
              "to": { "type": "string" },
              "condition": { "type": "string" }
            }
          }
        }
      }
    }
  }
}
```

## Error Handling

### Multi-Tenant Errors

```kotlin
sealed class TenantException(message: String) : RuntimeException(message) {
    class TenantNotFound(tenantId: UUID) : TenantException("Tenant not found: $tenantId")
    class TenantDisabled(tenantId: UUID) : TenantException("Tenant disabled: $tenantId")
    class TenantContextMissing : TenantException("Tenant context not set")
}
```

### Event Publishing Errors

```kotlin
sealed class EventPublishingException(message: String, cause: Throwable? = null) : RuntimeException(message, cause) {
    class KafkaUnavailable(cause: Throwable) : EventPublishingException("Kafka unavailable", cause)
    class SerializationFailed(eventType: String, cause: Throwable) : EventPublishingException("Failed to serialize event: $eventType", cause)
}
```

## Testing Strategy

### Test Types and Deployment Modes

| Test Type | Mode | Reason | Example |
|-----------|------|--------|---------|
| **Unit Tests** | Monolith | Test service logic in isolation, fastest execution | Test `OrderService.calculateTotal()` |
| **Component Tests** | Monolith | Test single service with dependencies (DB, cache), faster than containers | Test `OrderService` with real database |
| **Integration Tests** | **Microservices** | Test cross-service interactions with real network calls, validate service boundaries | Test order creation triggering inventory update via Kafka |
| **E2E Tests** | **Microservices** | Test complete user flows through multiple services, production-like | Test checkout flow: cart → order → payment → fulfillment |
| **Contract Tests** | **Microservices** | Validate service contracts over network (Pact, Spring Cloud Contract) | Verify OrderService API contract with InventoryService |
| **Performance Tests** | **Microservices** | Test under load with network latency, measure service-level performance | Load test OrderService with 1000 req/s |
| **Chaos Tests** | **Microservices** | Test failure scenarios, circuit breakers, retries | Kill InventoryService, verify OrderService handles gracefully |

### CI/CD Pipeline Strategy

```yaml
# Example GitHub Actions workflow
jobs:
  unit-tests:
    runs-on: ubuntu-latest
    env:
      TEST_TYPE: unit
      SPRING_PROFILES_ACTIVE: test
    steps:
      - run: ./gradlew test  # Runs in monolith mode (fast)
  
  component-tests:
    runs-on: ubuntu-latest
    env:
      TEST_TYPE: component
      SPRING_PROFILES_ACTIVE: test
    steps:
      - run: ./gradlew componentTest  # Runs in monolith mode with Testcontainers
  
  integration-tests:
    runs-on: ubuntu-latest
    env:
      TEST_TYPE: integration
      SPRING_PROFILES_ACTIVE: test-microservices
    steps:
      - run: docker-compose -f docker-compose.test.yml up -d
      - run: ./gradlew integrationTest  # Runs in microservices mode
  
  e2e-tests:
    runs-on: ubuntu-latest
    env:
      TEST_TYPE: e2e
      SPRING_PROFILES_ACTIVE: test-microservices
    steps:
      - run: docker-compose -f docker-compose.test.yml up -d
      - run: ./gradlew e2eTest  # Runs in microservices mode
```

### Unit Tests

- Domain logic testing
- Use case testing
- Event handler testing
- Mapper testing

### Integration Tests

- REST API testing with Testcontainers
- GraphQL API testing
- Kafka event publishing/consuming
- Database operations with multi-tenant context
- Cache operations

### Contract Tests

- REST API contracts (Spring Cloud Contract or Pact)
- GraphQL schema validation
- Event schema validation
- FHIR resource validation (healthcare projects)

### End-to-End Tests

- Full workflow execution
- Multi-tenant isolation verification
- Authentication and authorization flows
- Event-driven process completion

## Deployment Architecture

### Monolith Mode

```
┌─────────────────────────────────────┐
│     Spring Boot Application         │
│  ┌──────────────────────────────┐  │
│  │   REST + GraphQL APIs        │  │
│  └──────────────────────────────┘  │
│  ┌──────────────────────────────┐  │
│  │   Spring Events (in-process) │  │
│  └──────────────────────────────┘  │
│  ┌──────────────────────────────┐  │
│  │   PostgreSQL (multi-schema)  │  │
│  └──────────────────────────────┘  │
│  ┌──────────────────────────────┐  │
│  │   Caffeine Cache             │  │
│  └──────────────────────────────┘  │
└─────────────────────────────────────┘
```

### Microservices Mode

```
┌──────────────┐  ┌──────────────┐  ┌──────────────┐
│  Service A   │  │  Service B   │  │  Service C   │
│  REST+GraphQL│  │  REST+GraphQL│  │  REST+GraphQL│
└──────┬───────┘  └──────┬───────┘  └──────┬───────┘
       │                 │                 │
       └─────────────────┼─────────────────┘
                         │
                    ┌────▼────┐
                    │  Kafka  │
                    └────┬────┘
                         │
       ┌─────────────────┼─────────────────┐
       │                 │                 │
┌──────▼───────┐  ┌──────▼───────┐  ┌──────▼───────┐
│ PostgreSQL A │  │ PostgreSQL B │  │ PostgreSQL C │
└──────────────┘  └──────────────┘  └──────────────┘
       │                 │                 │
┌──────▼───────┐  ┌──────▼───────┐  ┌──────▼───────┐
│   Redis A    │  │   Redis B    │  │   Redis C    │
└──────────────┘  └──────────────┘  └──────────────┘
```

## Security Considerations

### Multi-Tenant Isolation

- Schema-level isolation in PostgreSQL
- Tenant context validation on every request
- Tenant-aware caching with namespace prefixes
- Kafka topic ACLs per tenant
- MinIO bucket policies per tenant

### Authentication and Authorization

- PKCE OAuth2 for public clients
- JWT with tenant claim
- MFA support (TOTP, WebAuthn)
- RBAC with tenant-scoped roles
- API key authentication for service-to-service

### Data Protection

- Encryption at rest (database, object storage)
- Encryption in transit (TLS 1.2+)
- Secrets management (Vault, sealed secrets)
- PII/PHI handling guidelines
- Audit logging for sensitive operations

## Performance Optimization

### Caching Strategy

- L1: Caffeine (in-process)
- L2: Redis (distributed)
- Cache invalidation via events
- Tenant-aware cache keys

### Database Optimization

- Connection pooling with PgBouncer
- Read replicas for queries
- Partitioning for large tables
- Index optimization per tenant

### Event Processing

- Batch processing for high volume
- Parallel consumer groups
- Backpressure handling
- Dead letter queue for failures

## Observability

### Metrics

- Request rate, latency, error rate (RED)
- Database connection pool metrics
- Cache hit/miss rates
- Kafka consumer lag
- Tenant-specific metrics

### Logs

- Structured JSON logging (ECS format)
- Correlation IDs across services
- Tenant ID in every log entry
- Log levels per environment

### Traces

- Distributed tracing with OpenTelemetry
- Span attributes for tenant, user, operation
- Trace sampling strategies
- Trace-to-log correlation

### Dashboards

- Service health overview
- Tenant usage metrics
- Error rate by tenant
- Performance percentiles
- Infrastructure metrics

## Monolith Mode Benefits and Trade-offs

### Benefits of Monolith Mode for Development/Testing

**Development Velocity**:

- **40% faster development cycles** (based on industry reports)
- Instant code changes (no container rebuilds)
- Single IDE debug session (step through entire flow)
- Faster startup: 5-10 seconds vs 30-60 seconds for Docker Compose
- No Docker overhead on developer machines

**Testing Efficiency**:

- **3-5x faster unit and component tests** (no container orchestration)
- Simpler test setup for isolated service testing
- Lower resource usage in CI for unit/component tests
- **Integration and E2E tests use microservices mode** for production-like validation
- Deterministic unit test execution (no network timing issues)

**Debugging Simplicity**:

- Single log stream (follow entire request flow)
- Breakpoints work across all services
- No distributed tracing complexity
- Easier to reproduce issues
- Simpler troubleshooting (no network/container issues)

**Developer Experience**:

- Simpler onboarding (no Docker/K8s knowledge required)
- Lower barrier to entry for new developers
- Faster feedback loops
- Less cognitive load (no container management)

### Trade-offs

**What You Lose in Monolith Mode**:

- No independent service scaling (not needed for dev/test)
- No fault isolation (acceptable for dev/test)
- No technology diversity per service (rarely needed)
- No production-like network behavior (staging/prod use microservices mode)

**What You Keep**:

- Service boundaries (enforced by module structure)
- Event-driven architecture (Spring Events instead of Kafka)
- Clean architecture (hexagonal/ports-adapters)
- Testability (same tests work in both modes)
- Migration path (switch to microservices mode with config change)

### When to Use Each Mode

| Scenario | Mode | Reason |
|----------|------|--------|
| Local development | Monolith | Faster startup, easier debugging, no Docker |
| Unit tests | Monolith | Faster execution, simpler setup, test service logic in isolation |
| Component tests | Monolith | Test single service with dependencies, faster than containers |
| Integration tests (cross-service) | **Microservices** | Test real network calls, service boundaries, failure scenarios |
| E2E tests | **Microservices** | Test production-like behavior, full system integration |
| Contract tests | **Microservices** | Validate service contracts over network |
| Developer onboarding | Monolith | Simpler setup, lower learning curve |
| Troubleshooting bugs | Monolith (initially) | Single debug session, easier to reproduce; switch to Microservices if network-related |
| Staging environment | Microservices | Production-like testing |
| Production | Microservices | Independent scaling, fault isolation |
| Load testing | Microservices | Test individual service scaling, network behavior under load |
| Chaos testing | Microservices | Test failure scenarios, resilience patterns |
| Demo environments | Either | Monolith for simplicity, Microservices for realism |

## Migration Path

### From Existing Projects

1. Identify current architecture (monolith vs microservices)
2. Assess multi-tenancy requirements
3. Plan event-driven migration
4. Implement observability first
5. Gradual migration of modules
6. Parallel run and validation
7. Cutover and monitoring

### From Monolith to Microservices

1. Identify bounded contexts
2. Extract domain events
3. Implement event publishing
4. Create new microservice with boilerplate
5. Migrate functionality incrementally
6. Switch to Kafka from Spring Events
7. Decompose database schemas

## Documentation Standards

### Knowledge Base Articles

- Clear problem statement
- Step-by-step guides
- Code examples in Kotlin and Dart
- Diagrams (Mermaid)
- References to related articles
- Last updated date

### Code Templates

- Placeholder markers ({{variable}})
- Inline comments explaining purpose
- Example usage
- Related templates referenced

### Best Practices

- Principle statement
- Rationale
- Examples (good and bad)
- When to apply
- Trade-offs

### Operations Guides

- Prerequisites
- Step-by-step procedures
- Verification steps
- Troubleshooting section
- Rollback procedures

## Maintenance and Updates

### Version Control

- All resources in Git
- Semantic versioning for boilerplates
- Changelog for major updates
- Deprecation notices

### Review Process

- Peer review for new content
- Technical accuracy validation
- Code example testing
- Link validation

### Continuous Improvement

- Feedback collection
- Usage analytics
- Regular audits
- Community contributions

## Web3 Capability Architecture

**All projects are Web3-capable but default to Web2 mode for simplicity.**

### Three Configurable Modes

Applications can be configured to run in one of three modes via environment variable:

```bash
# Set mode via environment variable
export WEB3_MODE=web2    # Default: Traditional architecture only
export WEB3_MODE=web3    # Full Web3: Wallet-only, blockchain-first
export WEB3_MODE=hybrid  # Both: Users choose their preference
```

| Feature | Web2 Mode (Default) | Hybrid Mode | Web3 Mode |
|---------|---------------------|-------------|-----------|
| **Authentication** | Email/password, OAuth2, JWT | Email/password OR wallet signature | Wallet signature only (SIWE) |
| **User Identity** | Database user records | Database + optional wallet | Wallet addresses (0x...) |
| **Data Storage** | PostgreSQL, Redis, MinIO | PostgreSQL + optional IPFS | IPFS + blockchain (PostgreSQL for indexing) |
| **Payments** | Stripe, PayPal, credit cards | Traditional OR crypto | Cryptocurrency, tokens, smart contracts |
| **Asset Ownership** | Database records | Database OR NFTs | NFTs on blockchain |
| **Access Control** | RBAC in database | RBAC OR token-gated | Token-gated access, NFT ownership |
| **Transactions** | Database transactions | Database OR blockchain | Blockchain transactions (immutable) |
| **UI Elements** | No wallet buttons | Wallet button optional | Wallet button required |
| **Dependencies** | Standard libraries | Standard + Web3 libraries | Web3 libraries only |

### Mode Selection Strategy

**Web2 Mode (Default):**

- **Use When**: Traditional enterprise applications, regulated industries, ease of use priority
- **Examples**: Healthcare systems, education platforms, internal tools, B2B SaaS
- **Benefits**: Simpler onboarding, no crypto knowledge required, faster transactions, lower costs

**Web3 Mode:**

- **Use When**: Fully decentralized applications, crypto-native products, blockchain-first
- **Examples**: DeFi platforms, NFT marketplaces, DAOs, Web3 games, decentralized social networks
- **Benefits**: True decentralization, censorship resistance, transparent transactions, user-owned data

**Hybrid Mode:**

- **Use When**: Gradual Web3 adoption, serving both traditional and crypto users
- **Examples**: E-commerce with crypto payments, loyalty programs with tokens, content platforms with NFTs
- **Benefits**: Flexibility, wider user base, gradual migration path, best of both worlds

### Backend Web3 Integration (Spring Boot + Kotlin)

**Libraries:**

- **Web3j**: Ethereum/EVM blockchain interaction
- **Nethereum** (alternative for .NET)
- **Ethers.kt**: Kotlin-first Ethereum library

**Capabilities:**

- Smart contract deployment and interaction
- Wallet signature verification for authentication
- Transaction signing and broadcasting
- Event listening from smart contracts
- Gas estimation and optimization
- Multi-chain support (Ethereum, Polygon, BSC, Arbitrum, etc.)

**Example Architecture:**

```kotlin
// Web3 Service Layer
@Service
class Web3Service(
    private val web3j: Web3j,
    private val contractService: SmartContractService
) {
    fun verifyWalletSignature(address: String, signature: String, message: String): Boolean {
        // Verify ECDSA signature
    }
    
    fun callSmartContract(contractAddress: String, method: String, params: List<Any>): Any {
        // Interact with smart contract
    }
}

// Hybrid Authentication
@Service
class HybridAuthService(
    private val web2AuthService: Web2AuthService,
    private val web3Service: Web3Service
) {
    fun authenticate(request: AuthRequest): AuthResponse {
        return when (request.type) {
            AuthType.EMAIL_PASSWORD -> web2AuthService.authenticate(request)
            AuthType.WALLET_SIGNATURE -> authenticateWithWallet(request)
            AuthType.HYBRID -> authenticateHybrid(request)
        }
    }
}
```

### Frontend Web3 Integration (Flutter)

**Libraries:**

- **WalletConnect**: Mobile wallet connections (iOS, Android)
- **web3dart**: Ethereum interaction in Dart
- **MetaMask SDK**: Browser wallet integration
- **Reown (formerly WalletConnect)**: Latest wallet connection protocol

**Capabilities:**

- Connect to multiple wallets (MetaMask, Trust Wallet, Coinbase Wallet, etc.)
- Sign transactions and messages
- Read blockchain data
- Display wallet balances and NFTs
- QR code wallet connection (mobile)
- Deep linking to wallet apps

**Example Architecture:**

```dart
// Wallet Service
class WalletService {
  WalletConnectProvider? _walletConnect;
  Web3Client? _web3Client;
  
  Future<String?> connectWallet(WalletType type) async {
    switch (type) {
      case WalletType.metamask:
        return await _connectMetaMask();
      case WalletType.walletConnect:
        return await _connectWalletConnect();
    }
  }
  
  Future<String> signMessage(String message) async {
    // Sign with connected wallet
  }
  
  Future<void> sendTransaction(Transaction tx) async {
    // Send blockchain transaction
  }
}

// Hybrid Auth Provider
class HybridAuthProvider extends ChangeNotifier {
  User? _web2User;
  String? _walletAddress;
  
  bool get isWeb2Authenticated => _web2User != null;
  bool get isWeb3Connected => _walletAddress != null;
  bool get isFullyAuthenticated => isWeb2Authenticated && isWeb3Connected;
}
```

### Smart Contract Integration

**Development Workflow:**

1. Write Solidity smart contracts
2. Compile with Hardhat or Foundry
3. Generate Java/Kotlin wrappers with Web3j
4. Deploy to testnet (Sepolia, Mumbai)
5. Integrate with backend services
6. Test with Testcontainers + Ganache

**Example Smart Contract (ERC-20 Token):**

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

contract MyToken is ERC20, Ownable {
    constructor() ERC20("MyToken", "MTK") Ownable(msg.sender) {
        _mint(msg.sender, 1000000 * 10 ** decimals());
    }
    
    function mint(address to, uint256 amount) public onlyOwner {
        _mint(to, amount);
    }
}
```

### Web3 Authentication Flow

**Sign-In with Ethereum (SIWE):**

1. User clicks "Connect Wallet"
2. Frontend requests wallet connection (MetaMask, WalletConnect)
3. User approves connection in wallet
4. Frontend receives wallet address
5. Backend generates nonce/challenge message
6. User signs message with wallet (proves ownership)
7. Backend verifies signature
8. Backend issues JWT token with wallet address as subject
9. User is authenticated

**Hybrid Flow:**

1. User can sign up with email/password (traditional)
2. Later, user can connect wallet to existing account
3. User can authenticate with either method
4. Wallet connection enables Web3 features (NFTs, tokens, etc.)

### Configuration Per Mode

```yaml
# application.yml
app:
  web3-mode: ${WEB3_MODE:web2}  # web2 (default) | web3 | hybrid

# Web2 Mode Configuration (always active)
spring:
  datasource:
    url: ${DATABASE_URL}
  security:
    oauth2:
      enabled: true

# Web3 Configuration (active when mode = web3 or hybrid)
web3:
  enabled: ${app.web3-mode != 'web2'}  # Auto-enable for web3/hybrid modes
  networks:
    ethereum:
      rpc-url: ${ETHEREUM_RPC_URL:https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY}
      chain-id: 1
    polygon:
      rpc-url: ${POLYGON_RPC_URL:https://polygon-mainnet.g.alchemy.com/v2/YOUR_KEY}
      chain-id: 137
  contracts:
    my-token:
      address: ${MY_TOKEN_ADDRESS:0x...}
      abi-path: classpath:contracts/MyToken.json
  ipfs:
    gateway: ${IPFS_GATEWAY:https://ipfs.io/ipfs/}
    api-url: ${IPFS_API_URL:https://api.pinata.cloud}

# Feature Flags Per Mode
features:
  email-auth: ${app.web3-mode != 'web3'}      # Disabled in Web3 mode
  wallet-auth: ${app.web3-mode != 'web2'}     # Disabled in Web2 mode
  crypto-payments: ${app.web3-mode != 'web2'} # Disabled in Web2 mode
  nft-features: ${app.web3-mode != 'web2'}    # Disabled in Web2 mode
```

```kotlin
// Mode-aware configuration
@Configuration
class ModeAwareConfiguration {
    
    @Value("\${app.web3-mode}")
    private lateinit var web3Mode: String
    
    @Bean
    @ConditionalOnProperty(name = "app.web3-mode", havingValue = "web2", matchIfMissing = true)
    fun web2OnlyConfig(): Web2Config {
        return Web2Config()
    }
    
    @Bean
    @ConditionalOnProperty(name = "app.web3-mode", havingValue = "web3")
    fun web3OnlyConfig(web3j: Web3j): Web3Config {
        return Web3Config(web3j)
    }
    
    @Bean
    @ConditionalOnProperty(name = "app.web3-mode", havingValue = "hybrid")
    fun hybridConfig(web3j: Web3j): HybridConfig {
        return HybridConfig(web3j)
    }
}

// Mode-aware authentication
@Service
class ModeAwareAuthService(
    @Value("\${app.web3-mode}") private val mode: String,
    private val web2AuthService: Web2AuthService,
    private val web3AuthService: Web3AuthService
) {
    fun authenticate(request: AuthRequest): AuthResponse {
        return when (mode) {
            "web2" -> {
                // Only email/password authentication
                require(request.type == AuthType.EMAIL_PASSWORD) { "Only email/password auth supported in Web2 mode" }
                web2AuthService.authenticate(request)
            }
            "web3" -> {
                // Only wallet authentication
                require(request.type == AuthType.WALLET_SIGNATURE) { "Only wallet auth supported in Web3 mode" }
                web3AuthService.authenticate(request)
            }
            "hybrid" -> {
                // Both authentication methods
                when (request.type) {
                    AuthType.EMAIL_PASSWORD -> web2AuthService.authenticate(request)
                    AuthType.WALLET_SIGNATURE -> web3AuthService.authenticate(request)
                }
            }
            else -> throw IllegalStateException("Invalid web3-mode: $mode")
        }
    }
}
```

### Flutter Mode Configuration

```dart
// Mode configuration
enum Web3Mode { web2, web3, hybrid }

class AppConfig {
  static const web3Mode = Web3Mode.values.byName(
    String.fromEnvironment('WEB3_MODE', defaultValue: 'web2')
  );
  
  static bool get isWeb2Mode => web3Mode == Web3Mode.web2;
  static bool get isWeb3Mode => web3Mode == Web3Mode.web3;
  static bool get isHybridMode => web3Mode == Web3Mode.hybrid;
  
  static bool get walletAuthEnabled => !isWeb2Mode;
  static bool get emailAuthEnabled => !isWeb3Mode;
  static bool get cryptoPaymentsEnabled => !isWeb2Mode;
}

// Mode-aware UI
class LoginScreen extends StatelessWidget {
  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        // Email/password login (Web2 and Hybrid only)
        if (AppConfig.emailAuthEnabled)
          EmailPasswordForm(),
        
        // Wallet connection (Web3 and Hybrid only)
        if (AppConfig.walletAuthEnabled)
          WalletConnectButton(),
        
        // Show "OR" divider in Hybrid mode
        if (AppConfig.isHybridMode)
          Divider(text: 'OR'),
      ],
    );
  }
}
```

### IPFS Integration

**For Decentralized Storage:**

- NFT metadata (images, attributes)
- User-generated content
- Document storage with immutable hashes

**Libraries:**

- **IPFS HTTP Client** (Java/Kotlin)
- **Pinata SDK** (managed IPFS pinning)
- **NFT.Storage** (free IPFS for NFTs)

### Multi-Chain Support

**Supported Networks:**

- Ethereum (mainnet, Sepolia testnet)
- Polygon (mainnet, Mumbai testnet)
- Binance Smart Chain
- Arbitrum
- Optimism
- Base
- Avalanche

**Chain Abstraction:**

```kotlin
interface BlockchainProvider {
    fun getBalance(address: String): BigInteger
    fun sendTransaction(tx: Transaction): String
    fun callContract(address: String, method: String, params: List<Any>): Any
}

class EthereumProvider(private val web3j: Web3j) : BlockchainProvider { ... }
class PolygonProvider(private val web3j: Web3j) : BlockchainProvider { ... }
```

### Security Considerations

**Private Key Management:**

- NEVER store private keys in backend
- Users control their own keys via wallets
- Backend only verifies signatures, never signs

**Transaction Security:**

- Validate all transaction parameters
- Implement spending limits
- Use multi-sig for high-value operations
- Monitor for suspicious activity

**Smart Contract Security:**

- Audit all contracts before deployment
- Use OpenZeppelin battle-tested contracts
- Implement emergency pause mechanisms
- Test thoroughly on testnets

### Testing Strategy

**Smart Contract Tests:**

- Unit tests with Hardhat/Foundry
- Integration tests with Ganache (local blockchain)
- Testcontainers with Ganache for backend tests

**Web3 Integration Tests:**

- Mock wallet connections
- Test signature verification
- Test contract interactions
- Test multi-chain scenarios

### Deployment Examples

**Same Codebase, Different Modes:**

```bash
# Production (Web2 mode - default)
docker run -e WEB3_MODE=web2 -e DATABASE_URL=... myapp:latest

# Crypto-enabled deployment (Hybrid mode)
docker run -e WEB3_MODE=hybrid \
  -e DATABASE_URL=... \
  -e ETHEREUM_RPC_URL=... \
  -e IPFS_API_URL=... \
  myapp:latest

# Fully decentralized deployment (Web3 mode)
docker run -e WEB3_MODE=web3 \
  -e ETHEREUM_RPC_URL=... \
  -e POLYGON_RPC_URL=... \
  -e IPFS_API_URL=... \
  myapp:latest
```

**Kubernetes ConfigMap:**

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: app-config
data:
  WEB3_MODE: "hybrid"  # Change to web2, web3, or hybrid
  ETHEREUM_RPC_URL: "https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY"
  IPFS_GATEWAY: "https://ipfs.io/ipfs/"
```

### Migration Path

**Phase 1: Start Web2 (Default)**

- Deploy with `WEB3_MODE=web2`
- Traditional authentication
- Database storage
- Standard payment processing
- No blockchain dependencies

**Phase 2: Enable Hybrid Mode**

- Deploy with `WEB3_MODE=hybrid`
- Add wallet connection option
- Users can choose email OR wallet
- Optional crypto payments
- Token-gated features for wallet users

**Phase 3: Go Full Web3 (If Desired)**

- Deploy with `WEB3_MODE=web3`
- Wallet as only authentication
- Blockchain as source of truth
- Decentralized storage with IPFS
- Crypto-only payments

**Key Benefit**: Same codebase, just change environment variable!

## Tenant Feature Flags, Usage Metrics, and Billing

### Feature Flag System

**Purpose**: Enable/disable features per tenant, plan, or environment with runtime control.

**Architecture**:

```kotlin
data class FeatureFlag(
    val key: String,
    val enabled: Boolean,
    val scope: FeatureFlagScope,
    val rolloutPercentage: Int = 100,
    val metadata: Map<String, Any> = emptyMap()

enum class FeatureFlagScope {
    GLOBAL,           // All tenants
    TENANT,           // Specific tenant
    PLAN,             // All tenants on a plan (free, pro, enterprise)
    ENVIRONMENT       // Dev, staging, production
}

interface FeatureFlagService {
    fun isEnabled(flagKey: String, tenantId: UUID): Boolean
    fun isEnabled(flagKey: String, tenantId: UUID, userId: UUID): Boolean
    fun getFlags(tenantId: UUID): Map<String, Boolean>
}
```

**Storage Options**:

- Database table for persistence
- Redis for fast lookups
- LaunchDarkly/Unleash for advanced features
- Environment variables for simple flags

**Example Flags**:

- `feature.graphql.enabled` - Enable GraphQL API
- `feature.kafka.enabled` - Use Kafka vs Spring Events
- `feature.web3.enabled` - Enable Web3 features
- `feature.advanced-analytics.enabled` - Premium feature
- `feature.beta.workflow-engine` - Beta feature rollout

### Usage Metering

**Purpose**: Track tenant resource consumption for billing, quotas, and analytics.

**Metrics to Track**:

- API request count (per endpoint, per tenant)
- Storage usage (database rows, object storage bytes)
- Event publishing volume (Kafka messages)
- Compute time (workflow execution duration)
- Data transfer (ingress/egress bytes)

**Implementation**:

```kotlin
@Service
class UsageMeteringService(
    private val meterRegistry: MeterRegistry,
    private val usageRepository: UsageRepository
) {
    fun recordApiCall(tenantId: UUID, endpoint: String) {
        meterRegistry.counter(
            "api.calls",
            "tenant_id", tenantId.toString(),
            "endpoint", endpoint
        ).increment()
        
        // Async write to database for billing
        usageRepository.recordUsage(
            tenantId = tenantId,
            metricType = UsageMetricType.API_CALL,
            quantity = 1,
            metadata = mapOf("endpoint" to endpoint)
        )
    }
    
    fun recordStorageUsage(tenantId: UUID, bytes: Long) {
        meterRegistry.gauge(
            "storage.bytes",
            Tags.of("tenant_id", tenantId.toString()),
            bytes
        )
    }
}
```

**Aggregation**:

- Real-time metrics via Prometheus
- Hourly/daily aggregation for billing
- Monthly rollups for invoicing
- Historical trends for capacity planning

### Cost Allocation

**Purpose**: Attribute infrastructure costs to tenants for chargeback or showback.

**Cost Drivers**:

- Database storage and IOPS
- Kafka topic partitions and throughput
- Object storage (MinIO) usage
- Compute resources (CPU, memory)
- Network egress

**Implementation**:

```kotlin
data class TenantCostAllocation(
    val tenantId: UUID,
    val period: YearMonth,
    val costs: Map<CostCategory, BigDecimal>,
    val totalCost: BigDecimal

enum class CostCategory {
    DATABASE,
    MESSAGING,
    STORAGE,
    COMPUTE,
    NETWORK
}

@Service
class CostAllocationService {
    fun calculateMonthlyCost(tenantId: UUID, period: YearMonth): TenantCostAllocation {
        val usage = usageRepository.getMonthlyUsage(tenantId, period)
        
        val costs = mapOf(
            CostCategory.DATABASE to calculateDatabaseCost(usage.databaseRows, usage.databaseIops),
            CostCategory.MESSAGING to calculateMessagingCost(usage.kafkaMessages),
            CostCategory.STORAGE to calculateStorageCost(usage.storageBytes),
            CostCategory.COMPUTE to calculateComputeCost(usage.cpuHours, usage.memoryGbHours),
            CostCategory.NETWORK to calculateNetworkCost(usage.egressBytes)
        )
        
        return TenantCostAllocation(
            tenantId = tenantId,
            period = period,
            costs = costs,
            totalCost = costs.values.sum()
        )
    }
}
```

### Quota Enforcement

**Purpose**: Prevent tenants from exceeding plan limits.

**Quota Types**:

- API rate limits (requests per minute/hour/day)
- Storage limits (max GB)
- User limits (max users per tenant)
- Feature limits (max workflows, max integrations)

**Implementation**:

```kotlin
data class TenantQuota(
    val tenantId: UUID,
    val plan: TenantPlan,
    val limits: Map<QuotaType, Long>,
    val current: Map<QuotaType, Long>

enum class QuotaType {
    API_CALLS_PER_HOUR,
    STORAGE_GB,
    MAX_USERS,
    MAX_WORKFLOWS
}

@Service
class QuotaEnforcementService(
    private val redisTemplate: RedisTemplate<String, Long>
) {
    fun checkQuota(tenantId: UUID, quotaType: QuotaType): Boolean {
        val quota = getQuota(tenantId, quotaType)
        val current = getCurrentUsage(tenantId, quotaType)
        return current < quota.limit
    }
    
    fun incrementUsage(tenantId: UUID, quotaType: QuotaType, amount: Long = 1) {
        val key = "quota:${tenantId}:${quotaType}"
        redisTemplate.opsForValue().increment(key, amount)
        
        // Check if quota exceeded
        if (!checkQuota(tenantId, quotaType)) {
            throw QuotaExceededException(tenantId, quotaType)
        }
    }
}

// Aspect for automatic quota checking
@Aspect
@Component
class QuotaAspect(private val quotaService: QuotaEnforcementService) {
    
    @Around("@annotation(checkQuota)")
    fun checkQuota(joinPoint: ProceedingJoinPoint, checkQuota: CheckQuota): Any? {
        val tenantId = TenantContext.getCurrentTenantId()
        
        if (!quotaService.checkQuota(tenantId, checkQuota.type)) {
            throw QuotaExceededException(tenantId, checkQuota.type)
        }
        
        val result = joinPoint.proceed()
        quotaService.incrementUsage(tenantId, checkQuota.type)
        return result
    }
}

// Usage
@RestController
class ApiController {
    
    @CheckQuota(type = QuotaType.API_CALLS_PER_HOUR)
    @GetMapping("/api/data")
    fun getData(): ResponseEntity<Data> {
        // API logic
    }
}
```

### Anomaly Detection

**Purpose**: Detect unusual usage patterns that may indicate abuse, bugs, or security issues.

**Anomalies to Detect**:

- Sudden spike in API calls (10x normal)
- Unusual storage growth (100GB in 1 hour)
- High error rates (>50% of requests)
- Off-hours activity (3 AM API calls for business app)
- Geographic anomalies (requests from unexpected countries)

**Implementation**:

```kotlin
@Service
class AnomalyDetectionService(
    private val usageRepository: UsageRepository,
    private val alertService: AlertService
) {
    
    @Scheduled(fixedRate = 300000) // Every 5 minutes
    fun detectAnomalies() {
        val tenants = tenantRepository.findAll()
        
        tenants.forEach { tenant ->
            val recentUsage = usageRepository.getRecentUsage(tenant.id, Duration.ofHours(1))
            val historicalAverage = usageRepository.getAverageUsage(tenant.id, Duration.ofDays(7))
            
            // Detect spike
            if (recentUsage.apiCalls > historicalAverage.apiCalls * 10) {
                alertService.sendAlert(
                    severity = AlertSeverity.HIGH,
                    message = "Tenant ${tenant.id} has 10x spike in API calls",
                    tenantId = tenant.id,
                    metadata = mapOf(
                        "current" to recentUsage.apiCalls,
                        "average" to historicalAverage.apiCalls
                    )
                )
            }
            
            // Detect storage anomaly
            if (recentUsage.storageGrowthGb > 100) {
                alertService.sendAlert(
                    severity = AlertSeverity.MEDIUM,
                    message = "Tenant ${tenant.id} added 100GB+ storage in 1 hour",
                    tenantId = tenant.id
                )
            }
        }
    }
}
```

### Observability Dashboards for Tenant Usage

**Grafana Dashboards**:

- **Tenant Overview**: API calls, storage, active users per tenant
- **Cost Dashboard**: Cost breakdown by tenant and category
- **Quota Dashboard**: Current usage vs limits per tenant
- **Anomaly Dashboard**: Detected anomalies and alerts
- **Billing Dashboard**: Monthly revenue, usage trends, plan distribution

**Example Prometheus Queries**:

```promql
# API calls per tenant (last hour)
sum by (tenant_id) (rate(api_calls_total[1h]))

# Storage usage per tenant
storage_bytes{tenant_id="..."}

# Quota utilization percentage
(quota_current / quota_limit) * 100

# Tenants exceeding 80% of quota
(quota_current / quota_limit) > 0.8
```

## Workspace Governance, Versioning & Change Management

### Versioning Strategy

**Purpose**: Manage workspace evolution while maintaining backward compatibility.

**Semantic Versioning for Workspace**:

- **Major version (X.0.0)**: Breaking changes (e.g., boilerplate structure changes)
- **Minor version (1.X.0)**: New features (e.g., new boilerplate, new knowledge base article)
- **Patch version (1.0.X)**: Bug fixes, documentation updates

**Version Tracking**:

```yaml
# workspace-version.yml
version: 2.1.0
release-date: 2024-11-16
changelog:
  - version: 2.1.0
    date: 2024-11-16
    changes:
      - Added Web3 capability to Spring Boot boilerplate
      - Added tenant feature flags knowledge base
      - Updated Kafka patterns for multi-tenancy
  - version: 2.0.0
    date: 2024-10-01
    changes:
      - BREAKING: Restructured boilerplate directory layout
      - Added Flutter + Melos boilerplate
      - Added observability stack knowledge base
```

### Upgrade Guidance

**Purpose**: Help teams migrate between workspace versions.

**Upgrade Documentation**:

```markdown
# Upgrading from 1.x to 2.x

## Breaking Changes

1. **Boilerplate Directory Structure**
   - Old: `/boilerplates/kotlin-spring-boot/`
   - New: `/boilerplates/kotlin-spring-boot-enterprise/`
   - Action: Update references in scripts and documentation

2. **Multi-Tenant Configuration**
   - Old: `tenant.isolation=schema`
   - New: `multi-tenant.strategy=SCHEMA_PER_TENANT`
   - Action: Update application.yml

## New Features

- Web3 capability (opt-in via `WEB3_MODE` environment variable)
- Tenant feature flags system
- Usage metering and billing patterns

## Migration Steps

1. Backup current workspace
2. Update workspace files (git pull)
3. Review breaking changes
4. Update project configurations
5. Test in development environment
6. Deploy to staging
7. Deploy to production
```

### Breaking Change Policy

**Definition**: A breaking change requires existing projects to modify their code or configuration.

**Examples of Breaking Changes**:

- Renaming boilerplate directories
- Changing configuration property names
- Removing deprecated features
- Changing API contracts in templates

**Policy**:

1. **Announce Early**: Breaking changes announced 2 versions in advance
2. **Deprecation Period**: Minimum 3 months before removal
3. **Migration Guide**: Detailed guide provided for each breaking change
4. **Automated Migration**: Scripts provided when possible
5. **Major Version Bump**: Breaking changes only in major versions

**Deprecation Notice Format**:

```markdown
# Deprecation Notice

**Feature**: Old multi-tenant configuration format
**Deprecated In**: v1.5.0
**Removal In**: v2.0.0
**Reason**: Simplified configuration with better defaults
**Migration**: See [Migration Guide](./migrations/v1-to-v2.md)

## Old Format
```yaml
tenant:
  isolation: schema
  routing: header
```

## New Format

```yaml
multi-tenant:
  strategy: SCHEMA_PER_TENANT
  context-source: HEADER
```

```

### Domain Onboarding Guide

**Purpose**: Help teams add domain-specific resources to the workspace.

**Process**:
1. **Identify Domain**: Healthcare, education, fintech, e-commerce, etc.
2. **Assess Needs**: What domain-specific patterns are needed?
3. **Create Structure**: Add domain-specific directories
4. **Document Patterns**: Write knowledge base articles
5. **Add Templates**: Create domain-specific code templates
6. **Review & Approve**: Peer review for quality
7. **Integrate**: Merge into workspace

**Example: Adding E-Commerce Domain**:
```

knowledge-base/
  └── ecommerce/
      ├── payment-processing.md
      ├── inventory-management.md
      ├── order-fulfillment.md
      └── product-catalog.md

templates/
  └── domain/
      └── ecommerce/
          ├── product.entity.kt
          ├── order.entity.kt
          └── payment.service.kt

boilerplates/
  └── kotlin-spring-boot-ecommerce/
      └── [specialized e-commerce boilerplate]

```

### Safe Extension Guidelines

**Purpose**: Ensure workspace extensions don't break existing functionality.

**Guidelines**:
1. **Additive Only**: Add new files, don't modify existing ones (unless fixing bugs)
2. **Namespace Isolation**: Use domain-specific directories
3. **No Global Changes**: Don't change workspace-wide configurations
4. **Backward Compatible**: New features should be opt-in
5. **Document Dependencies**: List any new dependencies clearly
6. **Test Thoroughly**: Ensure new content doesn't conflict with existing

**Example: Adding New Boilerplate**:
```bash
# ✅ Good: Additive, isolated
/boilerplates/rust-actix-web/
  ├── README.md
  ├── Cargo.toml
  └── src/

# ❌ Bad: Modifying existing boilerplate
/boilerplates/kotlin-spring-boot-enterprise/
  └── [modified files]  # Don't modify unless fixing bugs
```

### Contribution Guidelines

**Purpose**: Enable community contributions while maintaining quality.

**Contribution Process**:

1. **Propose**: Open issue describing the contribution
2. **Discuss**: Community feedback on proposal
3. **Implement**: Create pull request with changes
4. **Review**: Peer review for quality, accuracy, completeness
5. **Test**: Verify examples work, links are valid
6. **Document**: Update changelog and version
7. **Merge**: Integrate into workspace

**Quality Checklist**:

- [ ] Code examples are tested and working
- [ ] Documentation is clear and complete
- [ ] Links are valid
- [ ] Follows workspace conventions
- [ ] No breaking changes (or properly documented)
- [ ] Includes usage examples
- [ ] Cross-references related content

**Review Criteria**:

- **Technical Accuracy**: Is the content correct?
- **Completeness**: Does it cover all necessary aspects?
- **Clarity**: Is it easy to understand?
- **Consistency**: Does it match workspace style?
- **Value**: Does it add meaningful value?

### Governance Model

**Purpose**: Define decision-making process for workspace evolution.

**Roles**:

- **Maintainers**: Core team with merge rights
- **Contributors**: Community members submitting changes
- **Reviewers**: Subject matter experts reviewing contributions
- **Users**: Teams using the workspace

**Decision Process**:

1. **Minor Changes**: Single maintainer approval
2. **Major Changes**: Two maintainer approvals
3. **Breaking Changes**: All maintainers + community discussion
4. **New Domains**: Maintainer approval + domain expert review

**Conflict Resolution**:

- Discussion in GitHub issues
- Voting by maintainers if consensus not reached
- Final decision by lead maintainer

### Workspace Metadata

**Purpose**: Track workspace state and configuration.

```yaml
# .kiro/workspace-metadata.yml
workspace:
  name: "Enterprise Workspace"
  version: "2.1.0"
  created: "2024-01-01"
  last-updated: "2024-11-16"
  
maintainers:
  - name: "Lead Maintainer"
    email: "lead@example.com"
    role: "Lead"
  - name: "Backend Maintainer"
    email: "backend@example.com"
    role: "Backend"
  - name: "Frontend Maintainer"
    email: "frontend@example.com"
    role: "Frontend"

supported-languages:
  - kotlin
  - typescript
  - dart
  - python
  - rust
  - go
  - java
  - php

supported-frameworks:
  - spring-boot
  - nestjs
  - flutter
  - react
  - django
  - fastapi

domains:
  - name: "Healthcare"
    status: "Stable"
    coverage: "Comprehensive"
  - name: "E-Commerce"
    status: "Beta"
    coverage: "Partial"
  - name: "Education"
    status: "Planned"
    coverage: "None"
```

## Success Metrics

### Adoption Metrics

- Number of projects using boilerplates
- Knowledge base article views
- Template usage frequency
- Feedback ratings
- Active contributors

### Quality Metrics

- Code coverage in boilerplates
- Documentation completeness
- Link validity
- Example code accuracy
- Review turnaround time

### Impact Metrics

- Time to create new project (target: <1 hour)
- Onboarding time for new developers (target: <1 day)
- Incident reduction (target: 30% reduction)
- Compliance audit success rate (target: 100%)
- Developer satisfaction score (target: 4.5/5)

## Database Migration Strategies

### Purpose

Provide comprehensive guidance for managing database schema changes in multi-tenant environments with zero-downtime deployments and rollback capabilities.

### Migration Tools

**Flyway**:
- Version-based migrations (V1__initial.sql, V2__add_column.sql)
- Multi-tenant schema support
- Baseline for existing databases
- Callback hooks for custom logic

**Liquibase**:
- XML/YAML/JSON change logs
- Rollback support
- Preconditions for conditional migrations
- Database-agnostic syntax

### Multi-Tenant Migration Patterns

**Schema-Per-Tenant**:
- Migrate each tenant schema independently
- Parallel migration for performance
- Rollback per tenant if needed
- Tenant-specific schema versions

**Shared Schema with RLS**:
- Single migration for all tenants
- Row-level security policies updated
- Simpler deployment process
- Requires careful testing

### Zero-Downtime Migrations

**Expand-Contract Pattern**:
1. **Expand**: Add new column/table without removing old
2. **Migrate**: Backfill data in background
3. **Dual-Write**: Write to both old and new
4. **Verify**: Ensure data consistency
5. **Contract**: Remove old column/table

**Blue-Green Database**:
1. Create new database with new schema
2. Migrate data in background
3. Switch connection string
4. Keep old database as rollback

### Migration Testing

- Test on production-like data volume
- Verify performance impact
- Test rollback procedures
- Validate data integrity
- Load test after migration

### Rollback Procedures

- Automated rollback scripts
- Point-in-time recovery
- Backup verification
- Rollback testing in staging

## API Versioning & Deprecation

### Purpose

Maintain backward compatibility while evolving APIs with clear deprecation policies.

### Versioning Strategies

**URL-Based Versioning**:
- `/api/v1/users` vs `/api/v2/users`
- Clear version in URL
- Easy to route to different handlers
- Visible in documentation

**Header-Based Versioning**:
- `Accept-Version: 2.0` header
- Cleaner URLs
- Requires client awareness
- Good for internal APIs

**Content Negotiation**:
- `Accept: application/vnd.api+json;version=2`
- Standards-based approach
- Complex to implement
- Rarely used

### Deprecation Strategy

**Timeline**:
1. **Announce**: Deprecation notice in API response headers
2. **Grace Period**: Minimum 6 months before removal
3. **Sunset**: Final removal date clearly communicated
4. **Support**: Detailed migration guide provided

**Response Headers**:
```
Deprecation: true
Sunset: Sun, 01 Jan 2025 00:00:00 GMT
Link: <https://docs.example.com/migration>; rel="deprecation"
```

### Backward Compatibility Guidelines

- Add new fields with defaults
- Never remove existing fields
- Never change field types
- Never change HTTP status codes
- Support old and new formats during transition

### API Changelog

- Document all changes
- Semantic versioning for APIs
- Breaking changes clearly marked
- Migration guides for major versions

## Event Sourcing & CQRS Patterns

### Purpose

Implement event-driven architecture with complete audit trail and read model optimization.

### Event Sourcing

**Core Concept**:
- Store all changes as immutable events
- Rebuild state by replaying events
- Complete audit trail
- Temporal queries (state at any point in time)

**Event Store Design**:
- Event ID (UUID)
- Aggregate ID (entity being changed)
- Event type (UserCreated, OrderPlaced, etc.)
- Event data (JSON payload)
- Timestamp
- Version (for optimistic locking)
- Tenant ID (for multi-tenancy)

**Event Replay**:
- Rebuild aggregate state from events
- Snapshots for performance (every 100 events)
- Event versioning for schema evolution
- Upcasting for old event formats

### CQRS (Command Query Responsibility Segregation)

**Separation**:
- **Commands**: Write operations (CreateUser, PlaceOrder)
- **Queries**: Read operations (GetUser, ListOrders)
- **Command Handler**: Validates and executes command
- **Query Handler**: Reads from optimized read model

**Benefits**:
- Independent scaling of reads and writes
- Optimized read models (denormalized)
- Clear separation of concerns
- Event-driven updates to read models

### Eventual Consistency

**Pattern**:
1. Command executed, event published
2. Read model updated asynchronously
3. Brief window where read model is stale
4. Consistency eventually achieved

**Handling**:
- Correlation IDs for tracing
- Idempotent event handlers
- Conflict resolution strategies
- User communication about delays

### Saga Pattern

**Distributed Transactions**:
- Orchestrator coordinates steps
- Each step publishes events
- Compensating transactions for rollback
- Handles failures gracefully

**Example: Order Processing**:
1. CreateOrder command
2. OrderCreated event
3. ReserveInventory command
4. InventoryReserved event
5. ProcessPayment command
6. PaymentProcessed event
7. OrderConfirmed event

**Failure Handling**:
- If payment fails: CancelOrderSaga
- Compensating transactions: ReleaseInventory, RefundPayment

## Contract Testing Templates

### Purpose

Validate service contracts and ensure API compatibility between services.

### Pact Consumer-Driven Testing

**Workflow**:
1. Consumer defines expected API contract
2. Pact generates mock provider
3. Consumer tests against mock
4. Pact file generated with contract
5. Provider verifies against Pact file
6. Shared Pact broker for coordination

**Benefits**:
- Consumer-driven design
- Early detection of breaking changes
- Independent service testing
- Clear contract documentation

### Spring Cloud Contract

**Workflow**:
1. Provider defines contracts in Groovy/YAML
2. Generates tests and stubs
3. Consumer uses stubs for testing
4. Provider verifies contracts
5. Stubs published for consumer use

**Benefits**:
- Provider-driven approach
- Automatic stub generation
- Clear contract documentation
- Integration with Spring Boot

### GraphQL Schema Validation

**Approach**:
- Schema versioning
- Breaking change detection
- Query validation against schema
- Subscription contract testing

### Kafka Message Contract Testing

**Approach**:
- Event schema validation (JSON Schema, Avro)
- Message format consistency
- Topic naming conventions
- Serialization/deserialization testing

## Self-Hosted Sentry Operations

### Purpose

Deploy and configure self-hosted Sentry for error tracking and performance monitoring.

### Deployment

**Docker Compose Setup**:
- Sentry web service
- Sentry worker service
- PostgreSQL database
- Redis cache
- Nginx reverse proxy

**Configuration**:
- Email settings for notifications
- Secret key for security
- Allowed hosts configuration
- SSL certificate setup

### Project Management

**DSN (Data Source Name)**:
- Unique identifier per project
- Format: `https://key@sentry.example.com/project-id`
- Used by SDKs to send events
- Rotate keys for security

**Release Tracking**:
- Associate errors with releases
- Track which version introduced bug
- Deployment tracking
- Release health monitoring

### Performance Monitoring

**Transactions**:
- Track request lifecycle
- Measure endpoint performance
- Identify slow operations
- Distributed tracing

**Alerts**:
- Error rate thresholds
- Performance degradation
- New issue detection
- Custom alert rules

### Integration Examples

**Spring Boot**:
- Sentry Spring Boot Starter
- Automatic exception capture
- Performance monitoring
- Release tracking

**Flutter**:
- Sentry Flutter SDK
- Crash reporting
- Performance monitoring
- Release tracking

## GraphQL Persisted Queries Patterns

### Purpose

Implement persisted queries for security, performance, and bandwidth optimization.

### Persisted Query Concepts

**Benefits**:
- Query whitelisting (security)
- Reduced bandwidth (send query ID instead of full query)
- Caching at CDN level
- Protection against malicious queries

**Implementation**:
- Store queries in database or file
- Map query ID to query string
- Client sends query ID instead of query
- Server looks up and executes query

### Query Whitelisting

**Approach**:
- Define allowed queries
- Reject queries not in whitelist
- Prevent arbitrary query execution
- Useful for public APIs

**Configuration**:
```kotlin
@Configuration
class GraphQLConfig {
    @Bean
    fun graphQLQueryWhitelist(): QueryWhitelist {
        return QueryWhitelist(
            allowedQueries = mapOf(
                "GetUser" to "query GetUser($id: ID!) { user(id: $id) { id name } }",
                "ListUsers" to "query ListUsers { users { id name } }"
            )
        )
    }
}
```

### Automatic Persisted Queries (APQ)

**Protocol**:
1. Client sends query hash
2. Server checks if query exists
3. If not found, client sends full query
4. Server caches query for future use
5. Subsequent requests use hash only

**Benefits**:
- Automatic caching
- No pre-registration needed
- Backward compatible
- Bandwidth savings

### Query Complexity Analysis

**Purpose**:
- Prevent expensive queries
- Protect against DoS attacks
- Enforce query complexity limits

**Implementation**:
```kotlin
@Component
class QueryComplexityAnalyzer {
    fun analyze(query: String): Int {
        // Calculate complexity score
        // Depth * breadth * multipliers
    }
    
    fun isWithinLimit(complexity: Int, limit: Int): Boolean {
        return complexity <= limit
    }
}
```

### GraphQL Federation

**Approach**:
- Multiple GraphQL services
- Federated schema composition
- Entity references between services
- Transparent service boundaries

**Persisted Queries in Federation**:
- Persist queries per service
- Coordinate across services
- Maintain query IDs across federation

## Next Steps

After design approval, proceed to the implementation phase using the tasks defined in `tasks.md`. Each task should be executed incrementally with proper testing and validation at each step.

### Implementation Workflow

1. **Review Tasks**: Open `tasks.md` and review the implementation plan
2. **Execute Tasks**: Click "Start task" next to each task item in the tasks file
3. **Incremental Progress**: Complete one task at a time, ensuring each builds on previous workds on previous work
4. **Testing**: Validate each component as it's implemented
5. **Documentation**: Update documentation as features are completed
6. **Review**: Conduct peer review at major milestones

### Quality Gates

Before considering implementation complete:

- [ ] All boilerplates are functional and tested
- [ ] All knowledge base articles are complete with working examples
- [ ] All templates are validated and documented
- [ ] All operations guides have been tested
- [ ] All checklists are comprehensive and actionable
- [ ] Code examples in all languages are tested and working
- [ ] Cross-references between documents are valid
- [ ] Research findings are documented with sources

### Continuous Improvement

The workspace should evolve based on:

- User feedback and feature requests
- Technology updates and new best practices
- Security advisories and compliance changes
- Performance optimization opportunities
- Community contributions

### Support and Maintenance

Establish processes for:

- Regular dependency updates
- Security patch management
- Documentation updates
- Example code maintenance
- Link validation
- Version compatibility testing
