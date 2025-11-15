import 'dart:convert';
import 'package:crypto/crypto.dart';
import 'package:uuid/uuid.dart';

/// HIPAA-compliant audit logger for tracking PHI access and security events.
/// Implements §164.312(b) Audit Controls requirement.
abstract class AuditLogger {
  Future<AuditLogEntry> logPhiAccess(PhiAccessEntry entry);
  Future<AuditLogEntry> logAuthentication(AuthenticationEntry entry);
  Future<AuditLogEntry> logSystemEvent(SystemEventEntry entry);
  Future<List<AuditLogEntry>> queryByUser(
      String userId, DateTime startDate, DateTime endDate);
  Future<List<AuditLogEntry>> queryByPatient(
      String patientId, DateTime startDate, DateTime endDate);
  Future<List<AuditLogEntry>> queryFailedAttempts(DateTime since);
  Future<IntegrityCheckResult> verifyIntegrity();
}

/// Audit log entry with all required HIPAA fields.
class AuditLogEntry {
  final String id;
  final DateTime timestamp;
  final String userId;
  final String userRole;
  final String? patientId;
  final AuditAction action;
  final String? resourceType;
  final String? resourceId;
  final String ipAddress;
  final String? userAgent;
  final String? location;
  final AuditResult result;
  final String? errorCode;
  final List<String> phiFields;
  final String? description;
  final String? previousHash;
  final String entryHash;

  AuditLogEntry({
    required this.id,
    required this.timestamp,
    required this.userId,
    required this.userRole,
    this.patientId,
    required this.action,
    this.resourceType,
    this.resourceId,
    required this.ipAddress,
    this.userAgent,
    this.location,
    required this.result,
    this.errorCode,
    required this.phiFields,
    this.description,
    this.previousHash,
    required this.entryHash,
  });

  static String calculateHash(AuditLogEntry entry) {
    final data = [
      entry.id,
      entry.timestamp.toIso8601String(),
      entry.userId,
      entry.action.name,
      entry.resourceType ?? '',
      entry.resourceId ?? '',
      entry.result.name,
      entry.previousHash ?? '',
    ].join('|');

    final bytes = utf8.encode(data);
    final digest = sha256.convert(bytes);
    return digest.toString();
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'timestamp': timestamp.toIso8601String(),
        'userId': userId,
        'userRole': userRole,
        'patientId': patientId,
        'action': action.name,
        'resourceType': resourceType,
        'resourceId': resourceId,
        'ipAddress': ipAddress,
        'userAgent': userAgent,
        'location': location,
        'result': result.name,
        'errorCode': errorCode,
        'phiFields': phiFields,
        'description': description,
        'previousHash': previousHash,
        'entryHash': entryHash,
      };

  factory AuditLogEntry.fromJson(Map<String, dynamic> json) => AuditLogEntry(
        id: json['id'] as String,
        timestamp: DateTime.parse(json['timestamp'] as String),
        userId: json['userId'] as String,
        userRole: json['userRole'] as String,
        patientId: json['patientId'] as String?,
        action: AuditAction.values.byName(json['action'] as String),
        resourceType: json['resourceType'] as String?,
        resourceId: json['resourceId'] as String?,
        ipAddress: json['ipAddress'] as String,
        userAgent: json['userAgent'] as String?,
        location: json['location'] as String?,
        result: AuditResult.values.byName(json['result'] as String),
        errorCode: json['errorCode'] as String?,
        phiFields: (json['phiFields'] as List<dynamic>).cast<String>(),
        description: json['description'] as String?,
        previousHash: json['previousHash'] as String?,
        entryHash: json['entryHash'] as String,
      );
}

enum AuditAction {
  view,
  create,
  update,
  delete,
  export,
  login,
  logout,
  loginFailed,
  passwordChange,
  configChange,
  permissionChange,
  roleAssignment,
  backup,
  restore,
  keyRotation,
}

enum AuditResult {
  success,
  failure,
}

/// PHI access entry for logging patient data access.
class PhiAccessEntry {
  final String userId;
  final String userRole;
  final String patientId;
  final AuditAction action;
  final String resourceType;
  final String resourceId;
  final List<String> phiFields;
  final String ipAddress;
  final String? userAgent;
  final AuditResult result;
  final String? errorCode;

