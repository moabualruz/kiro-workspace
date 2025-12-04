# Changelog

All notable changes to this workspace are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Deprecated
- **wst command name**: Deprecated in favor of `autohelper`. The legacy `wst` command will be removed in v1.0.0. See `automation/deprecated/DEPRECATION.md` and `automation/deprecated/INVENTORY.md` for migration details.
- **CommandName::Wst enum variant**: Use `CommandName::AutoHelper` instead (will be removed in v1.0.0)
- **CommandName::detect() method**: Use `CommandName::AutoHelper` directly (will be removed in v1.0.0)
- **CommandName::is_legacy() method**: No longer needed (will be removed in v1.0.0)
- **show_deprecation_warning() function**: Legacy support is being phased out (will be removed in v1.0.0)
- **check_legacy_flag_requirement() function**: Legacy support is being phased out (will be removed in v1.0.0)
- **DeprecationConfig struct**: Legacy support is being phased out (will be removed in v1.0.0)
- **--allow-deprecated flag**: Will be removed in v1.0.0

### Planned
- Web3 integration enhancements
- Additional healthcare templates
- Enhanced workflow engine documentation
- Real-time communication improvements

## [2.0.0] - 2024-11-15

### Added
- **Modular Monolith Architecture**: Complete Spring Boot 3.4 + Kotlin 2.0 enterprise boilerplate with modular structure
- **Flutter Melos Monorepo**: Flutter 3.24 + Dart 3.5 monorepo boilerplate with shared packages
- **Multi-Tenant PostgreSQL Knowledge Base**: Comprehensive documentation for schema-per-tenant and RLS patterns
- **Observability Stack**: Complete guide for OpenTelemetry, Prometheus, Grafana, Loki, and Tempo
- **Kafka Event-Driven Architecture**: Comprehensive guide for event-driven systems with Kafka
- **MinIO Object Storage**: Documentation for S3-compatible storage with compliance features
- **Healthcare Interoperability**: FHIR, HL7, and DICOM integration guides
- **BPM and Workflow Orchestration**: Complete workflow engine documentation and templates
- **Ansible Provisioning**: Multi-tenant infrastructure provisioning playbooks
- **Kubernetes and Helm**: Deployment operations and best practices
- **White-Labeling and Theming**: Runtime theme configuration and branding guides
- **Web3 Integration**: Blockchain, smart contracts, and wallet integration patterns
- **Real-Time Communication**: WebSocket, WebRTC, gRPC, MQTT, and SSE patterns
- **Workspace Governance**: Complete governance model and decision-making processes
- **Contribution Guidelines**: Comprehensive contributing guide with quality standards
- **Breaking Change Policy**: Deprecation timeline and migration strategies
- **Domain Onboarding**: Guide for adding new domains to the workspace
- **Extension Guidelines**: Safe extension patterns without breaking changes
- **Conflict Resolution**: Process for resolving technical and interpersonal conflicts

### Changed
- **Module Organization**: Reorganized Spring Boot projects to use modular monolith pattern
- **Configuration**: Updated multi-tenancy configuration patterns
- **Event-Driven Architecture**: Enhanced event handling for both monolith and microservices modes
- **Documentation Structure**: Reorganized knowledge base for better discoverability

### Deprecated
- Old module structure (will be removed in v3.0.0)
- Old configuration properties (will be removed in v3.0.0)
- Legacy authentication patterns (will be removed in v3.0.0)

### Removed
- Legacy boilerplate examples
- Outdated framework versions

### Fixed
- Documentation typos and errors
- Example code issues
- Configuration inconsistencies

### Security
- Enhanced security patterns for multi-tenant systems
- Improved authentication and authorization documentation
- Added security best practices for Web3 integration
- Enhanced healthcare compliance documentation

### Performance
- Optimized multi-tenant database patterns
- Improved caching strategies
- Enhanced observability for performance monitoring

## [1.5.0] - 2024-10-15

### Added
- Flutter 3.24 support
- Enhanced observability documentation
- New security best practices
- Real-time communication patterns (initial)
- Web3 capability (initial)
- Feature flags and usage metering (initial)

### Changed
- Updated Spring Boot to 3.4.x
- Updated Kotlin to 2.0.x
- Enhanced multi-tenancy patterns
- Improved documentation organization

### Deprecated
- Old module structure (deprecated, will be removed in v2.0.0)
- Old configuration properties (deprecated, will be removed in v2.0.0)

### Fixed
- Documentation improvements
- Example code updates
- Configuration clarifications

## [1.4.0] - 2024-09-15

