"""Security configuration for enterprise FastAPI application."""

import os
from typing import Dict, Any

# Security Configuration
SECURITY_CONFIG: Dict[str, Any] = {
    'authentication': {
        'provider': os.getenv('AUTH_PROVIDER', 'jwt'),
        'timeout': int(os.getenv('AUTH_TIMEOUT', '30000')),
        'jwt': {
            'secret': os.getenv('JWT_SECRET', 'your-secret-key-change-in-production'),
            'expiration_time': int(os.getenv('JWT_EXPIRATION', '86400')),
            'refresh_expiration_time': int(os.getenv('JWT_REFRESH_EXPIRATION', '604800')),
            'algorithm': 'HS256',
        },
    },
    'authorization': {
        'model': 'rbac',
        'cache_enabled': True,
        'cache_ttl': 3600,
    },
    'encryption': {
        'algorithm': os.getenv('ENCRYPTION_ALGORITHM', 'aes-256-cbc'),
        'key': os.getenv('ENCRYPTION_KEY', 'your-encryption-key-32-chars-long'),
        'key_rotation_days': 90,
    },
    'secrets': {
        'provider': 'vault',
        'auto_rotation': True,
        'rotation_interval_days': 30,
        'vault_url': os.getenv('VAULT_URL', 'http://localhost:8200'),
        'vault_token': os.getenv('VAULT_TOKEN', ''),
    },
    'cors': {
        'allowed_origins': os.getenv('CORS_ALLOWED_ORIGINS', 'http://localhost:3000,http://localhost:4200').split(','),
        'allowed_methods': ['GET', 'POST', 'PUT', 'DELETE', 'OPTIONS'],
        'allowed_headers': ['*'],
        'allow_credentials': True,
        'max_age': 3600,
    },
    'csrf': {
        'enabled': True,
        'token_header_name': 'X-CSRF-TOKEN',
        'token_parameter_name': '_csrf',
    },
    'rate_limiting': {
        'enabled': True,
        'requests_per_minute': 100,
        'requests_per_hour': 5000,
    },
    'password_policy': {
        'min_length': 12,
        'require_uppercase': True,
        'require_lowercase': True,
        'require_numbers': True,
        'require_special_chars': True,
        'expiration_days': 90,
        'history_count': 5,
    },
    'session': {
        'timeout_minutes': 30,
        'max_concurrent_sessions': 5,
        'track_ip': True,
        'track_user_agent': True,
    },
}