  PhiAccessEntry({
    required this.userId,
    required this.userRole,
    required this.patientId,
    required this.action,
    required this.resourceType,
    required this.resourceId,
    required this.phiFields,
    required this.ipAddress,
    this.userAgent,
    this.result = AuditResult.success,
    this.errorCode,
  });
}

/// Authentication event entry.
class AuthenticationEntry {
  final String userId;
  final AuditAction action;
  final String authMethod;
  final String ipAddress;
  final String? userAgent;
  final AuditResult result;
  final String? errorCode;

  AuthenticationEntry({
    required this.userId,
    required this.action,
    required this.authMethod,
    required this.ipAddress,
    this.userAgent,
    required this.result,
    this.errorCode,
  });
}

/// System event entry for configuration and security changes.
class SystemEventEntry {
  final String userId;
  final String userRole;
  final AuditAction action;
  final String resourceType;
  final String description;
  final String ipAddress;
  final AuditResult result;
  final String? errorCode;

  SystemEventEntry({
    required this.userId,
    required this.userRole,
    required this.action,
    required this.resourceType,
    required this.description,
    required this.ipAddress,
    this.result = AuditResult.success,
    this.errorCode,
  });
}

/// Result of integrity verification check.
class IntegrityCheckResult {
  final bool isValid;
  final int totalEntries;
  final int checkedEntries;
  final List<String> invalidEntries;
  final String message;

  IntegrityCheckResult({
    required this.isValid,
    required this.totalEntries,
    required this.checkedEntries,
    required this.invalidEntries,
    required this.message,
  });
}

/// Repository interface for audit log persistence.
abstract class AuditLogRepository {
  Future<AuditLogEntry> save(AuditLogEntry entry);
  Future<List<AuditLogEntry>> findByUser(
      String userId, DateTime startDate, DateTime endDate);
  Future<List<AuditLogEntry>> findByPatient(
      String patientId, DateTime startDate, DateTime endDate);
  Future<List<AuditLogEntry>> findFailedAttempts(DateTime since);
  Future<AuditLogEntry?> findLastEntry();
  Future<List<AuditLogEntry>> findAll({int limit = 1000});
  Future<int> count();
}

/// Default implementation of HIPAA audit logger with tamper-proof hash chain.
class HipaaAuditLogger implements AuditLogger {
  final AuditLogRepository repository;
  final Uuid _uuid = const Uuid();

  HipaaAuditLogger(this.repository);

  @override
  Future<AuditLogEntry> logPhiAccess(PhiAccessEntry entry) async {
    return _createAndSaveEntry(
      userId: entry.userId,
      userRole: entry.userRole,
      patientId: entry.patientId,
      action: entry.action,
      resourceType: entry.resourceType,
      resourceId: entry.resourceId,
      ipAddress: entry.ipAddress,
      userAgent: entry.userAgent,
      result: entry.result,
      errorCode: entry.errorCode,
      phiFields: entry.phiFields,
    );
  }

  @override
  Future<AuditLogEntry> logAuthentication(AuthenticationEntry entry) async {
    return _createAndSaveEntry(
      userId: entry.userId,
      userRole: 'AUTHENTICATING',
      action: entry.action,
      resourceType: 'Authentication',
      description: 'Auth method: ${entry.authMethod}',
      ipAddress: entry.ipAddress,
      userAgent: entry.userAgent,
      result: entry.result,
      errorCode: entry.errorCode,
      phiFields: [],
    );
  }

  @override
  Future<AuditLogEntry> logSystemEvent(SystemEventEntry entry) async {
    return _createAndSaveEntry(
      userId: entry.userId,
      userRole: entry.userRole,
      action: entry.action,
      resourceType: entry.resourceType,
      description: entry.description,
      ipAddress: entry.ipAddress,
      result: entry.result,
      errorCode: entry.errorCode,
      phiFields: [],
    );
  }

