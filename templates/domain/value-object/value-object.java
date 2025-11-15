package com.example.domain.valueobject;

import java.util.Objects;

/**
 * {{ValueObjectName}} value object
 * 
 * Immutable value object representing {{valueObjectName}}.
 * Equality is based on value, not identity.
 */
public final class {{ValueObjectName}} {
    private final {{property1Type}} {{property1}};

    /**
     * Creates a new {{ValueObjectName}}
     */
    public {{ValueObjectName}}({{property1Type}} {{property1}}) {
        this.{{property1}} = {{property1}};
        validate();
    }

    /**
     * Validates the value object's invariants
     */
    private void validate() {
        if ({{property1}} == null || {{property1}}.trim().isEmpty()) {
            throw new IllegalArgumentException("{{Property1}} cannot be empty");
        }
        // Add more validation rules here
    }

    /**
     * Gets the value
     */
    public {{property1Type}} get{{Property1}}() {
        return {{property1}};
    }

    /**
     * Example method that returns a new instance with modified value
     */
    public {{ValueObjectName}} with{{Property1}}({{property1Type}} new{{Property1}}) {
        return new {{ValueObjectName}}(new{{Property1}});
    }

    /**
     * Equality is based on value
     */
    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        {{ValueObjectName}} that = ({{ValueObjectName}}) o;
        return Objects.equals({{property1}}, that.{{property1}});
    }

    @Override
    public int hashCode() {
        return Objects.hash({{property1}});
    }

    @Override
    public String toString() {
        return {{property1}};
    }

    /**
     * Factory method for creating {{ValueObjectName}} from string
     */
    public static {{ValueObjectName}} from(String value) {
        return new {{ValueObjectName}}(value);
    }
}
