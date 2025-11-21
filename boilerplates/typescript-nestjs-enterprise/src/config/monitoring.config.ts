import { registerAs } from '@nestjs/config';

export const monitoringConfig = registerAs('monitoring', () => ({
  logging: {
    format: 'json',
    level: process.env.LOG_LEVEL || 'info',
    includeCorrelationId: true,
    includeUserContext: true,
    includeRequestDetails: true,
    includeResponseDetails: true,
    excludePaths: ['/health', '/metrics', '/prometheus'],
    asyncEnabled: true,
    bufferSize: 1000,
  },

  metrics: {
    enabled: true,
    intervalSeconds: 60,
    exportFormat: 'prometheus',
    includeJvmMetrics: true,
    includeSystemMetrics: true,
    includeHttpMetrics: true,
    includeDatabaseMetrics: true,
    customMetrics: [
      {
        name: 'business_transactions',
        description: 'Number of business transactions',
      },
      {
        name: 'data_processing_time',
        description: 'Time taken to process data',
      },
      {
        name: 'api_response_time',
        description: 'API response time',
      },
    ],
  },

  tracing: {
    enabled: true,
    sampleRate: 0.1,
    exporter: 'jaeger',
    jaeger: {
      endpoint: process.env.JAEGER_ENDPOINT || 'http://localhost:14268/api/traces',
      serviceName: process.env.JAEGER_SERVICE_NAME || 'enterprise-nestjs',
      sampler: {
        type: 'probabilistic',
        param: 0.1,
      },
    },
    includeRequestHeaders: true,
    includeResponseHeaders: true,
    includeDbQueries: true,
  },

  healthChecks: {
    enabled: true,
    intervalSeconds: 30,
    checks: [
      {
        name: 'database',
        enabled: true,
        timeoutSeconds: 5,
      },
      {
        name: 'cache',
        enabled: true,
        timeoutSeconds: 5,
      },
      {
        name: 'external-services',
        enabled: true,
        timeoutSeconds: 10,
      },
    ],
  },

  performanceMonitoring: {
    enabled: true,
    trackSlowQueries: true,
    slowQueryThresholdMs: 1000,
    trackSlowRequests: true,
    slowRequestThresholdMs: 5000,
    memoryMonitoring: true,
    cpuMonitoring: true,
    diskMonitoring: true,
  },

  alerting: {
    enabled: true,
    channels: [
      {
        type: 'email',
        enabled: true,
        recipients: ['ops@example.com'],
      },
      {
        type: 'slack',
        enabled: false,
        webhookUrl: process.env.SLACK_WEBHOOK_URL || '',
      },
      {
        type: 'pagerduty',
        enabled: false,
        integrationKey: process.env.PAGERDUTY_KEY || '',
      },
    ],
    rules: [
      {
        name: 'high_error_rate',
        condition: 'error_rate > 0.05',
        severity: 'critical',
        action: 'alert',
      },
      {
        name: 'high_latency',
        condition: 'p95_latency > 5000',
        severity: 'warning',
        action: 'alert',
      },
      {
        name: 'low_disk_space',
        condition: 'disk_free_percent < 10',
        severity: 'critical',
        action: 'alert',
      },
      {
        name: 'high_memory_usage',
        condition: 'memory_usage_percent > 85',
        severity: 'warning',
        action: 'alert',
      },
    ],
  },

  logAggregation: {
    enabled: true,
    provider: 'elasticsearch',
    elasticsearch: {
      hosts: ['localhost:9200'],
      indexPattern: 'logs-{app}-{date}',
      retentionDays: 30,
    },
    logstash: {
      enabled: true,
      host: 'localhost',
      port: 5000,
    },
  },

  distributedTracing: {
    enabled: true,
    traceIdHeader: 'X-Trace-ID',
    spanIdHeader: 'X-Span-ID',
    parentSpanIdHeader: 'X-Parent-Span-ID',
    baggagePrefix: 'X-Baggage-',
  },
}));
