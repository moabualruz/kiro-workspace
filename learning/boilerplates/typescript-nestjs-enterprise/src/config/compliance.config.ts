import { registerAs } from '@nestjs/config';

export const complianceConfig = registerAs('compliance', () => ({
  audit: {
    enabled: true,
    retentionDays: 365,
    logLevel: 'INFO',
    logSensitiveData: false,
    eventsToAudit: [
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

  dataProtection: {
    piiDetection: true,
    encryptionAtRest: true,
    encryptionInTransit: true,
    piiFields: [
      'email',
      'phone',
      'ssn',
      'credit_card',
      'passport_number',
    ],
    dataClassification: {
      public: false,
      internal: true,
      confidential: true,
      restricted: true,
    },
  },

  regulatory: {
    frameworks: ['HIPAA', 'GDPR', 'SOC2', 'PCI-DSS'],
    hipaa: {
      enabled: true,
      phiProtection: true,
      auditLogging: true,
      accessControls: true,
    },
    gdpr: {
      enabled: true,
      rightToBeForgotten: true,
      dataPortability: true,
      consentManagement: true,
    },
    soc2: {
      enabled: true,
      availabilityMonitoring: true,
      securityMonitoring: true,
      confidentialityControls: true,
    },
    pciDss: {
      enabled: true,
      cardDataProtection: true,
      networkSegmentation: true,
      vulnerabilityScanning: true,
    },
  },

  dataRetention: {
    defaultRetentionDays: 365,
    policies: [
      {
        name: 'user_data',
        retentionDays: 365,
        deletionPolicy: 'soft_delete',
      },
      {
        name: 'audit_logs',
        retentionDays: 2555,
        deletionPolicy: 'archive',
      },
      {
        name: 'transaction_logs',
        retentionDays: 1825,
        deletionPolicy: 'archive',
      },
      {
        name: 'temporary_data',
        retentionDays: 30,
        deletionPolicy: 'hard_delete',
      },
    ],
  },

  accessControl: {
    rowLevelSecurity: true,
    columnLevelSecurity: true,
    fieldLevelEncryption: true,
    accessLogging: true,
    accessReviewFrequencyDays: 90,
  },

  dataMasking: {
    enabled: true,
    rules: [
      {
        field: 'email',
        pattern: '***@***.***',
      },
      {
        field: 'phone',
        pattern: '***-***-****',
      },
      {
        field: 'ssn',
        pattern: '***-**-****',
      },
      {
        field: 'credit_card',
        pattern: '****-****-****-****',
      },
    ],
  },

  reporting: {
    enabled: true,
    reportFrequency: 'MONTHLY',
    recipients: ['compliance@example.com'],
    includeAuditSummary: true,
    includeViolationReport: true,
    includeRemediationStatus: true,
  },
}));