### Added
- PostgreSQL multi-tenant patterns
- Kafka event-driven architecture guide
- MinIO object storage documentation
- Ansible provisioning playbooks (initial)

### Changed
- Enhanced boilerplate documentation
- Improved example code
- Better organization of knowledge base

### Fixed
- Documentation errors
- Example code issues

## [1.3.0] - 2024-08-15

### Added
- Healthcare interoperability documentation (FHIR, HL7)
- Workflow and BPM patterns
- Kubernetes and Helm documentation
- Database migration strategies

### Changed
- Reorganized knowledge base
- Enhanced best practices
- Improved examples

### Fixed
- Documentation typos
- Example code corrections

## [1.2.0] - 2024-07-15

### Added
- API versioning and deprecation best practices
- Contract testing templates
- White-labeling and theming guides
- Compliance checklists (HIPAA, GDPR, SOC2, ISO 27001, PCI DSS, FERPA)

### Changed
- Enhanced API design documentation
- Improved testing strategies
- Better compliance guidance

### Fixed
- Documentation improvements
- Example updates

## [1.1.0] - 2024-06-15

### Added
- Event sourcing and CQRS patterns
- Microservices communication patterns
- Modular monolith architecture guide
- Domain event templates

### Changed
- Enhanced architecture documentation
- Improved pattern examples
- Better organization

### Fixed
- Documentation corrections
- Example code fixes

## [1.0.0] - 2024-01-15 [LTS]

### Added
- Initial workspace structure
- Basic boilerplates (Spring Boot, NestJS, Flutter, Python, Go, Rust, etc.)
- Domain templates (entities, events, repositories, services, value objects)
- Application templates (CQRS, use cases, HIPAA access control)
- Infrastructure templates (API clients, audit loggers, database schemas, repositories)
- Interface templates (REST controllers)
- Knowledge base (architecture, offline-first, patterns, testing, troubleshooting)
- Best practices (architecture, performance, security, testing)
- Checklists (HIPAA compliance, code review, deployment, security, offline-first)
- Operations guides (CI/CD, database migrations, deployment, monitoring, HIPAA breach response)
- Legal templates (Business Associate Agreement)
- Style guides (Dart, Go, Java, Kotlin, PHP, Python, Rust, SvelteKit, TypeScript)

### Documentation
- Comprehensive README
- Contributing guidelines
- Governance model
- Versioning strategy

## Version Support Matrix

| Version | Release Date | Status | Support Until | LTS |
|---------|--------------|--------|---------------|-----|
| 2.0.0 | 2024-11-15 | Stable | 2025-11-15 | Yes |
| 1.5.0 | 2024-10-15 | Stable | 2025-10-15 | No |
| 1.4.0 | 2024-09-15 | Stable | 2025-09-15 | No |
| 1.3.0 | 2024-08-15 | Stable | 2025-08-15 | No |
| 1.2.0 | 2024-07-15 | Stable | 2025-07-15 | No |
| 1.1.0 | 2024-06-15 | Stable | 2025-06-15 | No |
| 1.0.0 | 2024-01-15 | Stable | 2026-01-15 | Yes |

## Migration Guides

- [Upgrading to v2.0.0](./UPGRADE-GUIDE.md#upgrading-to-v200)
- [Upgrading to v1.5.0](./UPGRADE-GUIDE.md#upgrading-to-v150)
- [Breaking Changes in v2.0.0](./BREAKING-CHANGES.md#v200-planned)

## References

- [Semantic Versioning](https://semver.org/)
- [Keep a Changelog](https://keepachangelog.com/)
- [WORKSPACE-VERSIONING.md](./WORKSPACE-VERSIONING.md)
- [UPGRADE-GUIDE.md](./UPGRADE-GUIDE.md)
- [BREAKING-CHANGES.md](./BREAKING-CHANGES.md)

## How to Report Issues

Found a bug or have a suggestion? Please:

1. Check [existing issues](https://github.com/moabualruz/workspace/issues)
2. Create a [new issue](https://github.com/moabualruz/workspace/issues/new) with:
   - Clear description
   - Steps to reproduce (if applicable)
   - Expected vs actual behavior
   - Your environment (OS, versions, etc.)

## How to Contribute

See [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines on:

- Reporting bugs
- Suggesting features
- Submitting pull requests
- Code review process
- Quality standards

## License

This workspace is licensed under the MIT License. See LICENSE file for details.

---

**Last Updated**: 2024-11-15
**Maintained By**: [Maintainer Name]
**Repository**: https://github.com/moabualruz/workspace
