"""Compliance configuration for enterprise FastAPI application."""

from typing import Dict, Any, List

# Compliance Configuration
COMPLIANCE_CONFIG: Dict[str, Any] = {
    'audit': {
        'enabled': True,
        'retention_days': 365,
        'log_level': 'INFO',
        'log_sensitive_data': False,
        'events_to_audit': [
            'USER_LOGIN',
            'USER_LOGOUT',
            'USER_CREATED',
            'USER_DELETED',
            'USER_ROLE_CHANGED',
            'DATA_ACCESSED',
            'DATA_MODIFIED',
            'DATA_DELETED',
            'CONFIGURATION_CHANGED',
            'SECURITY_EVENT',
        ],
    },
    'data_protection': {
        'pii_detection': True,
        'encryption_at_rest': True,
        'encryption_in_transit': True,
        'pii_fields': [
            'email',
            'phone',
            'ssn',
            'credit_card',
            'passport_number',
        ],
        'data_classification': {
            'public': False,
            'internal': True,
            'confidential': True,
            'restricted': True,
        },
    },
    'regulatory': {
        'frameworks': ['HIPAA', 'GDPR', 'SOC2', 'PCI-DSS'],
        'hipaa': {
            'enabled': True,
            'phi_protection': True,
            'audit_logging': True,
            'access_controls': True,
        },
        'gdpr': {
            'enabled': True,
            'right_to_be_forgotten': True,
            'data_portability': True,
            'consent_management': True,
        },
        'soc2': {
            'enabled': True,
            'availability_monitoring': True,
            'security_monitoring': True,
            'confidentiality_controls': True,
        },
        'pci_dss': {
            'enabled': True,
            'card_data_protection': True,
            'network_segmentation': True,
            'vulnerability_scanning': True,
        },
    },
    'data_retention': {
        'default_retention_days': 365,
        'policies': [
            {
                'name': 'user_data',
                'retention_days': 365,
                'deletion_policy': 'soft_delete',
            },
            {
                'name': 'audit_logs',
                'retention_days': 2555,
                'deletion_policy': 'archive',
            },
            {
                'name': 'transaction_logs',
                'retention_days': 1825,
                'deletion_policy': 'archive',
            },
            {
                'name': 'temporary_data',
                'retention_days': 30,
                'deletion_policy': 'hard_delete',
            },
        ],
    },
    'access_control': {
        'row_level_security': True,
        'column_level_security': True,
        'field_level_encryption': True,
        'access_logging': True,
        'access_review_frequency_days': 90,
    },
    'data_masking': {
        'enabled': True,
        'rules': [
            {
                'field': 'email',
                'pattern': '***@***.***',
            },
            {
                'field': 'phone',
                'pattern': '***-***-****',
            },
            {
                'field': 'ssn',
                'pattern': '***-**-****',
            },
            {
                'field': 'credit_card',
                'pattern': '****-****-****-****',
            },
        ],
    },
    'reporting': {
        'enabled': True,
        'report_frequency': 'MONTHLY',
        'recipients': ['compliance@example.com'],
        'include_audit_summary': True,
        'include_violation_report': True,
        'include_remediation_status': True,
    },
}
