import 'package:equatable/equatable.dart';

import '../value_objects/{{id_type}}.dart';
import '../events/domain_event.dart';

/// {{EntityName}} entity
/// 
/// Represents a {{EntityName}} in the domain with unique identity and business logic.
class {{EntityName}} extends Equatable {
  final {{IdType}} id;
  {{property1Type}} _{{property1}};
  {{property2Type}} _{{property2}};
  final DateTime createdAt;
  DateTime _updatedAt;
  final List<DomainEvent> _domainEvents = [];

  {{EntityName}}({
    required this.id,
    required {{property1Type}} {{property1}},
    required {{property2Type}} {{property2}},
    DateTime? createdAt,
    DateTime? updatedAt,
  })  : _{{property1}} = {{property1}},
        _{{property2}} = {{property2}},
        createdAt = createdAt ?? DateTime.now(),
        _updatedAt = updatedAt ?? DateTime.now() {
    _validate();
  }

  /// Validates the entity's invariants
  void _validate() {
    if (_{{property1}}.isEmpty) {
      throw ArgumentError('{{Property1}} cannot be empty');
    }
    // Add more validation rules here
  }

  /// Gets {{property1}}
  {{property1Type}} get {{property1}} => _{{property1}};

  /// Gets {{property2}}
  {{property2Type}} get {{property2}} => _{{property2}};

  /// Gets updated at timestamp
  DateTime get updatedAt => _updatedAt;

  /// Example business logic method
  /// Updates {{property1}} and emits a domain event
  void update{{Property1}}({{property1Type}} new{{Property1}}) {
    if (new{{Property1}}.isEmpty) {
      throw ArgumentError('{{Property1}} cannot be empty');
    }

    _{{property1}} = new{{Property1}};
    _updatedAt = DateTime.now();

    // Emit domain event
    _addDomainEvent(
      {{EntityName}}{{Property1}}Updated(
        {{entityName}}Id: id,
        new{{Property1}}: new{{Property1}},
        occurredAt: _updatedAt,
      ),
    );
  }

  /// Example business logic method
  /// Updates {{property2}} and emits a domain event
  void update{{Property2}}({{property2Type}} new{{Property2}}) {
    _{{property2}} = new{{Property2}};
    _updatedAt = DateTime.now();

    // Emit domain event
    _addDomainEvent(
      {{EntityName}}{{Property2}}Updated(
        {{entityName}}Id: id,
        new{{Property2}}: new{{Property2}},
        occurredAt: _updatedAt,
      ),
    );
  }

  /// Adds a domain event to the entity
  void _addDomainEvent(DomainEvent event) {
    _domainEvents.add(event);
  }

  /// Gets all domain events
  List<DomainEvent> getDomainEvents() {
    return List.unmodifiable(_domainEvents);
  }

  /// Clears all domain events
  void clearDomainEvents() {
    _domainEvents.clear();
  }

  /// Equality is based on identity (ID), not attributes
  @override
  List<Object?> get props => [id];

  @override
  String toString() {
    return '{{EntityName}}(id: $id, {{property1}}: $_{{property1}}, {{property2}}: $_{{property2}})';
  }

  /// Creates a copy of this entity with updated fields
  {{EntityName}} copyWith({
    {{property1Type}}? {{property1}},
    {{property2Type}}? {{property2}},
    DateTime? updatedAt,
  }) {
    return {{EntityName}}(
      id: id,
      {{property1}}: {{property1}} ?? _{{property1}},
      {{property2}}: {{property2}} ?? _{{property2}},
      createdAt: createdAt,
      updatedAt: updatedAt ?? _updatedAt,
    );
  }
}

// Domain Events

/// Event emitted when {{property1}} is updated
class {{EntityName}}{{Property1}}Updated extends DomainEvent {
  final {{IdType}} {{entityName}}Id;
  final {{property1Type}} new{{Property1}};
  final DateTime occurredAt;

  {{EntityName}}{{Property1}}Updated({
    required this.{{entityName}}Id,
    required this.new{{Property1}},
    required this.occurredAt,
  });

  @override
  String get eventType => '{{EntityName}}{{Property1}}Updated';

  @override
  DateTime get eventOccurredAt => occurredAt;

  @override
  List<Object?> get props => [{{entityName}}Id, new{{Property1}}, occurredAt];
}

/// Event emitted when {{property2}} is updated
class {{EntityName}}{{Property2}}Updated extends DomainEvent {
  final {{IdType}} {{entityName}}Id;
  final {{property2Type}} new{{Property2}};
  final DateTime occurredAt;

  {{EntityName}}{{Property2}}Updated({
    required this.{{entityName}}Id,
    required this.new{{Property2}},
    required this.occurredAt,
  });

  @override
  String get eventType => '{{EntityName}}{{Property2}}Updated';

  @override
  DateTime get eventOccurredAt => occurredAt;

  @override
  List<Object?> get props => [{{entityName}}Id, new{{Property2}}, occurredAt];
}
