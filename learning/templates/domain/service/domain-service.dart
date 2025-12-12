import '../entities/{{entity1}}.dart';
import '../repositories/{{repository1}}.dart';

/// {{ServiceName}} domain service
/// 
/// Encapsulates domain logic that doesn't naturally fit within a single entity.
/// This service is stateless and contains business rules.
class {{ServiceName}} {
  final {{Repository1}} _{{repository1}};

  {{ServiceName}}(this._{{repository1}});

  /// Example domain operation
  /// 
  /// Performs a domain-specific operation involving business logic.
  Future<void> performOperation({{Entity1}} {{entity1}}) async {
    // Validate business rules
    _validateBusinessRules({{entity1}});

    // Perform domain logic
    // Add your business logic here

    // Persist changes if needed
    await _{{repository1}}.save({{entity1}});
  }

  /// Validates business rules
  void _validateBusinessRules({{Entity1}} {{entity1}}) {
    // Add validation logic here
    if ({{entity1}} == null) {
      throw ArgumentError('{{Entity1}} cannot be null');
    }
  }

  // Add more domain operations here
}
