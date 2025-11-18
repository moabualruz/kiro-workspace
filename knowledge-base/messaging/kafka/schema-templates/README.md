# Event Schema Templates

This directory contains schema templates for defining event structures in different formats.

## Formats

- **JSON Schema**: Human-readable, flexible, widely supported
- **Avro**: Compact binary format, built-in schema evolution
- **Protobuf**: Efficient binary format, good for gRPC integration

## Usage

1. Choose the appropriate format for your use case
2. Copy the template
3. Customize for your domain events
4. Validate against the schema
5. Register with schema registry (if using Avro/Protobuf)

## Schema Evolution

All templates support backward and forward compatibility through:

- Adding optional fields
- Never removing required fields
- Never changing field types
- Using default values for new fields

## Related Documentation

- [Event Schema Design](../event-schema-design.md)
- [Kafka Fundamentals](../kafka-fundamentals.md)
