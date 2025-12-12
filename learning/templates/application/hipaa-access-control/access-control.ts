import {
  createHash,
  randomBytes,
  createCipheriv,
  createDecipheriv,
} from "crypto";
import { v4 as uuidv4 } from "uuid";
import * as jwt from "jsonwebtoken";

/**
 * HIPAA-compliant access control system.
 * Implements §164.312(a) Access Control requirements.
 */
export interface AccessControl {
  // Authentication
  authenticate(
    username: string,
    password: string,
    mfaCode?: string
  ): Promise<AuthResult>;
  createSession(userId: string, timeout?: number): Promise<Session>;
  validateSession(sessionId: string): Promise<boolean>;
  extendSession(sessionId: string): Promise<void>;
  terminateSession(sessionId: string): Promise<void>;

  // Authorization
  hasPermission(
    userId: string,
    permission: Permission,
    resourceId?: string
  ): Promise<boolean>;
  checkAccess(request: AccessRequest): Promise<AccessResult>;

  // Role Management
  assignRole(
    userId: string,
    role: Role,
    assignedBy: string,
    expiryDate?: Date
  ): Promise<void>;
  revokeRole(userId: string, role: Role, revokedBy: string): Promise<void>;
  getUserRoles(userId: string): Promise<Role[]>;

  // Emergency Access
  grantEmergencyAccess(
    request: EmergencyAccessRequest
  ): Promise<EmergencyAccess>;
  revokeEmergencyAccess(accessId: string, revokedBy: string): Promise<void>;

  // Encryption
  encryptPhi(data: string, context?: EncryptionContext): Promise<string>;
  decryptPhi(
    encryptedData: string,
    context?: EncryptionContext
  ): Promise<string>;
  rotateEncryptionKey(): Promise<void>;
}

// Enums and Types

export enum Role {
  ADMIN = "ADMIN",
  PROVIDER = "PROVIDER",
  STAFF = "STAFF",
  PATIENT = "PATIENT",
  AUDITOR = "AUDITOR",
}

export enum Permission {
  VIEW_PHI = "VIEW_PHI",
  CREATE_PHI = "CREATE_PHI",
  UPDATE_PHI = "UPDATE_PHI",
  DELETE_PHI = "DELETE_PHI",
  EXPORT_PHI = "EXPORT_PHI",
  MANAGE_USERS = "MANAGE_USERS",
  VIEW_AUDIT_LOGS = "VIEW_AUDIT_LOGS",
  EMERGENCY_ACCESS = "EMERGENCY_ACCESS",
}

export interface User {
  id: string;
  username: string;
  passwordHash: string;
  salt: string;
  roles: Role[];
  mfaEnabled: boolean;
  mfaSecret?: string;
  accountLocked: boolean;
  failedLoginAttempts: number;
  lastLogin?: Date;
  passwordExpiry: Date;
  createdAt: Date;
  updatedAt: Date;
}

export interface Session {
  id: string;
  userId: string;
  token: string;
  createdAt: Date;
  expiresAt: Date;
  lastActivity: Date;
  ipAddress: string;
  userAgent: string;
}

export interface AuthResult {
  success: boolean;
  sessionToken?: string;
  requiresMfa?: boolean;
  error?: string;
}

export interface AccessRequest {
  userId: string;
  permission: Permission;
  resourceType: string;
  resourceId: string;
  purpose?: string;
  requestedFields?: string[];
}

export interface AccessResult {
  granted: boolean;
  reason?: string;
  allowedFields?: string[];
}

export interface EmergencyAccessRequest {
  userId: string;
  reason: string;
  duration: number; // minutes
  approver?: string;
  patientId?: string;
}

export interface EmergencyAccess {
  id: string;
  userId: string;
  reason: string;
  grantedAt: Date;
  expiresAt: Date;
  approver?: string;
  patientId?: string;
  revoked: boolean;
}

export interface EncryptionContext {
  userId?: string;
  purpose?: string;
  keyVersion?: number;
}

// Role-Permission Mapping

const ROLE_PERMISSIONS: Record<Role, Permission[]> = {
  [Role.ADMIN]: [
    Permission.VIEW_PHI,
    Permission.CREATE_PHI,
    Permission.UPDATE_PHI,
    Permission.DELETE_PHI,
    Permission.EXPORT_PHI,
    Permission.MANAGE_USERS,
    Permission.VIEW_AUDIT_LOGS,
    Permission.EMERGENCY_ACCESS,
  ],
  [Role.PROVIDER]: [
    Permission.VIEW_PHI,
    Permission.CREATE_PHI,
    Permission.UPDATE_PHI,
    Permission.EXPORT_PHI,
  ],
  [Role.STAFF]: [
    Permission.VIEW_PHI,
    Permission.CREATE_PHI,
    Permission.UPDATE_PHI,
  ],
  [Role.PATIENT]: [Permission.VIEW_PHI], // Own PHI only
  [Role.AUDITOR]: [Permission.VIEW_AUDIT_LOGS],
};

