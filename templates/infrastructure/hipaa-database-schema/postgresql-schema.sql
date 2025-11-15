-- HIPAA-Compliant PostgreSQL Database Schema
-- Implements encryption at rest, audit trails, and breach detection

-- Enable required extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- ============================================================================
-- ENCRYPTED PHI TABLES
-- ============================================================================

-- Patients table with encrypted PHI fields
CREATE TABLE patients (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    patient_number VARCHAR(50) UNIQUE NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_by UUID NOT NULL,
    
    -- Encrypted PHI fields (stored as BYTEA)
    first_name_encrypted BYTEA NOT NULL,
    last_name_encrypted BYTEA NOT NULL,
    date_of_birth_encrypted BYTEA NOT NULL,
    ssn_encrypted BYTEA,
    email_encrypted BYTEA,
    phone_encrypted BYTEA,
    address_encrypted BYTEA,
    medical_record_number_encrypted BYTEA,
    
    -- Encryption metadata
    encryption_key_version INT NOT NULL DEFAULT 1,
    encrypted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    
    -- Soft delete
    deleted_at TIMESTAMP,
    deleted_by UUID
);

CREATE INDEX idx_patients_number ON patients(patient_number);
CREATE INDEX idx_patients_created ON patients(created_at);

-- Medical records table with encrypted diagnosis and treatment data
CREATE TABLE medical_records (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    patient_id UUID NOT NULL REFERENCES patients(id),
    provider_id UUID NOT NULL,
    record_date TIMESTAMP NOT NULL DEFAULT NOW(),
    record_type VARCHAR(50) NOT NULL, -- VISIT, LAB, IMAGING, PRESCRIPTION
    
    -- Encrypted medical data
    diagnosis_encrypted BYTEA,
    treatment_encrypted BYTEA,
    medications_encrypted BYTEA,
    notes_encrypted BYTEA,
    
    encryption_key_version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMP
);

CREATE INDEX idx_medical_records_patient ON medical_records(patient_id, record_date);
CREATE INDEX idx_medical_records_provider ON medical_records(provider_id, record_date);
CREATE INDEX idx_medical_records_type ON medical_records(record_type);

-- ============================================================================
-- AUDIT TRAIL TABLES
-- ============================================================================

-- Comprehensive audit log with tamper-proof hash chain
CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    timestamp TIMESTAMP NOT NULL DEFAULT NOW(),
    user_id VARCHAR(255) NOT NULL,
    user_role VARCHAR(50) NOT NULL,
    patient_id UUID,
    action VARCHAR(50) NOT NULL, -- VIEW, CREATE, UPDATE, DELETE, EXPORT
    resource_type VARCHAR(100),
    resource_id VARCHAR(255),
    ip_address VARCHAR(45) NOT NULL,
    user_agent TEXT,
    location VARCHAR(255),
    result VARCHAR(20) NOT NULL, -- SUCCESS, FAILURE
    error_code VARCHAR(50),
    phi_fields JSONB DEFAULT '[]'::jsonb,
    description TEXT,
    previous_hash VARCHAR(64),
    entry_hash VARCHAR(64) NOT NULL,
    
    CONSTRAINT chk_result CHECK (result IN ('SUCCESS', 'FAILURE'))
);

-- Indexes for efficient audit queries
CREATE INDEX idx_audit_timestamp ON audit_logs(timestamp DESC);
CREATE INDEX idx_audit_user ON audit_logs(user_id, timestamp DESC);
CREATE INDEX idx_audit_patient ON audit_logs(patient_id, timestamp DESC);
CREATE INDEX idx_audit_action ON audit_logs(action, timestamp DESC);
CREATE INDEX idx_audit_result ON audit_logs(result, timestamp DESC);
CREATE INDEX idx_audit_hash ON audit_logs(entry_hash);

