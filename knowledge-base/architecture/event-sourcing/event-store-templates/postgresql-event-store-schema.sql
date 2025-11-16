-- PostgreSQL Event Store Schema
-- This schema provides a complete event store implementation with support for
-- event sourcing, snapshots, and projections.

-- Events table: Stores all domain events
CREATE TABLE IF NOT EXISTS events (
    event_id UUID PRIMARY KEY,
    aggregate_id UUID NOT NULL,
    aggregate_type VARCHAR(255) NOT NULL,
    event_type VARCHAR(255) NOT NULL,
    event_version INT NOT NULL,
    event_data JSONB NOT NULL,
    metadata JSONB,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    sequence_number BIGSERIAL UNIQUE NOT NULL
);

-- Indexes for efficient querying
CREATE INDEX IF NOT EXISTS idx_events_aggregate_id ON events(aggregate_id);
CREATE INDEX IF NOT EXISTS idx_events_aggregate_type ON events(aggregate_type);
CREATE INDEX IF NOT EXISTS idx_events_created_at ON events(created_at);
CREATE INDEX IF NOT EXISTS idx_events_sequence_number ON events(sequence_number);
CREATE INDEX IF NOT EXISTS idx_events_aggregate_sequence ON events(aggregate_id, sequence_number);
CREATE INDEX IF NOT EXISTS idx_events_event_type ON events(event_type);

-- Snapshots table: Stores aggregate snapshots for performance optimization
CREATE TABLE IF NOT EXISTS snapshots (
    snapshot_id UUID PRIMARY KEY,
    aggregate_id UUID NOT NULL,
    aggregate_type VARCHAR(255) NOT NULL,
    snapshot_version INT NOT NULL,
    snapshot_data JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(aggregate_id, aggregate_type)
);

-- Indexes for snapshots
CREATE INDEX IF NOT EXISTS idx_snapshots_aggregate_id ON snapshots(aggregate_id);
CREATE INDEX IF NOT EXISTS idx_snapshots_aggregate_type ON snapshots(aggregate_type);
CREATE INDEX IF NOT EXISTS idx_snapshots_created_at ON snapshots(created_at);

