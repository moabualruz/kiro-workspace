"""Monitoring configuration for enterprise FastAPI application."""

import os
from typing import Dict, Any

# Monitoring Configuration
MONITORING_CONFIG: Dict[str, Any] = {
    'logging': {
        'format': 'json',
        'level': os.getenv('LOG_LEVEL', 'info'),
        'include_correlation_id': True,
        'include_user_context': True,
        'include_request_details': True,
        'include_response_details': True,
        'exclude_paths': ['/health', '/metrics', '/prometheus'],
        'async_enabled': True,
        'buffer_size': 1000,
    },
    'metrics': {
        'enabled': True,
        'interval_seconds': 60,
        'export_format': 'prometheus',
        'include_system_metrics': True,
        'include_http_metrics': True,
        'include_database_metrics': True,
        'custom_metrics': [
            {
                'name': 'business_transactions',
                'description': 'Number of business transactions',
            },
            {
                'name': 'data_processing_time',
                'description': 'Time taken to process data',
            },
            {
                'name': 'api_response_time',
                'description': 'API response time',
            },
        ],
    },
    'tracing': {
        'enabled': True,
        'sample_rate': 0.1,
        'exporter': 'jaeger',
        'jaeger': {
            'endpoint': os.getenv('JAEGER_ENDPOINT', 'http://localhost:14268/api/traces'),
            'service_name': os.getenv('JAEGER_SERVICE_NAME', 'enterprise-fastapi'),
            'sampler': {
                'type': 'probabilistic',
                'param': 0.1,
            },
        },
        'include_request_headers': True,
        'include_response_headers': True,
        'include_db_queries': True,
    },
    'health_checks': {
        'enabled': True,
        'interval_seconds': 30,
        'checks': [
            {
                'name': 'database',
                'enabled': True,
                'timeout_seconds': 5,
            },
            {
                'name': 'cache',
                'enabled': True,
                'timeout_seconds': 5,
            },
            {
                'name': 'external_services',
                'enabled': True,
                'timeout_seconds': 10,
            },
        ],
    },
    'performance_monitoring': {
        'enabled': True,
        'track_slow_queries': True,
        'slow_query_threshold_ms': 1000,
        'track_slow_requests': True,
        'slow_request_threshold_ms': 5000,
        'memory_monitoring': True,
        'cpu_monitoring': True,
        'disk_monitoring': True,
    },
    'alerting': {
        'enabled': True,
        'channels': [
            {
                'type': 'email',
                'enabled': True,
                'recipients': ['ops@example.com'],
            },
            {
                'type': 'slack',
                'enabled': False,
                'webhook_url': os.getenv('SLACK_WEBHOOK_URL', ''),
            },
            {
                'type': 'pagerduty',
                'enabled': False,
                'integration_key': os.getenv('PAGERDUTY_KEY', ''),
            },
        ],
        'rules': [
            {
                'name': 'high_error_rate',
                'condition': 'error_rate > 0.05',
                'severity': 'critical',
                'action': 'alert',
            },
            {
                'name': 'high_latency',
                'condition': 'p95_latency > 5000',
                'severity': 'warning',
                'action': 'alert',
            },
            {
                'name': 'low_disk_space',
                'condition': 'disk_free_percent < 10',
                'severity': 'critical',
                'action': 'alert',
            },
            {
                'name': 'high_memory_usage',
                'condition': 'memory_usage_percent > 85',
                'severity': 'warning',
                'action': 'alert',
            },
        ],
    },
    'log_aggregation': {
        'enabled': True,
        'provider': 'elasticsearch',
        'elasticsearch': {
            'hosts': ['localhost:9200'],
            'index_pattern': 'logs-{app}-{date}',
            'retention_days': 30,
        },
        'logstash': {
            'enabled': True,
            'host': 'localhost',
            'port': 5000,
        },
    },
    'distributed_tracing': {
        'enabled': True,
        'trace_id_header': 'X-Trace-ID',
        'span_id_header': 'X-Span-ID',
        'parent_span_id_header': 'X-Parent-Span-ID',
        'baggage_prefix': 'X-Baggage-',
    },
}
