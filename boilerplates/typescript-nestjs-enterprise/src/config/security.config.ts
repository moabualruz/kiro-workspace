import { registerAs } from '@nestjs/config';

export const securityConfig = registerAs('security', () => ({
  authentication: {
    provider: process.env.AUTH_PROVIDER || 'jwt',
    timeout: parseInt(process.env.AUTH_TIMEOUT || '30000', 10),
    jwt: {
      secret: process.env.JWT_SECRET || 'your-secret-key-change-in-production',
      expirationTime: process.env.JWT_EXPIRATION || '86400',
      refreshExpirationTime: process.env.JWT_REFRESH_EXPIRATION || '604800',
    },
  },

  authorization: {
    model: 'rbac',
    cacheEnabled: true,
    cacheTtl: 3600,
  },

  encryption: {
    algorithm: process.env.ENCRYPTION_ALGORITHM || 'aes-256-cbc',
    key: process.env.ENCRYPTION_KEY || 'your-encryption-key-32-chars-long',
    keyRotationDays: 90,
  },

  secrets: {
    provider: 'vault',
    autoRotation: true,
    rotationIntervalDays: 30,
    vaultUrl: process.env.VAULT_URL || 'http://localhost:8200',
    vaultToken: process.env.VAULT_TOKEN || '',
  },

  cors: {
    allowedOrigins: (process.env.CORS_ALLOWED_ORIGINS || 'http://localhost:3000,http://localhost:4200').split(','),
    allowedMethods: ['GET', 'POST', 'PUT', 'DELETE', 'OPTIONS'],
    allowedHeaders: ['*'],
    allowCredentials: true,
    maxAge: 3600,
  },

  csrf: {
    enabled: true,
    tokenHeaderName: 'X-CSRF-TOKEN',
    tokenParameterName: '_csrf',
  },

  rateLimiting: {
    enabled: true,
    requestsPerMinute: 100,
    requestsPerHour: 5000,
  },

  passwordPolicy: {
    minLength: 12,
    requireUppercase: true,
    requireLowercase: true,
    requireNumbers: true,
    requireSpecialChars: true,
    expirationDays: 90,
    historyCount: 5,
  },

  session: {
    timeoutMinutes: 30,
    maxConcurrentSessions: 5,
    trackIp: true,
    trackUserAgent: true,
  },
}));
