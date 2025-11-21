"""Multi-tenancy configuration for enterprise FastAPI application."""

import os
from typing import Dict, Any

# Multi-Tenancy Configuration
MULTI_TENANCY_CONFIG: Dict[str, Any] = {
    'enabled': os.getenv('MULTI_TENANCY_ENABLED', 'true').lower() == 'true',
    'isolation': {
        'strategy': 'database',
        'enforce_row_level_security': True,
        'data_separation': 'strict',
        'tenant_header_name': os.getenv('TENANT_HEADER_NAME', 'X-Tenant-ID'),
        'tenant_context_holder': 'THREAD_LOCAL',
    },
    'per_tenant': {
        'custom_domains': True,
        'custom_branding': True,
        'feature_flags': True,
        'custom_configuration': True,
        'separate_databases': False,
        'separate_schemas': True,
    },
    'tenant_resolution': {
        'strategies': [
            {
                'type': 'header',
                'header_name': 'X-Tenant-ID',
                'priority': 1,
            },
            {
                'type': 'subdomain',
                'pattern': '^([a-z0-9-]+)\\.example\\.com$',
                'priority': 2,
            },
            {
                'type': 'path',
                'pattern': '/tenants/([a-z0-9-]+)/',
                'priority': 3,
            },
            {
                'type': 'jwt_claim',
                'claim_name': 'tenant_id',
                'priority': 4,
            },
        ],
    },
    'database': {
        'schema_per_tenant': True,
        'schema_prefix': 'tenant_',
        'schema_creation_strategy': 'automatic',
        'schema_migration_strategy': 'alembic',
        'connection_pooling': {
            'enabled': True,
            'pool_size': 10,
            'max_idle_time_minutes': 15,
        },
    },
    'tenant_provisioning': {
        'enabled': True,
        'auto_provisioning': True,
        'provisioning_timeout_seconds': 30,
        'initialization_scripts': [
            'alembic/versions/tenant_init.sql',
        ],
    },
    'tenant_features': [
        {
            'name': 'advanced_analytics',
            'default_enabled': False,
            'configurable': True,
        },
        {
            'name': 'custom_branding',
            'default_enabled': True,
            'configurable': True,
        },
        {
            'name': 'api_access',
            'default_enabled': True,
            'configurable': True,
        },
        {
            'name': 'audit_logging',
            'default_enabled': True,
            'configurable': False,
        },
        {
            'name': 'multi_user_support',
            'default_enabled': True,
            'configurable': True,
        },
    ],
    'tenant_limits': {
        'max_users_per_tenant': 1000,
        'max_api_calls_per_day': 1000000,
        'max_storage_gb': 100,
        'max_concurrent_sessions': 50,
    },
    'billing': {
        'enabled': True,
        'billing_model': 'usage_based',
        'usage_tracking': [
            {
                'metric': 'api_calls',
                'unit': 'per_call',
                'price': 0.001,
            },
            {
                'metric': 'storage',
                'unit': 'per_gb_per_month',
                'price': 10.0,
            },
            {
                'metric': 'users',
                'unit': 'per_user_per_month',
                'price': 50.0,
            },
        ],
    },
    'audit': {
        'tenant_aware_logging': True,
        'track_tenant_changes': True,
        'track_feature_usage': True,
        'track_api_usage': True,
        'retention_days': 365,
    },
    'security': {
        'tenant_isolation_enforcement': 'strict',
        'cross_tenant_access_prevention': True,
        'tenant_data_encryption': True,
        'tenant_key_management': True,
        'tenant_secret_isolation': True,
    },
    'monitoring': {
        'per_tenant_metrics': True,
        'per_tenant_logging': True,
        'per_tenant_tracing': True,
        'tenant_health_checks': True,
        'tenant_performance_monitoring': True,
    },
    'customization': {
        'custom_fields': {
            'enabled': True,
            'max_fields_per_tenant': 50,
        },
        'custom_workflows': {
            'enabled': True,
            'max_workflows_per_tenant': 100,
        },
        'custom_reports': {
            'enabled': True,
            'max_reports_per_tenant': 50,
        },
        'custom_integrations': {
            'enabled': True,
            'max_integrations_per_tenant': 20,
        },
    },
}
