import 'package:example/domain/entities/{{entity_name}}.dart';
import 'package:example/domain/repositories/{{repository_name}}.dart';

/// {{QueryName}} query
/// 
/// Represents a request to {{queryName}}.
/// Queries are immutable and represent read operations.
class {{QueryName}}Query {
  final String {{parameter1}};
  // Add more query parameters as needed

  const {{QueryName}}Query({
    required this.{{parameter1}},
  });
}

/// Result DTO for {{QueryName}} query
class {{ResultType}} {
  final String {{field1}};
  final String {{field2}};
  final DateTime createdAt;
  // Add more result fields as needed

  const {{ResultType}}({
    required this.{{field1}},
    required this.{{field2}},
    required this.createdAt,
  });
}

/// {{QueryName}} query handler
/// 
/// Executes the {{queryName}} query by retrieving data from repositories.
/// Queries are read-only and do not modify system state.
class {{QueryName}}QueryHandler {
  final {{RepositoryName}} _{{repositoryName}};
  // Inject additional repositories or read models here

  const {{QueryName}}QueryHandler(this._{{repositoryName}});

  /// Handles the {{queryName}} query
  /// 
  /// Returns the query result.
  /// 
  /// Throws:
  /// - [NotFoundException] if entity is not found
  Future<{{ResultType}}> handle({{QueryName}}Query query) async {
    // 1. Validate query parameters
    _validate(query);

    // 2. Fetch data from repository or read model
    final {{entityName}} = await _fetch{{EntityName}}(query);

    // 3. Map to DTO
    return _toDto({{entityName}});
  }

  void _validate({{QueryName}}Query query) {
    if (query.{{parameter1}}.trim().isEmpty) {
      throw ValidationException('{{Parameter1}} is required');
    }
  }

  Future<{{EntityName}}> _fetch{{EntityName}}({{QueryName}}Query query) async {
    // Example: Find by ID
    final {{entityName}} = await _{{repositoryName}}.findById(query.{{parameter1}});
    
    if ({{entityName}} == null) {
      throw NotFoundException('{{EntityName}} ${query.{{parameter1}}} not found');
    }

    return {{entityName}};
  }

  {{ResultType}} _toDto({{EntityName}} {{entityName}}) {
    return {{ResultType}}(
      {{field1}}: {{entityName}}.id.value,
      {{field2}}: {{entityName}}.{{field2}},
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

class NotFoundException implements Exception {
  final String message;

  NotFoundException(this.message);

  @override
  String toString() => 'NotFoundException: $message';
}