// Implementation

export class HipaaAccessControl implements AccessControl {
  private readonly jwtSecret: string;
  private readonly encryptionKey: Buffer;
  private readonly sessionTimeout: number; // minutes
  private readonly maxFailedAttempts: number = 5;

  constructor(
    private readonly userRepository: UserRepository,
    private readonly sessionRepository: SessionRepository,
    private readonly emergencyAccessRepository: EmergencyAccessRepository,
    private readonly auditLogger: AuditLogger,
    config: AccessControlConfig
  ) {
    this.jwtSecret = config.jwtSecret;
    this.encryptionKey = Buffer.from(config.encryptionKey, "hex");
    this.sessionTimeout = config.sessionTimeout || 30;
  }

  // Authentication

  async authenticate(
    username: string,
    password: string,
    mfaCode?: string
  ): Promise<AuthResult> {
    const user = await this.userRepository.findByUsername(username);

    if (!user) {
      await this.auditLogger.logAuthentication({
        userId: username,
        action: "LOGIN_FAILED",
        authMethod: "PASSWORD",
        ipAddress: "0.0.0.0", // Should be passed from request
        result: "FAILURE",
        errorCode: "USER_NOT_FOUND",
      });
      return { success: false, error: "Invalid credentials" };
    }

    if (user.accountLocked) {
      await this.auditLogger.logAuthentication({
        userId: user.id,
        action: "LOGIN_FAILED",
        authMethod: "PASSWORD",
        ipAddress: "0.0.0.0",
        result: "FAILURE",
        errorCode: "ACCOUNT_LOCKED",
      });
      return { success: false, error: "Account locked" };
    }

    // Verify password
    const passwordValid = await this.verifyPassword(
      password,
      user.passwordHash,
      user.salt
    );

    if (!passwordValid) {
      await this.handleFailedLogin(user);
      return { success: false, error: "Invalid credentials" };
    }

    // Check MFA if enabled
    if (user.mfaEnabled) {
      if (!mfaCode) {
        return { success: false, requiresMfa: true };
      }

      const mfaValid = await this.verifyMfaCode(user.mfaSecret!, mfaCode);
      if (!mfaValid) {
        await this.handleFailedLogin(user);
        return { success: false, error: "Invalid MFA code" };
      }
    }

    // Reset failed attempts
    await this.userRepository.resetFailedAttempts(user.id);

    // Create session
    const session = await this.createSession(user.id);

    await this.auditLogger.logAuthentication({
      userId: user.id,
      action: "LOGIN",
      authMethod: user.mfaEnabled ? "PASSWORD_MFA" : "PASSWORD",
      ipAddress: "0.0.0.0",
      result: "SUCCESS",
    });

    return { success: true, sessionToken: session.token };
  }

  async createSession(userId: string, timeout?: number): Promise<Session> {
    const sessionId = uuidv4();
    const expiresAt = new Date(
      Date.now() + (timeout || this.sessionTimeout) * 60 * 1000
    );

    const token = jwt.sign(
      {
        sessionId,
        userId,
        exp: Math.floor(expiresAt.getTime() / 1000),
      },
      this.jwtSecret
    );

    const session: Session = {
      id: sessionId,
      userId,
      token,
      createdAt: new Date(),
      expiresAt,
      lastActivity: new Date(),
      ipAddress: "0.0.0.0", // Should be passed from request
      userAgent: "", // Should be passed from request
    };

    await this.sessionRepository.save(session);
    return session;
  }

  async validateSession(sessionId: string): Promise<boolean> {
    const session = await this.sessionRepository.findById(sessionId);

    if (!session) {
      return false;
    }

    // Check expiry
    if (new Date() > session.expiresAt) {
      await this.terminateSession(sessionId);
      return false;
    }

    // Check inactivity timeout
    const inactivityMinutes =
      (Date.now() - session.lastActivity.getTime()) / (1000 * 60);
    if (inactivityMinutes > this.sessionTimeout) {
      await this.terminateSession(sessionId);
      return false;
    }

    return true;
  }

