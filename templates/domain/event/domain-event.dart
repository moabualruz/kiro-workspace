import 'package:equatable/equatable.dart';

/// Base class for domain events
abstract class DomainEvent extends Equatable {
  /// Returns the event type
  String get eventType;

  /// Returns when the event occurred
  DateTime get eventOccurredAt;
}

/// {{EventName}} domain event
/// 
/// Represents that {{eventName}} occurred in the domain.
/// This event is immutable and contains all relevant context.
class {{EventName}} extends DomainEvent {
  final {{property1Type}} {{property1}};
  final {{property2Type}} {{property2}};
  final DateTime occurredAt;

  {{EventName}}({
    required this.{{property1}},
    required this.{{property2}},
    DateTime? occurredAt,
  }) : occurredAt = occurredAt ?? DateTime.now();

  @override
  String get eventType => '{{EventName}}';

  @override
  DateTime get eventOccurredAt => occurredAt;

  @override
  List<Object?> get props => [{{property1}}, {{property2}}, occurredAt];

  @override
  String toString() {
    return '{{EventName}}({{property1}}: ${{property1}}, {{property2}}: ${{property2}}, occurredAt: $occurredAt)';
  }

  /// Serializes the event to JSON
  Map<String, dynamic> toJson() {
    return {
      'eventType': eventType,
      '{{property1}}': {{property1}},
      '{{property2}}': {{property2}},
      'occurredAt': occurredAt.toIso8601String(),
    };
  }

  /// Deserializes the event from JSON
  factory {{EventName}}.fromJson(Map<String, dynamic> json) {
    return {{EventName}}(
      {{property1}}: json['{{property1}}'],
      {{property2}}: json['{{property2}}'],
      occurredAt: DateTime.parse(json['occurredAt']),
    );
  }
}
