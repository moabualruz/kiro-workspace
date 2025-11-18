# Ansible Multi-Tenant Provisioning

This directory contains Ansible playbooks and roles for automating multi-tenant infrastructure provisioning, including PostgreSQL schemas, Kafka topics, MinIO buckets, Redis namespaces, and observability stack deployment.

## Directory Structure

```
ansible/
├── inventories/          # Environment-specific inventories
│   ├── dev/             # Development environment
│   ├── staging/         # Staging environment
│   └── prod/            # Production environment
├── playbooks/           # Playbook definitions
├── roles/               # Reusable roles
├── group_vars/          # Group-level variables
├── host_vars/           # Host-level variables (optional)
└── README.md           # This file
```

## Prerequisites

- Ansible 2.15 or higher
- Python 3.9 or higher
- Required Ansible collections (install with `ansible-galaxy collection install -r requirements.yml`)

## Installation

1. Install Ansible:

```bash
pip install ansible>=2.15
```

2. Install required collections:

```bash
ansible-galaxy collection install -r requirements.yml
```

3. Configure inventory for your environment:

```bash
cp inventories/dev/hosts.example inventories/dev/hosts
# Edit inventories/dev/hosts with your infrastructure details
```

## Available Playbooks

### Infrastructure Provisioning

- **`playbooks/postgresql-setup.yml`**: PostgreSQL multi-tenant setup with schema provisioning and PgBouncer
- **`playbooks/kafka-topics.yml`**: Kafka topic management with tenant prefixes and ACLs
- **`playbooks/minio-buckets.yml`**: MinIO bucket provisioning with policies and lifecycle rules
- **`playbooks/redis-setup.yml`**: Redis configuration with namespace setup and persistence
- **`playbooks/monitoring-stack.yml`**: Deploy Prometheus, Grafana, Loki, and Tempo
- **`playbooks/sentry-setup.yml`**: Self-hosted Sentry deployment

### Tenant Lifecycle

- **`playbooks/tenant-onboarding.yml`**: End-to-end tenant provisioning workflow
- **`playbooks/tenant-offboarding.yml`**: Tenant deprovisioning with data archival

## Quick Start

### Provision a New Tenant

```bash
# Onboard a new tenant (creates database, Kafka topics, storage, etc.)
ansible-playbook -i inventories/dev/hosts playbooks/tenant-onboarding.yml \
  -e "tenant_id=acme_corp" \
  -e "tenant_name='Acme Corporation'" \
  -e "tenant_email=admin@acme.com"
```

### Setup PostgreSQL Multi-Tenant

```bash
ansible-playbook -i inventories/dev/hosts playbooks/postgresql-setup.yml \
  -e "tenants=[{id: 'tenant1', name: 'Tenant One'}, {id: 'tenant2', name: 'Tenant Two'}]"
```

### Create Kafka Topics

```bash
ansible-playbook -i inventories/dev/hosts playbooks/kafka-topics.yml \
  -e "tenant_id=acme_corp"
```

### Deploy Monitoring Stack

```bash
ansible-playbook -i inventories/prod/hosts playbooks/monitoring-stack.yml
```

## Configuration

### Environment Variables

Key variables can be set in `group_vars/<environment>/all.yml`:

```yaml
# PostgreSQL Configuration
postgresql_host: localhost
postgresql_port: 5432
postgresql_admin_user: postgres
postgresql_admin_password: "{{ vault_postgresql_password }}"

# Kafka Configuration
kafka_bootstrap_servers: "localhost:9092"
kafka_replication_factor: 3
kafka_retention_days: 7

# MinIO Configuration
minio_endpoint: "http://localhost:9000"
minio_access_key: "{{ vault_minio_access_key }}"
minio_secret_key: "{{ vault_minio_secret_key }}"

# Redis Configuration
redis_host: localhost
redis_port: 6379
```

### Tenant Configuration

Define tenants in `group_vars/<environment>/tenants.yml`:

```yaml
tenants:
  - id: acme_corp
    name: Acme Corporation
    email: admin@acme.com
    plan: enterprise
    region: us-east-1
    features:
      - advanced_analytics
      - api_access
    quotas:
      storage_gb: 1000
      api_calls_per_day: 1000000
      
  - id: globex_inc
    name: Globex Inc
    email: admin@globex.com
    plan: professional
    region: eu-west-1
    features:
      - api_access
    quotas:
      storage_gb: 100
      api_calls_per_day: 100000
```

## Security Best Practices

### Ansible Vault

Sensitive data should be encrypted using Ansible Vault:

```bash
# Create encrypted vault file
ansible-vault create group_vars/prod/vault.yml

# Edit encrypted file
ansible-vault edit group_vars/prod/vault.yml

# Run playbook with vault password
ansible-playbook -i inventories/prod/hosts playbooks/tenant-onboarding.yml --ask-vault-pass
```