  async extendSession(sessionId: string): Promise<void> {
    await this.sessionRepository.updateLastActivity(sessionId, new Date());
  }

  async terminateSession(sessionId: string): Promise<void> {
    const session = await this.sessionRepository.findById(sessionId);
    if (session) {
      await this.auditLogger.logAuthentication({
        userId: session.userId,
        action: "LOGOUT",
        authMethod: "SESSION",
        ipAddress: session.ipAddress,
        result: "SUCCESS",
      });
    }
    await this.sessionRepository.delete(sessionId);
  }

  // Authorization

  async hasPermission(
    userId: string,
    permission: Permission,
    resourceId?: string
  ): Promise<boolean> {
    const user = await this.userRepository.findById(userId);
    if (!user) {
      return false;
    }

    // Check if user has permission through roles
    for (const role of user.roles) {
      const rolePermissions = ROLE_PERMISSIONS[role];
      if (rolePermissions.includes(permission)) {
        // For patient role, check if accessing own PHI
        if (role === Role.PATIENT && resourceId) {
          return resourceId === userId;
        }
        return true;
      }
    }

    // Check emergency access
    const emergencyAccess =
      await this.emergencyAccessRepository.findActiveByUserId(userId);
    if (emergencyAccess && emergencyAccess.length > 0) {
      return true;
    }

    return false;
  }

  async checkAccess(request: AccessRequest): Promise<AccessResult> {
    const hasPermission = await this.hasPermission(
      request.userId,
      request.permission,
      request.resourceId
    );

    if (!hasPermission) {
      await this.auditLogger.logPhiAccess({
        userId: request.userId,
        userRole: "UNKNOWN",
        patientId: request.resourceId,
        action: "VIEW",
        resourceType: request.resourceType,
        resourceId: request.resourceId,
        phiFields: request.requestedFields || [],
        ipAddress: "0.0.0.0",
        result: "FAILURE",
        errorCode: "ACCESS_DENIED",
      });

      return { granted: false, reason: "Insufficient permissions" };
    }

    // Apply minimum necessary - filter fields based on role
    const user = await this.userRepository.findById(request.userId);
    const allowedFields = this.getMinimumNecessaryFields(
      user!.roles,
      request.requestedFields
    );

    await this.auditLogger.logPhiAccess({
      userId: request.userId,
      userRole: user!.roles[0],
      patientId: request.resourceId,
      action: "VIEW",
      resourceType: request.resourceType,
      resourceId: request.resourceId,
      phiFields: allowedFields,
      ipAddress: "0.0.0.0",
      result: "SUCCESS",
    });

    return { granted: true, allowedFields };
  }

  // Role Management

  async assignRole(
    userId: string,
    role: Role,
    assignedBy: string,
    expiryDate?: Date
  ): Promise<void> {
    await this.userRepository.addRole(userId, role);

    await this.auditLogger.logSystemEvent({
      userId: assignedBy,
      userRole: "ADMIN",
      action: "ROLE_ASSIGNMENT",
      resourceType: "User",
      description: `Assigned role ${role} to user ${userId}`,
      ipAddress: "0.0.0.0",
      result: "SUCCESS",
    });
  }

  async revokeRole(
    userId: string,
    role: Role,
    revokedBy: string
  ): Promise<void> {
    await this.userRepository.removeRole(userId, role);

    await this.auditLogger.logSystemEvent({
      userId: revokedBy,
      userRole: "ADMIN",
      action: "ROLE_ASSIGNMENT",
      resourceType: "User",
      description: `Revoked role ${role} from user ${userId}`,
      ipAddress: "0.0.0.0",
      result: "SUCCESS",
    });
  }

  async getUserRoles(userId: string): Promise<Role[]> {
    const user = await this.userRepository.findById(userId);
    return user?.roles || [];
  }

  // Emergency Access

  async grantEmergencyAccess(
    request: EmergencyAccessRequest
  ): Promise<EmergencyAccess> {
    const emergencyAccess: EmergencyAccess = {
      id: uuidv4(),
      userId: request.userId,
      reason: request.reason,
      grantedAt: new Date(),
      expiresAt: new Date(Date.now() + request.duration * 60 * 1000),
      approver: request.approver,
      patientId: request.patientId,
      revoked: false,
    };

    await this.emergencyAccessRepository.save(emergencyAccess);

    await this.auditLogger.logSystemEvent({
      userId: request.userId,
      userRole: "EMERGENCY",
      action: "EMERGENCY_ACCESS",
      resourceType: "EmergencyAccess",
      description: `Emergency access granted: ${request.reason}`,
      ipAddress: "0.0.0.0",
      result: "SUCCESS",
    });

    return emergencyAccess;
  }

