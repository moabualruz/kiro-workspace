import 'package:drift/drift.dart';

import '../../domain/entities/{{entity_name}}.dart';
import '../../domain/repositories/{{entity_name}}_repository.dart';
import '../../domain/value_objects/{{id_type}}.dart';
import '../database/database.dart';

/// Drift (SQLite) implementation of {{EntityName}}Repository.
/// This is an adapter that implements the repository port using Drift.
class Drift{{EntityName}}Repository implements {{EntityName}}Repository {
  final AppDatabase _database;

  Drift{{EntityName}}Repository(this._database);

  @override
  Future<{{EntityName}}> save({{EntityName}} {{entityName}}) async {
    try {
      // Check if entity exists
      final existing = await (_database.select(_database.{{entityName}}s)
            ..where((t) => t.id.equals({{entityName}}.id.value)))
          .getSingleOrNull();

      if (existing != null) {
        // Update existing
        await (_database.update(_database.{{entityName}}s)
              ..where((t) => t.id.equals({{entityName}}.id.value)))
            .write(_toCompanion({{entityName}}));
      } else {
        // Insert new
        await _database.into(_database.{{entityName}}s).insert(_toCompanion({{entityName}}));
      }

      // Fetch and return the saved entity
      final saved = await findById({{entityName}}.id);
      if (saved == null) {
        throw RepositoryException('Failed to retrieve {{entity_name}} after save');
      }
      return saved;
    } catch (e) {
      throw RepositoryException('Failed to save {{entity_name}}: $e');
    }
  }

  @override
  Future<{{EntityName}}?> findById({{IdType}} id) async {
    try {
      final data = await (_database.select(_database.{{entityName}}s)
            ..where((t) => t.id.equals(id.value)))
          .getSingleOrNull();

      if (data == null) {
        return null;
      }

      return _toEntity(data);
    } catch (e) {
      throw RepositoryException('Failed to find {{entity_name}} by id: $e');
    }
  }

  @override
  Future<List<{{EntityName}}>> findAll() async {
    try {
      final data = await (_database.select(_database.{{entityName}}s)
            ..orderBy([(t) => OrderingTerm.desc(t.createdAt)]))
          .get();

      return data.map(_toEntity).toList();
    } catch (e) {
      throw RepositoryException('Failed to find all {{entity_name}}s: $e');
    }
  }

  @override
  Future<bool> delete({{IdType}} id) async {
    try {
      final count = await (_database.delete(_database.{{entityName}}s)
            ..where((t) => t.id.equals(id.value)))
          .go();

      return count > 0;
    } catch (e) {
      throw RepositoryException('Failed to delete {{entity_name}}: $e');
    }
  }

  @override
  Future<bool> exists({{IdType}} id) async {
    try {
      final data = await (_database.select(_database.{{entityName}}s)
            ..where((t) => t.id.equals(id.value)))
          .getSingleOrNull();

      return data != null;
    } catch (e) {
      throw RepositoryException('Failed to check {{entity_name}} existence: $e');
    }
  }

  // Add custom query methods here
  // Example:
  // @override
  // Future<List<{{EntityName}}>> findBy{{Property1}}({{Property1Type}} {{property1}}) async {
  //   try {
  //     final data = await (_database.select(_database.{{entityName}}s)
  //           ..where((t) => t.{{property1}}.equals({{property1}}.value)))
  //         .get();
  //
  //     return data.map(_toEntity).toList();
  //   } catch (e) {
  //     throw RepositoryException('Failed to find {{entity_name}}s by {{property1}}: $e');
  //   }
  // }

  /// Convert domain entity to Drift companion for insert/update
  {{EntityName}}sCompanion _toCompanion({{EntityName}} entity) {
    return {{EntityName}}sCompanion(
      id: Value(entity.id.value),
      // Add other fields here
      createdAt: Value(entity.createdAt),
      updatedAt: Value(entity.updatedAt),
    );
  }

  /// Convert Drift data to domain entity
  {{EntityName}} _toEntity({{EntityName}}Data data) {
    return {{EntityName}}(
      id: {{IdType}}(data.id),
      // Add other fields here
      createdAt: data.createdAt,
      updatedAt: data.updatedAt,
    );
  }
}

/// Exception thrown when repository operations fail
class RepositoryException implements Exception {
  final String message;

  RepositoryException(this.message);

  @override
  String toString() => 'RepositoryException: $message';
}
