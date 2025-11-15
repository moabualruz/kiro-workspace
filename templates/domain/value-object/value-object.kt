package com.example.domain.valueobjects

/**
 * {{ValueObjectName}} value object
 * 
 * Immutable value object representing {{valueObjectName}}.
 * Equality is based on value, not identity.
 */
data class {{ValueObjectName}}(
    val {{property1}}: {{property1Type}}
) {
    init {
        validate()
    }

    /**
     * Validates the value object's invariants
     */
    private fun validate() {
        require({{property1}}.isNotBlank()) { "{{Property1}} cannot be empty" }
        // Add more validation rules here
    }

    /**
     * Example method that returns a new instance with modified value
     */
    fun with{{Property1}}(new{{Property1}}: {{property1Type}}): {{ValueObjectName}} {
        return {{ValueObjectName}}(new{{Property1}})
    }

    override fun toString(): String {
        return {{property1}}
    }

    companion object {
        /**
         * Factory method for creating {{ValueObjectName}} from string
         */
        fun from(value: String): {{ValueObjectName}} {
            return {{ValueObjectName}}(value)
        }
    }
}
