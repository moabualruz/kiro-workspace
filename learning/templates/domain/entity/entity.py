"""{{EntityName}} entity module"""

from datetime import datetime
from typing import List
from dataclasses import dataclass, field

from ..value_objects.{{id_type}} import {{IdType}}
from ..events.domain_event import DomainEvent


class {{EntityName}}:
    """
    {{EntityName}} entity
    
    Represents a {{EntityName}} in the domain with unique identity and business logic.
    """

    def __init__(
        self,
        id: {{IdType}},
        {{property1}}: {{property1Type}},
        {{property2}}: {{property2Type}},
        created_at: datetime = None,
        updated_at: datetime = None,
    ):
        self._id = id
        self._{{property1}} = {{property1}}
        self._{{property2}} = {{property2}}
        self._created_at = created_at or datetime.now()
        self._updated_at = updated_at or datetime.now()
        self._domain_events: List[DomainEvent] = []
        
        self._validate()

    def _validate(self) -> None:
        """Validates the entity's invariants"""
        if not self._{{property1}} or not self._{{property1}}.strip():
            raise ValueError("{{Property1}} cannot be empty")
        # Add more validation rules here

    @property
    def id(self) -> {{IdType}}:
        """Gets the entity ID"""
        return self._id

    @property
    def {{property1}}(self) -> {{property1Type}}:
        """Gets {{property1}}"""
        return self._{{property1}}

    @property
    def {{property2}}(self) -> {{property2Type}}:
        """Gets {{property2}}"""
        return self._{{property2}}

    @property
    def created_at(self) -> datetime:
        """Gets created at timestamp"""
        return self._created_at

    @property
    def updated_at(self) -> datetime:
        """Gets updated at timestamp"""
        return self._updated_at

    def update_{{property1}}(self, new_{{property1}}: {{property1Type}}) -> None:
        """
        Example business logic method
        Updates {{property1}} and emits a domain event
        """
        if not new_{{property1}} or not new_{{property1}}.strip():
            raise ValueError("{{Property1}} cannot be empty")

        self._{{property1}} = new_{{property1}}
        self._updated_at = datetime.now()

        # Emit domain event
        self._add_domain_event(
            {{EntityName}}{{Property1}}Updated(
                {{entity_name}}_id=self._id,
                new_{{property1}}=new_{{property1}},
                occurred_at=self._updated_at,
            )
        )

    def update_{{property2}}(self, new_{{property2}}: {{property2Type}}) -> None:
        """
        Example business logic method
        Updates {{property2}} and emits a domain event
        """
        self._{{property2}} = new_{{property2}}
        self._updated_at = datetime.now()

        # Emit domain event
        self._add_domain_event(
            {{EntityName}}{{Property2}}Updated(
                {{entity_name}}_id=self._id,
                new_{{property2}}=new_{{property2}},
                occurred_at=self._updated_at,
            )
        )

    def _add_domain_event(self, event: DomainEvent) -> None:
        """Adds a domain event to the entity"""
        self._domain_events.append(event)

    def get_domain_events(self) -> List[DomainEvent]:
        """Gets all domain events"""
        return self._domain_events.copy()

    def clear_domain_events(self) -> None:
        """Clears all domain events"""
        self._domain_events.clear()

    def __eq__(self, other: object) -> bool:
        """Equality is based on identity (ID), not attributes"""
        if not isinstance(other, {{EntityName}}):
            return False
        return self._id == other._id

    def __hash__(self) -> int:
        """Hash based on ID"""
        return hash(self._id)

    def __str__(self) -> str:
        """String representation of the entity"""
        return f"{{EntityName}}(id={self._id}, {{property1}}={self._{{property1}}}, {{property2}}={self._{{property2}}})"

    def __repr__(self) -> str:
        """Detailed representation of the entity"""
        return (
            f"{{EntityName}}("
            f"id={self._id!r}, "
            f"{{property1}}={self._{{property1}}!r}, "
            f"{{property2}}={self._{{property2}}!r}, "
            f"created_at={self._created_at!r}, "
            f"updated_at={self._updated_at!r})"
        )


# Domain Events

@dataclass(frozen=True)
class {{EntityName}}{{Property1}}Updated(DomainEvent):
    """Event emitted when {{property1}} is updated"""
    
    {{entity_name}}_id: {{IdType}}
    new_{{property1}}: {{property1Type}}
    occurred_at: datetime

    @property
    def event_type(self) -> str:
        return "{{EntityName}}{{Property1}}Updated"


@dataclass(frozen=True)
class {{EntityName}}{{Property2}}Updated(DomainEvent):
    """Event emitted when {{property2}} is updated"""
    
    {{entity_name}}_id: {{IdType}}
    new_{{property2}}: {{property2Type}}
    occurred_at: datetime

    @property
    def event_type(self) -> str:
        return "{{EntityName}}{{Property2}}Updated"