### Vault Variables

Store sensitive data in vault files:

```yaml
# group_vars/prod/vault.yml
vault_postgresql_password: "super_secret_password"
vault_minio_access_key: "minio_access_key"
vault_minio_secret_key: "minio_secret_key"
vault_kafka_admin_password: "kafka_admin_password"
```

Reference vault variables in regular variable files:

```yaml
# group_vars/prod/all.yml
postgresql_admin_password: "{{ vault_postgresql_password }}"
minio_access_key: "{{ vault_minio_access_key }}"
```

## Inventory Structure

### Development Environment

```ini
# inventories/dev/hosts
[postgresql]
db-dev-01 ansible_host=192.168.1.10

[kafka]
kafka-dev-01 ansible_host=192.168.1.20
kafka-dev-02 ansible_host=192.168.1.21

[minio]
minio-dev-01 ansible_host=192.168.1.30

[redis]
redis-dev-01 ansible_host=192.168.1.40

[monitoring]
monitor-dev-01 ansible_host=192.168.1.50
```

### Production Environment

```ini
# inventories/prod/hosts
[postgresql]
db-prod-01 ansible_host=10.0.1.10
db-prod-02 ansible_host=10.0.1.11

[kafka]
kafka-prod-[01:03] ansible_host=10.0.2.[10:12]

[minio]
minio-prod-[01:04] ansible_host=10.0.3.[10:13]

[redis]
redis-prod-01 ansible_host=10.0.4.10
redis-prod-02 ansible_host=10.0.4.11

[monitoring]
monitor-prod-01 ansible_host=10.0.5.10
```

## Role Documentation

### PostgreSQL Role

Provisions PostgreSQL schemas, users, and PgBouncer configuration for multi-tenant isolation.

**Variables:**

- `tenants`: List of tenant objects with `id` and `name`
- `postgresql_host`: PostgreSQL server hostname
- `postgresql_port`: PostgreSQL server port
- `postgresql_admin_user`: Admin username
- `postgresql_admin_password`: Admin password

### Kafka Role

Creates Kafka topics with tenant prefixes, configures ACLs, and sets retention policies.

**Variables:**

- `tenant_id`: Tenant identifier
- `kafka_bootstrap_servers`: Kafka broker addresses
- `kafka_replication_factor`: Topic replication factor
- `kafka_retention_days`: Message retention period

### MinIO Role

Provisions MinIO buckets per tenant with policies, encryption, and lifecycle rules.

**Variables:**

- `tenant_id`: Tenant identifier
- `minio_endpoint`: MinIO server endpoint
- `minio_access_key`: MinIO access key
- `minio_secret_key`: MinIO secret key

## Testing

### Syntax Check

```bash
ansible-playbook playbooks/tenant-onboarding.yml --syntax-check
```

### Dry Run

```bash
ansible-playbook -i inventories/dev/hosts playbooks/tenant-onboarding.yml --check
```

### Molecule Testing

```bash
cd roles/postgresql
molecule test
```

## Troubleshooting

### Connection Issues

```bash
# Test connectivity
ansible -i inventories/dev/hosts all -m ping

# Test with verbose output
ansible-playbook -i inventories/dev/hosts playbooks/postgresql-setup.yml -vvv
```

### Idempotency

All playbooks are designed to be idempotent. Running them multiple times should not cause issues:

```bash
# Safe to run multiple times
ansible-playbook -i inventories/dev/hosts playbooks/tenant-onboarding.yml \
  -e "tenant_id=acme_corp"
```

## Maintenance

### Update Tenant Configuration

```bash
ansible-playbook -i inventories/prod/hosts playbooks/tenant-update.yml \
  -e "tenant_id=acme_corp" \
  -e "new_quota_storage_gb=2000"
```

### Offboard Tenant

```bash
ansible-playbook -i inventories/prod/hosts playbooks/tenant-offboarding.yml \
  -e "tenant_id=acme_corp" \
  -e "archive_data=true"
```

## Contributing

When adding new playbooks or roles:

1. Follow Ansible best practices and role structure
2. Use meaningful variable names with prefixes (e.g., `postgresql_`, `kafka_`)
3. Document all variables in role README
4. Add example usage to this README
5. Test with `ansible-lint` and `molecule`
6. Ensure idempotency

## References

- [Ansible Best Practices](https://docs.ansible.com/ansible/latest/user_guide/playbooks_best_practices.html)
- [Ansible Vault](https://docs.ansible.com/ansible/latest/user_guide/vault.html)
- [Molecule Testing](https://molecule.readthedocs.io/)
- [Red Hat Automation Good Practices](https://redhat-cop.github.io/automation-good-practices/)