  @override
  Future<List<AuditLogEntry>> queryByUser(
      String userId, DateTime startDate, DateTime endDate) async {
    return repository.findByUser(userId, startDate, endDate);
  }

  @override
  Future<List<AuditLogEntry>> queryByPatient(
      String patientId, DateTime startDate, DateTime endDate) async {
    return repository.findByPatient(patientId, startDate, endDate);
  }

  @override
  Future<List<AuditLogEntry>> queryFailedAttempts(DateTime since) async {
    return repository.findFailedAttempts(since);
  }

  @override
  Future<IntegrityCheckResult> verifyIntegrity() async {
    final entries = await repository.findAll(limit: 10000);
    final totalEntries = await repository.count();
    final invalidEntries = <String>[];

    for (var i = 1; i < entries.length; i++) {
      final current = entries[i];
      final previous = entries[i - 1];

      // Verify hash chain
      if (current.previousHash != previous.entryHash) {
        invalidEntries.add(current.id);
      }

      // Verify entry hash
      final calculatedHash = AuditLogEntry.calculateHash(current);
      if (current.entryHash != calculatedHash) {
        invalidEntries.add(current.id);
      }
    }

    return IntegrityCheckResult(
      isValid: invalidEntries.isEmpty,
      totalEntries: totalEntries,
      checkedEntries: entries.length,
      invalidEntries: invalidEntries,
      message: invalidEntries.isEmpty
          ? 'All audit log entries verified successfully'
          : 'Found ${invalidEntries.length} tampered entries',
    );
  }

  Future<AuditLogEntry> _createAndSaveEntry({
    required String userId,
    required String userRole,
    String? patientId,
    required AuditAction action,
    String? resourceType,
    String? resourceId,
    required String ipAddress,
    String? userAgent,
    String? location,
    required AuditResult result,
    String? errorCode,
    required List<String> phiFields,
    String? description,
  }) async {
    // Get previous entry for hash chain
    final previousEntry = await repository.findLastEntry();

    // Create entry with temporary hash
    final entry = AuditLogEntry(
      id: _uuid.v4(),
      timestamp: DateTime.now().toUtc(),
      userId: userId,
      userRole: userRole,
      patientId: patientId,
      action: action,
      resourceType: resourceType,
      resourceId: resourceId,
      ipAddress: ipAddress,
      userAgent: userAgent,
      location: location,
      result: result,
      errorCode: errorCode,
      phiFields: phiFields,
      description: description,
      previousHash: previousEntry?.entryHash,
      entryHash: '', // Temporary
    );

    // Calculate and create final entry with hash
    final entryHash = AuditLogEntry.calculateHash(entry);
    final finalEntry = AuditLogEntry(
      id: entry.id,
      timestamp: entry.timestamp,
      userId: entry.userId,
      userRole: entry.userRole,
      patientId: entry.patientId,
      action: entry.action,
      resourceType: entry.resourceType,
      resourceId: entry.resourceId,
      ipAddress: entry.ipAddress,
      userAgent: entry.userAgent,
      location: entry.location,
      result: entry.result,
      errorCode: entry.errorCode,
      phiFields: entry.phiFields,
      description: entry.description,
      previousHash: entry.previousHash,
      entryHash: entryHash,
    );

    return repository.save(finalEntry);
  }
}

/*
Example Drift table for audit log persistence:

class AuditLogs extends Table {
  TextColumn get id => text()();
  DateTimeColumn get timestamp => dateTime()();
  TextColumn get userId => text()();
  TextColumn get userRole => text()();
  TextColumn get patientId => text().nullable()();
  TextColumn get action => text()();
  TextColumn get resourceType => text().nullable()();
  TextColumn get resourceId => text().nullable()();
  TextColumn get ipAddress => text()();
  TextColumn get userAgent => text().nullable()();
  TextColumn get location => text().nullable()();
  TextColumn get result => text()();
  TextColumn get errorCode => text().nullable()();
  TextColumn get phiFields => text()(); // JSON array
  TextColumn get description => text().nullable()();
  TextColumn get previousHash => text().nullable()();
  TextColumn get entryHash => text()();

  @override
  Set<Column> get primaryKey => {id};
}
*/
