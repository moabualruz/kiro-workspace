import 'package:equatable/equatable.dart';

/// {{ValueObjectName}} value object
/// 
/// Immutable value object representing {{valueObjectName}}.
/// Equality is based on value, not identity.
class {{ValueObjectName}} extends Equatable {
  final {{property1Type}} {{property1}};

  const {{ValueObjectName}}(this.{{property1}}) {
    _validate();
  }

  /// Validates the value object's invariants
  void _validate() {
    if ({{property1}}.isEmpty) {
      throw ArgumentError('{{Property1}} cannot be empty');
    }
    // Add more validation rules here
  }

  /// Example method that returns a new instance with modified value
  {{ValueObjectName}} with{{Property1}}({{property1Type}} new{{Property1}}) {
    return {{ValueObjectName}}(new{{Property1}});
  }

  /// Equality is based on value
  @override
  List<Object?> get props => [{{property1}}];

  @override
  String toString() {
    return {{property1}};
  }

  /// Factory method for creating {{ValueObjectName}} from string
  factory {{ValueObjectName}}.from(String value) {
    return {{ValueObjectName}}(value);
  }
}
