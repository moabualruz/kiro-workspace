-- Add storage tracking columns to users table
-- This demonstrates the expand-contract pattern for zero-downtime migrations

-- Phase 1: Expand - Add new column
ALTER TABLE users ADD COLUMN storage_used_bytes BIGINT DEFAULT 0;
ALTER TABLE users ADD COLUMN storage_limit_bytes BIGINT DEFAULT 1073741824; -- 1GB default

-- Create index for storage queries
CREATE INDEX idx_users_storage_used ON users(storage_used_bytes);

-- Backfill existing users with default values (already done with DEFAULT)
-- For production, you might want to calculate actual storage:
-- UPDATE users SET storage_used_bytes = (
--     SELECT COALESCE(SUM(file_size), 0) 
--     FROM files 
--     WHERE files.user_id = users.id
-- );

-- Add storage tracking table
CREATE TABLE storage_usage_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    storage_used_bytes BIGINT NOT NULL,
    recorded_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_storage_history_user_id ON storage_usage_history(user_id);
CREATE INDEX idx_storage_history_recorded_at ON storage_usage_history(recorded_at DESC);

-- Add function to track storage changes
CREATE OR REPLACE FUNCTION track_storage_change()
RETURNS TRIGGER AS $$
BEGIN
    IF (TG_OP = 'UPDATE' AND OLD.storage_used_bytes != NEW.storage_used_bytes) THEN
        INSERT INTO storage_usage_history (user_id, storage_used_bytes)
        VALUES (NEW.id, NEW.storage_used_bytes);
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Create trigger
CREATE TRIGGER trigger_track_storage_change
AFTER UPDATE ON users
FOR EACH ROW
EXECUTE FUNCTION track_storage_change();
