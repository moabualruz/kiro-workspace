# Dependency Inventory

## Purpose

Exhaustive list of ALL dependencies in the Reference System (RS). This includes:
- Runtime dependencies (libraries, frameworks)
- Development dependencies (build tools, test frameworks)
- Peer dependencies (expected to be provided by environment)
- Implicit dependencies (OS, filesystem, timing, ordering)
- Infrastructure dependencies (databases, message queues, external services)

## Inventory Methodology

<!-- FILL: How was this inventory collected? -->

- [ ] Static analysis (package manifest: `{{package_manifest_file}}`)
- [ ] Dynamic analysis (runtime profiling)
- [ ] Code review (import statements, require calls)
- [ ] Infrastructure audit (deployment configs, environment variables)
- [ ] Domain expert interview

**Last Updated:** `{{last_updated_date}}`

---

## Runtime Dependencies

| Name | Version | Type | Purpose | Critical | Notes |
|------|---------|------|---------|----------|-------|
| `{{dependency_name}}` | `{{version}}` | <!-- FILL: Library/Framework --> | <!-- FILL: What functionality does this provide? --> | <!-- FILL: Y/N --> | <!-- FILL: Any version constraints, gotchas --> |
| <!-- Example: express --> | 4.18.2 | Framework | HTTP server, routing, middleware | Y | Used in production API |
| <!-- Example: lodash --> | 4.17.21 | Library | Utility functions (map, filter, debounce) | N | Could be replaced with native JS |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Total Count:** `{{runtime_dependency_count}}`  
**Critical Count:** `{{critical_runtime_count}}`

---

## Development Dependencies

| Name | Version | Type | Purpose | Critical | Notes |
|------|---------|------|---------|----------|-------|
| `{{dev_dependency_name}}` | `{{version}}` | <!-- FILL: Build Tool/Test Framework/Linter --> | <!-- FILL --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| <!-- Example: jest --> | 29.5.0 | Test Framework | Unit tests, mocking | Y | Required for characterization tests |
| <!-- Example: webpack --> | 5.88.0 | Build Tool | Bundling, transpilation | Y | Build process dependency |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Total Count:** `{{dev_dependency_count}}`  
**Critical Count:** `{{critical_dev_count}}`

---

## Peer Dependencies

| Name | Version | Provided By | Purpose | Critical | Notes |
|------|---------|-------------|---------|----------|-------|
| `{{peer_dependency_name}}` | `{{version}}` | <!-- FILL: Environment/Container/Host --> | <!-- FILL --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| <!-- Example: node --> | 18.x | Runtime Environment | JavaScript execution | Y | Minimum version required |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

**Total Count:** `{{peer_dependency_count}}`

---

## Implicit Dependencies

**⚠️ CRITICAL: These are often overlooked and cause migration failures.**

### Operating System

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| OS Type | <!-- FILL: e.g., Linux, Windows, macOS --> | <!-- FILL: Y/N --> | <!-- FILL: Does target support this OS? --> |
| OS Version | <!-- FILL: e.g., Ubuntu 20.04, Windows 11 --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| System Calls | <!-- FILL: e.g., fork(), mmap() --> | <!-- FILL: Y/N --> | <!-- FILL --> |

### Filesystem

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| Path Separators | <!-- FILL: / vs \ --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Case Sensitivity | <!-- FILL: Case-sensitive vs case-insensitive --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| File Permissions | <!-- FILL: Unix permissions, ACLs --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Symbolic Links | <!-- FILL: Are symlinks used? --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Temp Directory | <!-- FILL: /tmp, %TEMP%, etc. --> | <!-- FILL: Y/N --> | <!-- FILL --> |

### Timing & Concurrency

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| Event Loop Model | <!-- FILL: e.g., Node.js event loop, async/await --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Execution Order | <!-- FILL: Are operations order-dependent? --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Timing Assumptions | <!-- FILL: setTimeout(), polling intervals --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Race Conditions | <!-- FILL: Known race conditions preserved in RS --> | <!-- FILL: Y/N --> | <!-- FILL --> |