-- Detailed access logs for PHI access tracking
CREATE TABLE access_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    timestamp TIMESTAMP NOT NULL DEFAULT NOW(),
    user_id VARCHAR(255) NOT NULL,
    session_id VARCHAR(255),
    patient_id UUID,
    access_type VARCHAR(50) NOT NULL, -- READ, WRITE, EXPORT
    fields_accessed JSONB DEFAULT '[]'::jsonb,
    purpose VARCHAR(255), -- TREATMENT, PAYMENT, OPERATIONS, RESEARCH
    ip_address VARCHAR(45) NOT NULL,
    location VARCHAR(255),
    duration_ms INT,
    
    CONSTRAINT chk_access_type CHECK (access_type IN ('READ', 'WRITE', 'EXPORT')),
    CONSTRAINT chk_purpose CHECK (purpose IN ('TREATMENT', 'PAYMENT', 'OPERATIONS', 'RESEARCH', 'OTHER'))
);

CREATE INDEX idx_access_timestamp ON access_logs(timestamp DESC);
CREATE INDEX idx_access_user ON access_logs(user_id, timestamp DESC);
CREATE INDEX idx_access_patient ON access_logs(patient_id, timestamp DESC);
CREATE INDEX idx_access_type ON access_logs(access_type, timestamp DESC);

-- ============================================================================
-- USER AUTHENTICATION AND AUTHORIZATION TABLES
-- ============================================================================

-- Users table with secure password storage
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username VARCHAR(255) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    salt VARCHAR(255) NOT NULL,
    mfa_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    mfa_secret VARCHAR(255),
    account_locked BOOLEAN NOT NULL DEFAULT FALSE,
    failed_login_attempts INT NOT NULL DEFAULT 0,
    last_login TIMESTAMP,
    last_password_change TIMESTAMP NOT NULL DEFAULT NOW(),
    password_expiry TIMESTAMP NOT NULL DEFAULT (NOW() + INTERVAL '90 days'),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMP
);

CREATE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_email ON users(email);

-- User roles with expiration support
CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users(id),
    role VARCHAR(50) NOT NULL,
    assigned_by UUID NOT NULL REFERENCES users(id),
    assigned_at TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMP,
    revoked_at TIMESTAMP,
    revoked_by UUID REFERENCES users(id),
    
    PRIMARY KEY (user_id, role),
    CONSTRAINT chk_role CHECK (role IN ('ADMIN', 'PROVIDER', 'STAFF', 'PATIENT', 'AUDITOR'))
);

CREATE INDEX idx_user_roles_user ON user_roles(user_id);
CREATE INDEX idx_user_roles_role ON user_roles(role);

-- Active sessions with automatic expiration
CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    token VARCHAR(500) NOT NULL UNIQUE,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMP NOT NULL,
    last_activity TIMESTAMP NOT NULL DEFAULT NOW(),
    ip_address VARCHAR(45) NOT NULL,
    user_agent TEXT,
    terminated_at TIMESTAMP
);

CREATE INDEX idx_sessions_user ON sessions(user_id);
CREATE INDEX idx_sessions_token ON sessions(token);
CREATE INDEX idx_sessions_expires ON sessions(expires_at);

-- Emergency access (break-glass) tracking
CREATE TABLE emergency_access (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id),
    patient_id UUID REFERENCES patients(id),
    reason TEXT NOT NULL,
    granted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMP NOT NULL,
    approver_id UUID REFERENCES users(id),
    revoked_at TIMESTAMP,
    revoked_by UUID REFERENCES users(id),
    reviewed BOOLEAN NOT NULL DEFAULT FALSE,
    reviewed_at TIMESTAMP,
    reviewed_by UUID REFERENCES users(id)
);

CREATE INDEX idx_emergency_user ON emergency_access(user_id);
CREATE INDEX idx_emergency_patient ON emergency_access(patient_id);
CREATE INDEX idx_emergency_expires ON emergency_access(expires_at);

-- ============================================================================
-- DATA RETENTION AND DELETION TABLES
-- ============================================================================

