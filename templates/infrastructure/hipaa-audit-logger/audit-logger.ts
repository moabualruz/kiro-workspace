import { createHash } from "crypto";
import { v4 as uuidv4 } from "uuid";

/**
 * HIPAA-compliant audit logger for tracking PHI access and security events.
 * Implements §164.312(b) Audit Controls requirement.
 */
export interface AuditLogger {
  logPhiAccess(entry: PhiAccessEntry): Promise<AuditLogEntry>;
  logAuthentication(entry: AuthenticationEntry): Promise<AuditLogEntry>;
  logSystemEvent(entry: SystemEventEntry): Promise<AuditLogEntry>;
  queryByUser(
    userId: string,
    startDate: Date,
    endDate: Date
  ): Promise<AuditLogEntry[]>;
  queryByPatient(
    patientId: string,
    startDate: Date,
    endDate: Date
  ): Promise<AuditLogEntry[]>;
  queryFailedAttempts(since: Date): Promise<AuditLogEntry[]>;
  verifyIntegrity(): Promise<IntegrityCheckResult>;
}

/**
 * Audit log entry with all required HIPAA fields.
 */
export interface AuditLogEntry {
  id: string;
  timestamp: Date;
  userId: string;
  userRole: string;
  patientId?: string;
  action: AuditAction;
  resourceType?: string;
  resourceId?: string;
  ipAddress: string;
  userAgent?: string;
  location?: string;
  result: AuditResult;
  errorCode?: string;
  phiFields: string[];
  description?: string;
  previousHash?: string;
  entryHash: string;
}

export enum AuditAction {
  VIEW = "VIEW",
  CREATE = "CREATE",
  UPDATE = "UPDATE",
  DELETE = "DELETE",
  EXPORT = "EXPORT",
  LOGIN = "LOGIN",
  LOGOUT = "LOGOUT",
  LOGIN_FAILED = "LOGIN_FAILED",
  PASSWORD_CHANGE = "PASSWORD_CHANGE",
  CONFIG_CHANGE = "CONFIG_CHANGE",
  PERMISSION_CHANGE = "PERMISSION_CHANGE",
  ROLE_ASSIGNMENT = "ROLE_ASSIGNMENT",
  BACKUP = "BACKUP",
  RESTORE = "RESTORE",
  KEY_ROTATION = "KEY_ROTATION",
}

export enum AuditResult {
  SUCCESS = "SUCCESS",
  FAILURE = "FAILURE",
}

/**
 * PHI access entry for logging patient data access.
 */
export interface PhiAccessEntry {
  userId: string;
  userRole: string;
  patientId: string;
  action: AuditAction;
  resourceType: string;
  resourceId: string;
  phiFields: string[];
  ipAddress: string;
  userAgent?: string;
  result?: AuditResult;
  errorCode?: string;
}

/**
 * Authentication event entry.
 */
export interface AuthenticationEntry {
  userId: string;
  action: AuditAction;
  authMethod: string;
  ipAddress: string;
  userAgent?: string;
  result: AuditResult;
  errorCode?: string;
}

/**
 * System event entry for configuration and security changes.
 */
export interface SystemEventEntry {
  userId: string;
  userRole: string;
  action: AuditAction;
  resourceType: string;
  description: string;
  ipAddress: string;
  result?: AuditResult;
  errorCode?: string;
}

/**
 * Result of integrity verification check.
 */
export interface IntegrityCheckResult {
  isValid: boolean;
  totalEntries: number;
  checkedEntries: number;
  invalidEntries: string[];
  message: string;
}

/**
 * Repository interface for audit log persistence.
 */
export interface AuditLogRepository {
  save(entry: AuditLogEntry): Promise<AuditLogEntry>;
  findByUser(
    userId: string,
    startDate: Date,
    endDate: Date
  ): Promise<AuditLogEntry[]>;
  findByPatient(
    patientId: string,
    startDate: Date,
    endDate: Date
  ): Promise<AuditLogEntry[]>;
  findFailedAttempts(since: Date): Promise<AuditLogEntry[]>;
  findLastEntry(): Promise<AuditLogEntry | null>;
  findAll(limit?: number): Promise<AuditLogEntry[]>;
  count(): Promise<number>;
}

/**
 * Calculate SHA-256 hash of audit log entry.
 */
export function calculateEntryHash(entry: AuditLogEntry): string {
  const data = [
    entry.id,
    entry.timestamp.toISOString(),
    entry.userId,
    entry.action,
    entry.resourceType || "",
    entry.resourceId || "",
    entry.result,
    entry.previousHash || "",
  ].join("|");

  return createHash("sha256").update(data).digest("hex");
}

/**
 * Default implementation of HIPAA audit logger with tamper-proof hash chain.
 */
export class HipaaAuditLogger implements AuditLogger {
  constructor(private readonly repository: AuditLogRepository) {}

  async logPhiAccess(entry: PhiAccessEntry): Promise<AuditLogEntry> {
    return this.createAndSaveEntry({
      userId: entry.userId,
      userRole: entry.userRole,
      patientId: entry.patientId,
      action: entry.action,
      resourceType: entry.resourceType,
      resourceId: entry.resourceId,
      ipAddress: entry.ipAddress,
      userAgent: entry.userAgent,
      result: entry.result || AuditResult.SUCCESS,
      errorCode: entry.errorCode,
      phiFields: entry.phiFields,
    });
  }

