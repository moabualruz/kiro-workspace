package valueobject

import (
	"errors"
	"fmt"
)

// {{ValueObjectName}} value object
// Immutable value object representing {{valueObjectName}}.
// Equality is based on value, not identity.
type {{ValueObjectName}} struct {
	{{property1}} {{property1Type}}
}

// New{{ValueObjectName}} creates a new {{ValueObjectName}}
func New{{ValueObjectName}}({{property1}} {{property1Type}}) ({{ValueObjectName}}, error) {
	vo := {{ValueObjectName}}{{{property1}}: {{property1}}}
	
	if err := vo.validate(); err != nil {
		return {{ValueObjectName}}{}, err
	}
	
	return vo, nil
}

// validate validates the value object's invariants
func (v {{ValueObjectName}}) validate() error {
	if v.{{property1}} == "" {
		return errors.New("{{property1}} cannot be empty")
	}
	// Add more validation rules here
	return nil
}

// {{Property1}} gets the value
func (v {{ValueObjectName}}) {{Property1}}() {{property1Type}} {
	return v.{{property1}}
}

// With{{Property1}} returns a new instance with modified value
func (v {{ValueObjectName}}) With{{Property1}}(new{{Property1}} {{property1Type}}) ({{ValueObjectName}}, error) {
	return New{{ValueObjectName}}(new{{Property1}})
}

// Equals checks equality based on value
func (v {{ValueObjectName}}) Equals(other {{ValueObjectName}}) bool {
	return v.{{property1}} == other.{{property1}}
}

// String returns a string representation
func (v {{ValueObjectName}}) String() string {
	return fmt.Sprintf("%v", v.{{property1}})
}

// From creates {{ValueObjectName}} from string (factory method)
func From(value string) ({{ValueObjectName}}, error) {
	return New{{ValueObjectName}}(value)
}
