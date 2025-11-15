import 'package:example/domain/entities/{{entity_name}}.dart';
import 'package:example/domain/repositories/{{repository_name}}.dart';
import 'package:example/domain/value_objects/{{id_type}}.dart';
import 'package:example/domain/events/domain_event.dart';

/// {{CommandName}} command
/// 
/// Represents the intent to {{commandName}}.
/// Commands are immutable and represent user intentions.
class {{CommandName}}Command {
  final String {{field1}};
  final String {{field2}};
  // Add more command fields as needed

  const {{CommandName}}Command({
    required this.{{field1}},
    required this.{{field2}},
  });
}

/// Event bus interface
abstract class EventBus {
  Future<void> publish(DomainEvent event);
}

/// {{CommandName}} command handler
/// 
/// Executes the {{commandName}} command by coordinating domain entities and repositories.
class {{CommandName}}CommandHandler {
  final {{RepositoryName}} _{{repositoryName}};
  final EventBus _eventBus;
  // Inject additional repositories or domain services here

  const {{CommandName}}CommandHandler(
    this._{{repositoryName}},
    this._eventBus,
  );

  /// Handles the {{commandName}} command
  /// 
  /// Throws:
  /// - [ValidationException] if command is invalid
  /// - [ConflictException] if entity already exists
  /// - [NotFoundException] if required entity is not found
  Future<void> handle({{CommandName}}Command command) async {
    // 1. Validate command
    _validate(command);

    // 2. Check business rules
    await _checkBusinessRules(command);

    // 3. Create or retrieve domain entity
    final {{entityName}} = await _createOrRetrieve{{EntityName}}(command);

    // 4. Execute business logic (in entity)
    // {{entityName}}.someBusinessMethod();

    // 5. Persist entity
    await _{{repositoryName}}.save({{entityName}});

    // 6. Publish domain events
    await _publishDomainEvents({{entityName}});
  }

  void _validate({{CommandName}}Command command) {
    if (command.{{field1}}.trim().isEmpty) {
      throw ValidationException('{{Field1}} is required');
    }
    if (command.{{field2}}.trim().isEmpty) {
      throw ValidationException('{{Field2}} is required');
    }
  }

  Future<void> _checkBusinessRules({{CommandName}}Command command) async {
    // Example: Check if entity already exists
    // final existing = await _{{repositoryName}}.findBy{{Field1}}(command.{{field1}});
    // if (existing != null) {
    //   throw ConflictException('{{EntityName}} with this {{field1}} already exists');
    // }
  }

  Future<{{EntityName}}> _createOrRetrieve{{EntityName}}({{CommandName}}Command command) async {
    // Example: Create new entity
    final {{entityName}} = {{EntityName}}(
      id: {{IdType}}.generate(),
      {{field1}}: command.{{field1}},
      {{field2}}: command.{{field2}},
    );

    return {{entityName}};
  }

  Future<void> _publishDomainEvents({{EntityName}} {{entityName}}) async {
    final events = {{entityName}}.getDomainEvents();
    for (final event in events) {
      await _eventBus.publish(event);
    }
    {{entityName}}.clearDomainEvents();
  }
}

// Custom exception classes

class ValidationException implements Exception {
  final String message;

  ValidationException(this.message);

  @override
  String toString() => 'ValidationException: $message';
}

class ConflictException implements Exception {
  final String message;

  ConflictException(this.message);

  @override
  String toString() => 'ConflictException: $message';
}

class NotFoundException implements Exception {
  final String message;

  NotFoundException(this.message);

  @override
  String toString() => 'NotFoundException: $message';
}
