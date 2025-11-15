import '../entities/{{entity_name}}.dart';
import '../value_objects/{{id_type}}.dart';

/// {{EntityName}} repository interface
/// 
/// Defines the contract for persisting and retrieving {{EntityName}} entities.
/// This is a port in hexagonal architecture.
abstract class {{EntityName}}Repository {
  /// Saves a {{entityName}} (create or update)
  Future<void> save({{EntityName}} {{entityName}});

  /// Finds a {{entityName}} by ID
  /// Returns null if not found
  Future<{{EntityName}}?> findById({{IdType}} id);

  /// Finds all {{entityName}}s
  Future<List<{{EntityName}}>> findAll();

  /// Deletes a {{entityName}} by ID
  Future<void> delete({{IdType}} id);

  /// Checks if a {{entityName}} exists by ID
  Future<bool> exists({{IdType}} id);

  /// Counts all {{entityName}}s
  Future<int> count();

  // Add custom query methods here
  // Example:
  // Future<List<{{EntityName}}>> findBy{{Property1}}({{property1Type}} {{property1}});
}