-- Projection state table: Tracks projection progress
CREATE TABLE IF NOT EXISTS projection_state (
    projection_name VARCHAR(255) PRIMARY KEY,
    last_processed_sequence BIGINT NOT NULL DEFAULT 0,
    last_updated TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Sagas table: Stores saga state for distributed transactions
CREATE TABLE IF NOT EXISTS sagas (
    saga_id UUID PRIMARY KEY,
    saga_type VARCHAR(255) NOT NULL,
    state JSONB NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'RUNNING',
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    completed_at TIMESTAMP
);

-- Indexes for sagas
CREATE INDEX IF NOT EXISTS idx_sagas_status ON sagas(status);
CREATE INDEX IF NOT EXISTS idx_sagas_created_at ON sagas(created_at);
CREATE INDEX IF NOT EXISTS idx_sagas_saga_type ON sagas(saga_type);

-- Dead letter queue: Stores failed events for retry
CREATE TABLE IF NOT EXISTS dead_letter_queue (
    dlq_id UUID PRIMARY KEY,
    event_id UUID NOT NULL,
    event_data JSONB NOT NULL,
    error_message TEXT,
    retry_count INT NOT NULL DEFAULT 0,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_retry_at TIMESTAMP
);

-- Indexes for DLQ
CREATE INDEX IF NOT EXISTS idx_dlq_event_id ON dead_letter_queue(event_id);
CREATE INDEX IF NOT EXISTS idx_dlq_retry_count ON dead_letter_queue(retry_count);
CREATE INDEX IF NOT EXISTS idx_dlq_created_at ON dead_letter_queue(created_at);

-- Event archive table: For archiving old events
CREATE TABLE IF NOT EXISTS events_archive (
    event_id UUID PRIMARY KEY,
    aggregate_id UUID NOT NULL,
    aggregate_type VARCHAR(255) NOT NULL,
    event_type VARCHAR(255) NOT NULL,
    event_version INT NOT NULL,
    event_data JSONB NOT NULL,
    metadata JSONB,
    created_at TIMESTAMP NOT NULL,
    sequence_number BIGINT NOT NULL,
    archived_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for archive
CREATE INDEX IF NOT EXISTS idx_events_archive_aggregate_id ON events_archive(aggregate_id);
CREATE INDEX IF NOT EXISTS idx_events_archive_created_at ON events_archive(created_at);
CREATE INDEX IF NOT EXISTS idx_events_archive_archived_at ON events_archive(archived_at);

-- Idempotency table: Prevents duplicate command processing
CREATE TABLE IF NOT EXISTS idempotency_keys (
    idempotency_key VARCHAR(255) PRIMARY KEY,
    command_type VARCHAR(255) NOT NULL,
    result JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for idempotency
CREATE INDEX IF NOT EXISTS idx_idempotency_keys_created_at ON idempotency_keys(created_at);

-- Event store metadata table: Tracks event store statistics
CREATE TABLE IF NOT EXISTS event_store_metadata (
    key VARCHAR(255) PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Functions for common operations

-- Function to get events for an aggregate
CREATE OR REPLACE FUNCTION get_aggregate_events(p_aggregate_id UUID)
RETURNS TABLE (
    event_id UUID,
    event_type VARCHAR,
    event_version INT,
    event_data JSONB,
    created_at TIMESTAMP,
    sequence_number BIGINT
) AS $$
BEGIN
    RETURN QUERY
    SELECT e.event_id, e.event_type, e.event_version, e.event_data, e.created_at, e.sequence_number
    FROM events e
    WHERE e.aggregate_id = p_aggregate_id
    ORDER BY e.sequence_number ASC;
END;
$$ LANGUAGE plpgsql;

-- Function to get events since a sequence number
CREATE OR REPLACE FUNCTION get_events_since(p_sequence BIGINT)
RETURNS TABLE (
    event_id UUID,
    aggregate_id UUID,
    event_type VARCHAR,
    event_version INT,
    event_data JSONB,
    created_at TIMESTAMP,
    sequence_number BIGINT
) AS $$
BEGIN
    RETURN QUERY
    SELECT e.event_id, e.aggregate_id, e.event_type, e.event_version, e.event_data, e.created_at, e.sequence_number
    FROM events e
    WHERE e.sequence_number > p_sequence
    ORDER BY e.sequence_number ASC;
END;
$$ LANGUAGE plpgsql;

-- Function to get latest snapshot for an aggregate
CREATE OR REPLACE FUNCTION get_latest_snapshot(p_aggregate_id UUID)
RETURNS TABLE (
    snapshot_id UUID,
    aggregate_type VARCHAR,
    snapshot_version INT,
    snapshot_data JSONB,
    created_at TIMESTAMP
) AS $$
BEGIN
    RETURN QUERY
    SELECT s.snapshot_id, s.aggregate_type, s.snapshot_version, s.snapshot_data, s.created_at
    FROM snapshots s
    WHERE s.aggregate_id = p_aggregate_id
    ORDER BY s.created_at DESC
    LIMIT 1;
END;
$$ LANGUAGE plpgsql;

-- Function to get projection state
CREATE OR REPLACE FUNCTION get_projection_state(p_projection_name VARCHAR)
RETURNS TABLE (
    projection_name VARCHAR,
    last_processed_sequence BIGINT,
    last_updated TIMESTAMP
) AS $$
BEGIN
    RETURN QUERY
    SELECT ps.projection_name, ps.last_processed_sequence, ps.last_updated
    FROM projection_state ps
    WHERE ps.projection_name = p_projection_name;
END;
$$ LANGUAGE plpgsql;

-- Function to update projection state
CREATE OR REPLACE FUNCTION update_projection_state(p_projection_name VARCHAR, p_sequence BIGINT)
RETURNS VOID AS $$
BEGIN
    INSERT INTO projection_state (projection_name, last_processed_sequence, last_updated)
    VALUES (p_projection_name, p_sequence, CURRENT_TIMESTAMP)
    ON CONFLICT (projection_name) DO UPDATE
    SET last_processed_sequence = p_sequence, last_updated = CURRENT_TIMESTAMP;
END;
$$ LANGUAGE plpgsql;

-- Function to archive old events
CREATE OR REPLACE FUNCTION archive_old_events(p_before_date TIMESTAMP)
RETURNS INT AS $$
DECLARE
    v_count INT;
BEGIN
    -- Copy events to archive
    INSERT INTO events_archive
    SELECT * FROM events WHERE created_at < p_before_date;
    
    GET DIAGNOSTICS v_count = ROW_COUNT;
    
    -- Delete from active table
    DELETE FROM events WHERE created_at < p_before_date;
    
    RETURN v_count;
END;
$$ LANGUAGE plpgsql;

-- Function to get event store statistics
CREATE OR REPLACE FUNCTION get_event_store_stats()
RETURNS TABLE (
    total_events BIGINT,
    total_snapshots BIGINT,
    total_sagas BIGINT,
    oldest_event_date TIMESTAMP,
    newest_event_date TIMESTAMP,
    average_events_per_aggregate NUMERIC
) AS $$
BEGIN
    RETURN QUERY
    SELECT
        COUNT(DISTINCT e.event_id)::BIGINT,
        COUNT(DISTINCT s.snapshot_id)::BIGINT,
        COUNT(DISTINCT sa.saga_id)::BIGINT,
        MIN(e.created_at),
        MAX(e.created_at),
        COUNT(e.event_id)::NUMERIC / NULLIF(COUNT(DISTINCT e.aggregate_id), 0)
    FROM events e
    LEFT JOIN snapshots s ON TRUE
    LEFT JOIN sagas sa ON TRUE;
END;
$$ LANGUAGE plpgsql;

-- Triggers for automatic timestamp updates

CREATE OR REPLACE FUNCTION update_projection_state_timestamp()
RETURNS TRIGGER AS $$
BEGIN
    NEW.last_updated = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER projection_state_timestamp_trigger
BEFORE UPDATE ON projection_state
FOR EACH ROW
EXECUTE FUNCTION update_projection_state_timestamp();

CREATE OR REPLACE FUNCTION update_saga_timestamp()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER saga_timestamp_trigger
BEFORE UPDATE ON sagas
FOR EACH ROW
EXECUTE FUNCTION update_saga_timestamp();

-- Cleanup old idempotency keys (older than 24 hours)
CREATE OR REPLACE FUNCTION cleanup_old_idempotency_keys()
RETURNS INT AS $$
DECLARE
    v_count INT;
BEGIN
    DELETE FROM idempotency_keys
    WHERE created_at < CURRENT_TIMESTAMP - INTERVAL '24 hours';
    
    GET DIAGNOSTICS v_count = ROW_COUNT;
    RETURN v_count;
END;
$$ LANGUAGE plpgsql;

-- Cleanup old DLQ entries (older than 7 days)
CREATE OR REPLACE FUNCTION cleanup_old_dlq_entries()
RETURNS INT AS $$
DECLARE
    v_count INT;
BEGIN
    DELETE FROM dead_letter_queue
    WHERE created_at < CURRENT_TIMESTAMP - INTERVAL '7 days'
    AND retry_count >= 3;
    
    GET DIAGNOSTICS v_count = ROW_COUNT;
    RETURN v_count;
END;
$$ LANGUAGE plpgsql;

-- Comments for documentation
COMMENT ON TABLE events IS 'Stores all domain events in append-only fashion';
COMMENT ON TABLE snapshots IS 'Stores aggregate snapshots for performance optimization';
COMMENT ON TABLE projection_state IS 'Tracks projection progress for event processing';
COMMENT ON TABLE sagas IS 'Stores saga state for distributed transactions';
COMMENT ON TABLE dead_letter_queue IS 'Stores failed events for retry processing';
COMMENT ON TABLE events_archive IS 'Archive for old events to reduce active table size';
COMMENT ON TABLE idempotency_keys IS 'Prevents duplicate command processing';

COMMENT ON COLUMN events.sequence_number IS 'Global ordering of all events for projections';
COMMENT ON COLUMN events.event_data IS 'Serialized event payload in JSON format';
COMMENT ON COLUMN events.metadata IS 'Additional context: correlation IDs, user info, etc.';

COMMENT ON COLUMN snapshots.snapshot_version IS 'Version of the aggregate at snapshot time';
COMMENT ON COLUMN snapshots.snapshot_data IS 'Serialized aggregate state in JSON format';

COMMENT ON COLUMN sagas.status IS 'Saga status: RUNNING, COMPLETED, FAILED, COMPENSATING';
COMMENT ON COLUMN sagas.state IS 'Current saga state in JSON format';