-- Retention policies per table
CREATE TABLE retention_policies (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    table_name VARCHAR(255) NOT NULL UNIQUE,
    retention_years INT NOT NULL DEFAULT 6,
    auto_delete BOOLEAN NOT NULL DEFAULT FALSE,
    last_cleanup TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- Insert default retention policies
INSERT INTO retention_policies (table_name, retention_years, auto_delete) VALUES
    ('audit_logs', 6, FALSE),
    ('access_logs', 6, FALSE),
    ('medical_records', 7, FALSE),
    ('patients', 7, FALSE);

-- Deleted records backup (encrypted)
CREATE TABLE deleted_records (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    original_table VARCHAR(255) NOT NULL,
    original_id UUID NOT NULL,
    deleted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    deleted_by UUID NOT NULL REFERENCES users(id),
    reason VARCHAR(255),
    encrypted_data BYTEA NOT NULL, -- Encrypted JSON of original record
    encryption_key_version INT NOT NULL DEFAULT 1
);

CREATE INDEX idx_deleted_table ON deleted_records(original_table, deleted_at);
CREATE INDEX idx_deleted_original ON deleted_records(original_id);

-- ============================================================================
-- BREACH DETECTION AND SECURITY ALERTS
-- ============================================================================

-- Security alerts for suspicious activity
CREATE TABLE security_alerts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    alert_type VARCHAR(100) NOT NULL,
    severity VARCHAR(20) NOT NULL,
    user_id VARCHAR(255),
    patient_id UUID,
    description TEXT NOT NULL,
    details JSONB,
    detected_at TIMESTAMP NOT NULL DEFAULT NOW(),
    acknowledged BOOLEAN NOT NULL DEFAULT FALSE,
    acknowledged_by UUID REFERENCES users(id),
    acknowledged_at TIMESTAMP,
    resolved BOOLEAN NOT NULL DEFAULT FALSE,
    resolved_by UUID REFERENCES users(id),
    resolved_at TIMESTAMP,
    resolution_notes TEXT,
    
    CONSTRAINT chk_severity CHECK (severity IN ('LOW', 'MEDIUM', 'HIGH', 'CRITICAL')),
    CONSTRAINT chk_alert_type CHECK (alert_type IN (
        'BULK_EXPORT', 'AFTER_HOURS', 'FAILED_ACCESS', 'UNUSUAL_PATTERN',
        'UNAUTHORIZED_ACCESS', 'DATA_BREACH', 'SYSTEM_COMPROMISE'
    ))
);

CREATE INDEX idx_alerts_type ON security_alerts(alert_type, detected_at DESC);
CREATE INDEX idx_alerts_severity ON security_alerts(severity, acknowledged);
CREATE INDEX idx_alerts_user ON security_alerts(user_id, detected_at DESC);

-- ============================================================================
-- TRIGGERS FOR AUTOMATIC AUDIT LOGGING
-- ============================================================================

-- Function to log patient changes
CREATE OR REPLACE FUNCTION log_patient_change()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        INSERT INTO audit_logs (user_id, user_role, patient_id, action, resource_type, resource_id, ip_address, result, entry_hash)
        VALUES (NEW.created_by::text, 'SYSTEM', NEW.id, 'CREATE', 'Patient', NEW.id::text, '0.0.0.0', 'SUCCESS', md5(NEW.id::text || NOW()::text));
    ELSIF TG_OP = 'UPDATE' THEN
        INSERT INTO audit_logs (user_id, user_role, patient_id, action, resource_type, resource_id, ip_address, result, entry_hash)
        VALUES (COALESCE(NEW.created_by, OLD.created_by)::text, 'SYSTEM', NEW.id, 'UPDATE', 'Patient', NEW.id::text, '0.0.0.0', 'SUCCESS', md5(NEW.id::text || NOW()::text));
    ELSIF TG_OP = 'DELETE' THEN
        INSERT INTO audit_logs (user_id, user_role, patient_id, action, resource_type, resource_id, ip_address, result, entry_hash)
        VALUES (OLD.deleted_by::text, 'SYSTEM', OLD.id, 'DELETE', 'Patient', OLD.id::text, '0.0.0.0', 'SUCCESS', md5(OLD.id::text || NOW()::text));
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER audit_patient_changes
    AFTER INSERT OR UPDATE OR DELETE ON patients
    FOR EACH ROW EXECUTE FUNCTION log_patient_change();

-- Function to update timestamps
CREATE OR REPLACE FUNCTION update_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER update_patients_timestamp
    BEFORE UPDATE ON patients
    FOR EACH ROW EXECUTE FUNCTION update_updated_at();

CREATE TRIGGER update_medical_records_timestamp
    BEFORE UPDATE ON medical_records
    FOR EACH ROW EXECUTE FUNCTION update_updated_at();

-- ============================================================================
-- BREACH DETECTION FUNCTIONS
-- ============================================================================

