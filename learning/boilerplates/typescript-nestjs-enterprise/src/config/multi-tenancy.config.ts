import { registerAs } from '@nestjs/config';

export const multiTenancyConfig = registerAs('multiTenancy', () => ({
  enabled: process.env.MULTI_TENANCY_ENABLED === 'true',

  isolation: {
    strategy: 'database',
    enforceRowLevelSecurity: true,
    dataSeparation: 'strict',
    tenantHeaderName: process.env.TENANT_HEADER_NAME || 'X-Tenant-ID',
    tenantContextHolder: 'THREAD_LOCAL',
  },

  perTenant: {
    customDomains: true,
    customBranding: true,
    featureFlags: true,
    customConfiguration: true,
    separateDatabases: false,
    separateSchemas: true,
  },

  tenantResolution: {
    strategies: [
      {
        type: 'header',
        headerName: 'X-Tenant-ID',
        priority: 1,
      },
      {
        type: 'subdomain',
        pattern: '^([a-z0-9-]+)\\.example\\.com$',
        priority: 2,
      },
      {
        type: 'path',
        pattern: '/tenants/([a-z0-9-]+)/',
        priority: 3,
      },
      {
        type: 'jwt-claim',
        claimName: 'tenant_id',
        priority: 4,
      },
    ],
  },

  database: {
    schemaPerTenant: true,
    schemaPrefix: 'tenant_',
    schemaCreationStrategy: 'automatic',
    schemaMigrationStrategy: 'liquibase',
    connectionPooling: {
      enabled: true,
      poolSize: 10,
      maxIdleTimeMinutes: 15,
    },
  },

  tenantProvisioning: {
    enabled: true,
    autoProvisioning: true,
    provisioningTimeoutSeconds: 30,
    initializationScripts: [
      'classpath:db/tenant-init.sql',
    ],
  },

  tenantFeatures: [
    {
      name: 'advanced_analytics',
      defaultEnabled: false,
      configurable: true,
    },
    {
      name: 'custom_branding',
      defaultEnabled: true,
      configurable: true,
    },
    {
      name: 'api-access',
      defaultEnabled: true,
      configurable: true,
    },
    {
      name: 'audit-logging',
      defaultEnabled: true,
      configurable: false,
    },
    {
      name: 'multi-user-support',
      defaultEnabled: true,
      configurable: true,
    },
  ],

  tenantLimits: {
    maxUsersPerTenant: 1000,
    maxApiCallsPerDay: 1000000,
    maxStorageGb: 100,
    maxConcurrentSessions: 50,
  },

  billing: {
    enabled: true,
    billingModel: 'usage-based',
    usageTracking: [
      {
        metric: 'api_calls',
        unit: 'per_call',
        price: 0.001,
      },
      {
        metric: 'storage',
        unit: 'per_gb_per_month',
        price: 10.0,
      },
      {
        metric: 'users',
        unit: 'per_user_per_month',
        price: 50.0,
      },
    ],
  },

  audit: {
    tenantAwareLogging: true,
    trackTenantChanges: true,
    trackFeatureUsage: true,
    trackApiUsage: true,
    retentionDays: 365,
  },

  security: {
    tenantIsolationEnforcement: 'strict',
    crossTenantAccessPrevention: true,
    tenantDataEncryption: true,
    tenantKeyManagement: true,
    tenantSecretIsolation: true,
  },

  monitoring: {
    perTenantMetrics: true,
    perTenantLogging: true,
    perTenantTracing: true,
    tenantHealthChecks: true,
    tenantPerformanceMonitoring: true,
  },

  customization: {
    customFields: {
      enabled: true,
      maxFieldsPerTenant: 50,
    },
    customWorkflows: {
      enabled: true,
      maxWorkflowsPerTenant: 100,
    },
    customReports: {
      enabled: true,
      maxReportsPerTenant: 50,
    },
    customIntegrations: {
      enabled: true,
      maxIntegrationsPerTenant: 20,
    },
  },
}));
