import 'package:example/domain/entities/{{entity_name}}.dart';
import 'package:example/domain/repositories/{{repository_name}}.dart';
import 'package:example/domain/value_objects/{{id_type}}.dart';

/// Input DTO for {{UseCaseName}} use case
class {{UseCaseName}}Input {
  final String {{inputField1}};
  final String {{inputField2}};
  // Add more input fields as needed

  const {{UseCaseName}}Input({
    required this.{{inputField1}},
    required this.{{inputField2}},
  });
}

/// Output DTO for {{UseCaseName}} use case
class {{UseCaseName}}Output {
  final String {{outputField1}};
  final String {{outputField2}};
  final DateTime createdAt;
  // Add more output fields as needed

  const {{UseCaseName}}Output({
    required this.{{outputField1}},
    required this.{{outputField2}},
    required this.createdAt,
  });
}

/// {{UseCaseName}} use case
/// 
/// Orchestrates the {{useCaseName}} operation by coordinating domain entities and repositories.
class {{UseCaseName}}UseCase {
  final {{RepositoryName}} _{{repositoryName}};
  // Inject additional repositories or domain services here

  const {{UseCaseName}}UseCase(this._{{repositoryName}});

  /// Executes the {{useCaseName}} operation
  /// 
  /// Returns the result of the operation.
  /// 
  /// Throws:
  /// - [ValidationException] if input is invalid
  /// - [ConflictException] if entity already exists
  /// - [NotFoundException] if required entity is not found
  Future<{{UseCaseName}}Output> execute({{UseCaseName}}Input input) async {
    // 1. Validate input (basic validation, domain validation in entity)
    _validateInput(input);

    // 2. Check business rules (e.g., uniqueness, existence)
    await _checkBusinessRules(input);

    // 3. Create or retrieve domain entity
    final {{entityName}} = await _createOrRetrieve{{EntityName}}(input);

    // 4. Execute business logic (in entity)
    // {{entityName}}.someBusinessMethod();

    // 5. Persist entity
    await _{{repositoryName}}.save({{entityName}});

    // 6. Publish domain events
    await _publishDomainEvents({{entityName}});

    // 7. Return output DTO
    return _toOutput({{entityName}});
  }

  /// Validates the input data
  void _validateInput({{UseCaseName}}Input input) {
    if (input.{{inputField1}}.trim().isEmpty) {
      throw ValidationException('{{InputField1}} is required');
    }

    if (input.{{inputField2}}.trim().isEmpty) {
      throw ValidationException('{{InputField2}} is required');
    }

    // Add more validation rules here
  }

  /// Checks business rules before creating/updating entity
  Future<void> _checkBusinessRules({{UseCaseName}}Input input) async {
    // Example: Check if entity already exists
    // final existing = await _{{repositoryName}}.findBy{{InputField1}}(input.{{inputField1}});
    // if (existing != null) {
    //   throw ConflictException('{{EntityName}} with this {{inputField1}} already exists');
    // }

    // Add more business rule checks here
  }

  /// Creates or retrieves the domain entity
  Future<{{EntityName}}> _createOrRetrieve{{EntityName}}({{UseCaseName}}Input input) async {
    // Example: Create new entity
    final {{entityName}} = {{EntityName}}(
      id: {{IdType}}.generate(),
      {{inputField1}}: input.{{inputField1}},
      {{inputField2}}: input.{{inputField2}},
    );

    // Example: Retrieve existing entity
    // final {{entityName}} = await _{{repositoryName}}.findById(input.id);
    // if ({{entityName}} == null) {
    //   throw NotFoundException('{{EntityName}} ${input.id} not found');
    // }

    return {{entityName}};
  }

  /// Publishes domain events from the entity
  Future<void> _publishDomainEvents({{EntityName}} {{entityName}}) async {
    final events = {{entityName}}.getDomainEvents();

    for (final event in events) {
      // Publish event to event bus
      // await _eventPublisher.publish(event);
      print('Domain event: $event');
    }

    {{entityName}}.clearDomainEvents();
  }

  /// Converts domain entity to output DTO
  {{UseCaseName}}Output _toOutput({{EntityName}} {{entityName}}) {
    return {{UseCaseName}}Output(
      {{outputField1}}: {{entityName}}.id.value,
      {{outputField2}}: {{entityName}}.{{inputField1}},
      createdAt: {{entityName}}.createdAt,
      // Map more fields as needed
    );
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
