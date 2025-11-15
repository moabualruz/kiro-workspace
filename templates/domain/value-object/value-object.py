"""{{ValueObjectName}} value object module"""

from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class {{ValueObjectName}}:
    """
    {{ValueObjectName}} value object
    
    Immutable value object representing {{valueObjectName}}.
    Equality is based on value, not identity.
    """
    
    {{property1}}: {{property1Type}}

    def __post_init__(self) -> None:
        """Validates the value object's invariants"""
        self._validate()

    def _validate(self) -> None:
        """Validates the value object"""
        if not self.{{property1}} or not self.{{property1}}.strip():
            raise ValueError("{{Property1}} cannot be empty")
        # Add more validation rules here

    def with_{{property1}}(self, new_{{property1}}: {{property1Type}}) -> "{{ValueObjectName}}":
        """Returns a new instance with modified value"""
        return {{ValueObjectName}}(new_{{property1}})

    def __str__(self) -> str:
        """String representation"""
        return str(self.{{property1}})

    def __repr__(self) -> str:
        """Detailed representation"""
        return f"{{ValueObjectName}}({{property1}}={self.{{property1}}!r})"

    @classmethod
    def from_string(cls, value: str) -> "{{ValueObjectName}}":
        """Factory method for creating {{ValueObjectName}} from string"""
        return cls(value)
