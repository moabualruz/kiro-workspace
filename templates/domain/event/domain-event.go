package event

import "time"

// DomainEvent base interface for domain events
type DomainEvent interface {
	EventType() string
	EventOccurredAt() time.Time
}

// {{EventName}} domain event
// Represents that {{eventName}} occurred in the domain.
// This event is immutable and contains all relevant context.
type {{EventName}} struct {
	{{Property1}} {{property1Type}}
	{{Property2}} {{property2Type}}
	OccurredAt    time.Time
}

// New{{EventName}} creates a new {{EventName}} event
func New{{EventName}}(
	{{property1}} {{property1Type}},
	{{property2}} {{property2Type}},
) *{{EventName}} {
	return &{{EventName}}{
		{{Property1}}: {{property1}},
		{{Property2}}: {{property2}},
		OccurredAt:    time.Now(),
	}
}

// EventType returns the event type
func (e *{{EventName}}) EventType() string {
	return "{{EventName}}"
}

// EventOccurredAt returns when the event occurred
func (e *{{EventName}}) EventOccurredAt() time.Time {
	return e.OccurredAt
}