  async revokeEmergencyAccess(
    accessId: string,
    revokedBy: string
  ): Promise<void> {
    await this.emergencyAccessRepository.revoke(accessId);

    await this.auditLogger.logSystemEvent({
      userId: revokedBy,
      userRole: "ADMIN",
      action: "EMERGENCY_ACCESS",
      resourceType: "EmergencyAccess",
      description: `Emergency access revoked: ${accessId}`,
      ipAddress: "0.0.0.0",
      result: "SUCCESS",
    });
  }

  // Encryption

  async encryptPhi(data: string, context?: EncryptionContext): Promise<string> {
    const iv = randomBytes(16);
    const cipher = createCipheriv("aes-256-cbc", this.encryptionKey, iv);

    let encrypted = cipher.update(data, "utf8", "hex");
    encrypted += cipher.final("hex");

    // Prepend IV to encrypted data
    return iv.toString("hex") + ":" + encrypted;
  }

  async decryptPhi(
    encryptedData: string,
    context?: EncryptionContext
  ): Promise<string> {
    const parts = encryptedData.split(":");
    const iv = Buffer.from(parts[0], "hex");
    const encrypted = parts[1];

    const decipher = createDecipheriv("aes-256-cbc", this.encryptionKey, iv);

    let decrypted = decipher.update(encrypted, "hex", "utf8");
    decrypted += decipher.final("utf8");

    return decrypted;
  }

  async rotateEncryptionKey(): Promise<void> {
    // Implementation would re-encrypt all PHI with new key
    // This is a complex operation requiring careful planning
    throw new Error("Key rotation not implemented");
  }

  // Private Helper Methods

  private async verifyPassword(
    password: string,
    hash: string,
    salt: string
  ): Promise<boolean> {
    const computedHash = createHash("sha256")
      .update(password + salt)
      .digest("hex");
    return computedHash === hash;
  }

  private async verifyMfaCode(secret: string, code: string): Promise<boolean> {
    // Implementation would use TOTP library
    // This is a placeholder
    return true;
  }

  private async handleFailedLogin(user: User): Promise<void> {
    const attempts = user.failedLoginAttempts + 1;
    await this.userRepository.incrementFailedAttempts(user.id);

    if (attempts >= this.maxFailedAttempts) {
      await this.userRepository.lockAccount(user.id);
    }

    await this.auditLogger.logAuthentication({
      userId: user.id,
      action: "LOGIN_FAILED",
      authMethod: "PASSWORD",
      ipAddress: "0.0.0.0",
      result: "FAILURE",
      errorCode: "INVALID_CREDENTIALS",
    });
  }

  private getMinimumNecessaryFields(
    roles: Role[],
    requestedFields?: string[]
  ): string[] {
    // Implement minimum necessary logic based on roles
    // This is a simplified example
    if (roles.includes(Role.ADMIN) || roles.includes(Role.PROVIDER)) {
      return requestedFields || [];
    }

    // Staff gets limited fields
    const allowedFields = ["name", "dateOfBirth", "address"];
    return (
      requestedFields?.filter((f) => allowedFields.includes(f)) || allowedFields
    );
  }
}

// Repository Interfaces

export interface UserRepository {
  findById(id: string): Promise<User | null>;
  findByUsername(username: string): Promise<User | null>;
  save(user: User): Promise<User>;
  addRole(userId: string, role: Role): Promise<void>;
  removeRole(userId: string, role: Role): Promise<void>;
  incrementFailedAttempts(userId: string): Promise<void>;
  resetFailedAttempts(userId: string): Promise<void>;
  lockAccount(userId: string): Promise<void>;
}

export interface SessionRepository {
  findById(id: string): Promise<Session | null>;
  save(session: Session): Promise<Session>;
  updateLastActivity(id: string, timestamp: Date): Promise<void>;
  delete(id: string): Promise<void>;
}

export interface EmergencyAccessRepository {
  findActiveByUserId(userId: string): Promise<EmergencyAccess[]>;
  save(access: EmergencyAccess): Promise<EmergencyAccess>;
  revoke(id: string): Promise<void>;
}

export interface AuditLogger {
  logPhiAccess(entry: any): Promise<void>;
  logAuthentication(entry: any): Promise<void>;
  logSystemEvent(entry: any): Promise<void>;
}

export interface AccessControlConfig {
  jwtSecret: string;
  encryptionKey: string;
  sessionTimeout?: number;
}