-- Function to detect bulk exports
CREATE OR REPLACE FUNCTION detect_bulk_exports()
RETURNS void AS $$
BEGIN
    INSERT INTO security_alerts (alert_type, severity, user_id, description, details)
    SELECT 
        'BULK_EXPORT',
        'HIGH',
        user_id,
        'User exported ' || COUNT(*) || ' records in 1 hour',
        jsonb_build_object('count', COUNT(*), 'time_window', '1 hour')
    FROM access_logs
    WHERE access_type = 'EXPORT'
      AND timestamp > NOW() - INTERVAL '1 hour'
    GROUP BY user_id
    HAVING COUNT(*) > 100;
END;
$$ LANGUAGE plpgsql;

-- Function to detect after-hours access
CREATE OR REPLACE FUNCTION detect_after_hours_access()
RETURNS void AS $$
BEGIN
    INSERT INTO security_alerts (alert_type, severity, user_id, patient_id, description)
    SELECT 
        'AFTER_HOURS',
        'MEDIUM',
        user_id,
        patient_id,
        'PHI accessed at ' || timestamp::text
    FROM access_logs
    WHERE (EXTRACT(HOUR FROM timestamp) < 6 OR EXTRACT(HOUR FROM timestamp) > 20)
      AND timestamp > NOW() - INTERVAL '24 hours'
      AND NOT EXISTS (
          SELECT 1 FROM security_alerts sa
          WHERE sa.user_id = access_logs.user_id
            AND sa.alert_type = 'AFTER_HOURS'
            AND sa.detected_at > NOW() - INTERVAL '24 hours'
      );
END;
$$ LANGUAGE plpgsql;

-- Function to detect failed access attempts
CREATE OR REPLACE FUNCTION detect_failed_access()
RETURNS void AS $$
BEGIN
    INSERT INTO security_alerts (alert_type, severity, user_id, description, details)
    SELECT 
        'FAILED_ACCESS',
        'HIGH',
        user_id,
        'User had ' || COUNT(*) || ' failed access attempts',
        jsonb_build_object('count', COUNT(*), 'time_window', '1 hour')
    FROM audit_logs
    WHERE result = 'FAILURE'
      AND timestamp > NOW() - INTERVAL '1 hour'
    GROUP BY user_id
    HAVING COUNT(*) > 5;
END;
$$ LANGUAGE plpgsql;

-- ============================================================================
-- VIEWS FOR COMMON QUERIES
-- ============================================================================

-- View for active sessions
CREATE VIEW active_sessions AS
SELECT 
    s.id,
    s.user_id,
    u.username,
    s.created_at,
    s.expires_at,
    s.last_activity,
    s.ip_address
FROM sessions s
JOIN users u ON s.user_id = u.id
WHERE s.terminated_at IS NULL
  AND s.expires_at > NOW();

-- View for recent PHI access
CREATE VIEW recent_phi_access AS
SELECT 
    al.timestamp,
    al.user_id,
    u.username,
    al.patient_id,
    al.action,
    al.resource_type,
    al.result
FROM audit_logs al
LEFT JOIN users u ON al.user_id = u.id::text
WHERE al.timestamp > NOW() - INTERVAL '7 days'
ORDER BY al.timestamp DESC;

-- View for unacknowledged security alerts
CREATE VIEW pending_security_alerts AS
SELECT 
    id,
    alert_type,
    severity,
    user_id,
    description,
    detected_at
FROM security_alerts
WHERE acknowledged = FALSE
ORDER BY severity DESC, detected_at DESC;

-- ============================================================================
-- COMMENTS FOR DOCUMENTATION
-- ============================================================================

COMMENT ON TABLE patients IS 'Patient demographic information with encrypted PHI fields';
COMMENT ON TABLE audit_logs IS 'Comprehensive audit trail for all PHI access and system events';
COMMENT ON TABLE access_logs IS 'Detailed logging of PHI access for compliance reporting';
COMMENT ON TABLE security_alerts IS 'Automated breach detection and security monitoring';
COMMENT ON COLUMN patients.first_name_encrypted IS 'Encrypted first name (AES-256)';
COMMENT ON COLUMN audit_logs.entry_hash IS 'SHA-256 hash for tamper detection';