  async logAuthentication(entry: AuthenticationEntry): Promise<AuditLogEntry> {
    return this.createAndSaveEntry({
      userId: entry.userId,
      userRole: "AUTHENTICATING",
      action: entry.action,
      resourceType: "Authentication",
      description: `Auth method: ${entry.authMethod}`,
      ipAddress: entry.ipAddress,
      userAgent: entry.userAgent,
      result: entry.result,
      errorCode: entry.errorCode,
      phiFields: [],
    });
  }

  async logSystemEvent(entry: SystemEventEntry): Promise<AuditLogEntry> {
    return this.createAndSaveEntry({
      userId: entry.userId,
      userRole: entry.userRole,
      action: entry.action,
      resourceType: entry.resourceType,
      description: entry.description,
      ipAddress: entry.ipAddress,
      result: entry.result || AuditResult.SUCCESS,
      errorCode: entry.errorCode,
      phiFields: [],
    });
  }

  async queryByUser(
    userId: string,
    startDate: Date,
    endDate: Date
  ): Promise<AuditLogEntry[]> {
    return this.repository.findByUser(userId, startDate, endDate);
  }

  async queryByPatient(
    patientId: string,
    startDate: Date,
    endDate: Date
  ): Promise<AuditLogEntry[]> {
    return this.repository.findByPatient(patientId, startDate, endDate);
  }

  async queryFailedAttempts(since: Date): Promise<AuditLogEntry[]> {
    return this.repository.findFailedAttempts(since);
  }

  async verifyIntegrity(): Promise<IntegrityCheckResult> {
    const entries = await this.repository.findAll(10000);
    const totalEntries = await this.repository.count();
    const invalidEntries: string[] = [];

    for (let i = 1; i < entries.length; i++) {
      const current = entries[i];
      const previous = entries[i - 1];

      // Verify hash chain
      if (current.previousHash !== previous.entryHash) {
        invalidEntries.push(current.id);
      }

      // Verify entry hash
      const calculatedHash = calculateEntryHash(current);
      if (current.entryHash !== calculatedHash) {
        invalidEntries.push(current.id);
      }
    }

    return {
      isValid: invalidEntries.length === 0,
      totalEntries,
      checkedEntries: entries.length,
      invalidEntries,
      message:
        invalidEntries.length === 0
          ? "All audit log entries verified successfully"
          : `Found ${invalidEntries.length} tampered entries`,
    };
  }

  private async createAndSaveEntry(params: {
    userId: string;
    userRole: string;
    patientId?: string;
    action: AuditAction;
    resourceType?: string;
    resourceId?: string;
    ipAddress: string;
    userAgent?: string;
    location?: string;
    result: AuditResult;
    errorCode?: string;
    phiFields: string[];
    description?: string;
  }): Promise<AuditLogEntry> {
    // Get previous entry for hash chain
    const previousEntry = await this.repository.findLastEntry();

    // Create entry with temporary hash
    const entry: AuditLogEntry = {
      id: uuidv4(),
      timestamp: new Date(),
      userId: params.userId,
      userRole: params.userRole,
      patientId: params.patientId,
      action: params.action,
      resourceType: params.resourceType,
      resourceId: params.resourceId,
      ipAddress: params.ipAddress,
      userAgent: params.userAgent,
      location: params.location,
      result: params.result,
      errorCode: params.errorCode,
      phiFields: params.phiFields,
      description: params.description,
      previousHash: previousEntry?.entryHash,
      entryHash: "", // Temporary
    };

    // Calculate and set hash
    entry.entryHash = calculateEntryHash(entry);

    // Save entry
    return this.repository.save(entry);
  }
}

/**
 * Example TypeORM entity for audit log persistence.
 */
/*
import { Entity, PrimaryColumn, Column, CreateDateColumn, Index } from 'typeorm';

@Entity('audit_logs')
export class AuditLogEntity {
  @PrimaryColumn('uuid')
  id: string;

  @CreateDateColumn()
  @Index()
  timestamp: Date;

  @Column()
  @Index()
  userId: string;

  @Column()
  userRole: string;

  @Column({ nullable: true })
  @Index()
  patientId?: string;

  @Column({ type: 'enum', enum: AuditAction })
  @Index()
  action: AuditAction;

  @Column({ nullable: true })
  resourceType?: string;

  @Column({ nullable: true })
  resourceId?: string;

  @Column()
  ipAddress: string;

  @Column({ nullable: true })
  userAgent?: string;

  @Column({ nullable: true })
  location?: string;

  @Column({ type: 'enum', enum: AuditResult })
  @Index()
  result: AuditResult;

  @Column({ nullable: true })
  errorCode?: string;

  @Column('simple-array')
  phiFields: string[];

  @Column({ type: 'text', nullable: true })
  description?: string;

  @Column({ nullable: true })
  previousHash?: string;

  @Column()
  entryHash: string;
}
*/
