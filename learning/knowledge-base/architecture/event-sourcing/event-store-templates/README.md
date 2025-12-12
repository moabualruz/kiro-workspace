# Event Store Templates

This directory contains templates and schemas for implementing event stores.

## Contents

### PostgreSQL Event Store Schema

The `postgresql-event-store-schema.sql` file contains:

- Events table with proper indexing
- Snapshots table for performance optimization
- Projection state table for tracking projection progress
- Indexes for efficient querying

### Key Design Decisions

1. **Event ID**: UUID for distributed systems
2. **Aggregate ID**: Identifies which aggregate the event belongs to
3. **Sequence Number**: Global ordering of all events
4. **Event Data**: JSON for flexibility
5. **Metadata**: Additional context (correlation IDs, user info, etc.)

### Usage

1. Create the event store schema in your PostgreSQL database
2. Implement the EventStore interface using the schema
3. Add indexes as needed for your query patterns
4. Monitor table growth and implement archival strategies

### Performance Considerations

- Use indexes on aggregate_id for fast retrieval
- Use sequence_number for projection updates
- Partition by time for large tables
- Archive old events to reduce active table size
- Monitor query performance and adjust indexes

### Backup and Recovery

- Regular backups of event store
- Test recovery procedures
- Document backup retention policies
- Plan for disaster recovery

## Related Documentation

- [Event Store Design](../event-store-design.md)
- [Event Sourcing Fundamentals](../event-sourcing-fundamentals.md)
- [Snapshot Strategies](../snapshot-strategies.md)