### Network & I/O

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| Network Protocol | <!-- FILL: HTTP/1.1, HTTP/2, WebSockets --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Port Availability | <!-- FILL: Specific ports required --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| Localhost Binding | <!-- FILL: 127.0.0.1 vs 0.0.0.0 --> | <!-- FILL: Y/N --> | <!-- FILL --> |
| DNS Resolution | <!-- FILL: /etc/hosts, DNS servers --> | <!-- FILL: Y/N --> | <!-- FILL --> |

### Environment Variables

| Variable | Purpose | Default Value | Critical | Notes |
|----------|---------|---------------|----------|-------|
| `{{env_var_name}}` | <!-- FILL --> | `{{default_value}}` | <!-- FILL: Y/N --> | <!-- FILL --> |
| <!-- Example: NODE_ENV --> | Environment mode | production | Y | Changes behavior significantly |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Infrastructure Dependencies

### Databases

| Database | Version | Purpose | Critical | Connection Details | Notes |
|----------|---------|---------|----------|-------------------|-------|
| `{{database_name}}` | `{{version}}` | <!-- FILL --> | <!-- FILL: Y/N --> | <!-- FILL: Host, port, schema --> | <!-- FILL --> |
| <!-- Example: PostgreSQL --> | 14.x | Primary data store | Y | localhost:5432, schema: public | Must preserve transaction semantics |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Message Queues / Event Streams

| Service | Version | Purpose | Critical | Connection Details | Notes |
|---------|---------|---------|----------|-------------------|-------|
| `{{service_name}}` | `{{version}}` | <!-- FILL --> | <!-- FILL: Y/N --> | <!-- FILL --> | <!-- FILL --> |
| <!-- Example: RabbitMQ --> | 3.12.x | Async job processing | Y | localhost:5672, queue: tasks | Message ordering critical |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### External APIs

| API | Version | Purpose | Critical | Endpoint | SLA | Notes |
|-----|---------|---------|----------|----------|-----|-------|
| `{{api_name}}` | `{{version}}` | <!-- FILL --> | <!-- FILL: Y/N --> | `{{endpoint_url}}` | <!-- FILL --> | <!-- FILL --> |
| <!-- Example: Stripe API --> | 2023-10-16 | Payment processing | Y | https://api.stripe.com | 99.9% uptime | Rate limit: 100 req/s |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Caching / State Stores

| Service | Version | Purpose | Critical | Connection Details | Notes |
|---------|---------|---------|----------|-------------------|-------|
| `{{service_name}}` | `{{version}}` | <!-- FILL --> | <!-- FILL: Y/N --> | <!-- FILL --> | <!-- FILL --> |
| <!-- Example: Redis --> | 7.x | Session store, caching | Y | localhost:6379 | TTL behavior critical |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Monitoring / Logging

| Service | Version | Purpose | Critical | Connection Details | Notes |
|---------|---------|---------|----------|-------------------|-------|
| `{{service_name}}` | `{{version}}` | <!-- FILL --> | <!-- FILL: Y/N --> | <!-- FILL --> | <!-- FILL --> |
| <!-- Example: Datadog --> | N/A | APM, metrics | N | Agent on localhost | Nice-to-have, not blocking |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Transitive Dependencies

**Note:** List only if critical or known to cause issues.

| Parent Dependency | Transitive Dependency | Version | Critical | Issue/Note |
|-------------------|----------------------|---------|----------|------------|
| `{{parent}}` | `{{transitive}}` | `{{version}}` | <!-- FILL: Y/N --> | <!-- FILL --> |
| <!-- Example: express --> | body-parser | 1.20.1 | N | Bundled with Express, auto-managed |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Validation Checklist

- [ ] All package manifest files reviewed (`{{package_manifest_file}}`)
- [ ] Import/require statements audited
- [ ] Runtime profiling performed (if applicable)
- [ ] Infrastructure audit complete (deployment configs, env vars)
- [ ] Domain expert interviewed for implicit dependencies
- [ ] All critical dependencies flagged
- [ ] Transitive dependencies with known issues documented
- [ ] No "TODO" or "FILL" markers remain

## Notes

<!-- FILL: Any additional context, methodology notes, or caveats -->

**Inventory Coverage:**  
- [ ] 100% of runtime dependencies  
- [ ] 100% of development dependencies  
- [ ] All infrastructure dependencies identified  
- [ ] Implicit dependencies audited (OS, filesystem, timing, network)

**Next Steps:**  
Proceed to `02_dependency_gaps.md` to analyze Source→Target equivalents.
