package entity

import (
	"errors"
	"fmt"
	"time"

	"github.com/example/domain/valueobject"
	"github.com/example/domain/event"
)

// {{EntityName}} entity
// Represents a {{EntityName}} in the domain with unique identity and business logic.
type {{EntityName}} struct {
	id           valueobject.{{IdType}}
	{{property1}} {{property1Type}}
	{{property2}} {{property2Type}}
	createdAt    time.Time
	updatedAt    time.Time
	domainEvents []event.DomainEvent
}

// New{{EntityName}} creates a new {{EntityName}} entity
func New{{EntityName}}(
	id valueobject.{{IdType}},
	{{property1}} {{property1Type}},
	{{property2}} {{property2Type}},
) (*{{EntityName}}, error) {
	now := time.Now()
	entity := &{{EntityName}}{
		id:           id,
		{{property1}}: {{property1}},
		{{property2}}: {{property2}},
		createdAt:    now,
		updatedAt:    now,
		domainEvents: make([]event.DomainEvent, 0),
	}

	if err := entity.validate(); err != nil {
		return nil, err
	}

	return entity, nil
}

// validate validates the entity's invariants
func (e *{{EntityName}}) validate() error {
	if e.{{property1}} == "" {
		return errors.New("{{property1}} cannot be empty")
	}
	// Add more validation rules here
	return nil
}

// ID gets the entity ID
func (e *{{EntityName}}) ID() valueobject.{{IdType}} {
	return e.id
}

// {{Property1}} gets {{property1}}
func (e *{{EntityName}}) {{Property1}}() {{property1Type}} {
	return e.{{property1}}
}

// {{Property2}} gets {{property2}}
func (e *{{EntityName}}) {{Property2}}() {{property2Type}} {
	return e.{{property2}}
}

// CreatedAt gets created at timestamp
func (e *{{EntityName}}) CreatedAt() time.Time {
	return e.createdAt
}

// UpdatedAt gets updated at timestamp
func (e *{{EntityName}}) UpdatedAt() time.Time {
	return e.updatedAt
}

// Update{{Property1}} updates {{property1}} and emits a domain event
func (e *{{EntityName}}) Update{{Property1}}(new{{Property1}} {{property1Type}}) error {
	if new{{Property1}} == "" {
		return errors.New("{{property1}} cannot be empty")
	}

	e.{{property1}} = new{{Property1}}
	e.updatedAt = time.Now()

	// Emit domain event
	e.addDomainEvent(&{{EntityName}}{{Property1}}Updated{
		{{EntityName}}ID:  e.id,
		New{{Property1}}: new{{Property1}},
		OccurredAt:       e.updatedAt,
	})

	return nil
}

// Update{{Property2}} updates {{property2}} and emits a domain event
func (e *{{EntityName}}) Update{{Property2}}(new{{Property2}} {{property2Type}}) {
	e.{{property2}} = new{{Property2}}
	e.updatedAt = time.Now()

	// Emit domain event
	e.addDomainEvent(&{{EntityName}}{{Property2}}Updated{
		{{EntityName}}ID:  e.id,
		New{{Property2}}: new{{Property2}},
		OccurredAt:       e.updatedAt,
	})
}

// addDomainEvent adds a domain event to the entity
func (e *{{EntityName}}) addDomainEvent(evt event.DomainEvent) {
	e.domainEvents = append(e.domainEvents, evt)
}

// DomainEvents gets all domain events
func (e *{{EntityName}}) DomainEvents() []event.DomainEvent {
	// Return a copy to prevent external modification
	events := make([]event.DomainEvent, len(e.domainEvents))
	copy(events, e.domainEvents)
	return events
}

// ClearDomainEvents clears all domain events
func (e *{{EntityName}}) ClearDomainEvents() {
	e.domainEvents = make([]event.DomainEvent, 0)
}

// Equals checks equality based on identity (ID), not attributes
func (e *{{EntityName}}) Equals(other *{{EntityName}}) bool {
	if other == nil {
		return false
	}
	return e.id.Equals(other.id)
}

// String returns a string representation of the entity
func (e *{{EntityName}}) String() string {
	return fmt.Sprintf("{{EntityName}}(id=%v, {{property1}}=%v, {{property2}}=%v)",
		e.id, e.{{property1}}, e.{{property2}})
}

// Domain Events

// {{EntityName}}{{Property1}}Updated event
type {{EntityName}}{{Property1}}Updated struct {
	{{EntityName}}ID  valueobject.{{IdType}}
	New{{Property1}} {{property1Type}}
	OccurredAt       time.Time
}

// EventType returns the event type
func (e *{{EntityName}}{{Property1}}Updated) EventType() string {
	return "{{EntityName}}{{Property1}}Updated"
}

// EventOccurredAt returns when the event occurred
func (e *{{EntityName}}{{Property1}}Updated) EventOccurredAt() time.Time {
	return e.OccurredAt
}

// {{EntityName}}{{Property2}}Updated event
type {{EntityName}}{{Property2}}Updated struct {
	{{EntityName}}ID  valueobject.{{IdType}}
	New{{Property2}} {{property2Type}}
	OccurredAt       time.Time
}

// EventType returns the event type
func (e *{{EntityName}}{{Property2}}Updated) EventType() string {
	return "{{EntityName}}{{Property2}}Updated"
}

// EventOccurredAt returns when the event occurred
func (e *{{EntityName}}{{Property2}}Updated) EventOccurredAt() time.Time {
	return e.OccurredAt
}
