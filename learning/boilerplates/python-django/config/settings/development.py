"""Development settings."""
from .base import *
from decouple import config

DEBUG = config('DEBUG', default=True, cast=bool)

ALLOWED_HOSTS = config('ALLOWED_HOSTS', default='localhost,127.0.0.1').split(',')

# Development-specific apps
INSTALLED_APPS += [
    # Add development tools here
    # 'debug_toolbar',
]

# Development-specific middleware
# MIDDLEWARE += ['debug_toolbar.middleware.DebugToolbarMiddleware']

# Show emails in console during development
EMAIL_BACKEND = 'django.core.mail.backends.console.EmailBackend'

# Debug toolbar configuration
# INTERNAL_IPS = ['127.0.0.1']
