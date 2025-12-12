"""{{EventName}} domain event module"""

from abc import ABC, abstractmethod
from dataclasses import dataclass
from datetime import datetime
from typing import Any, Dict


class DomainEvent(ABC):
    """Base class for domain events"""

    @property
    @abstractmethod
    def event_type(self) -> str:
        """Returns the event type"""
        pass

    @property
    @abstractmethod
    def occurred_at(self) -> datetime:
        """Returns when the event occurred"""
        pass


@dataclass(frozen=True)
class {{EventName}}(DomainEvent):
    """
    {{EventName}} domain event
    
    Represents that {{event_name}} occurred in the domain.
    This event is immutable and contains all relevant context.
    """

    {{property1}}: {{property1Type}}
    {{property2}}: {{property2Type}}
    occurred_at: datetime

    def __init__(
        self,
        {{property1}}: {{property1Type}},
        {{property2}}: {{property2Type}},
        occurred_at: datetime = None,
    ):
        object.__setattr__(self, '{{property1}}', {{property1}})
        object.__setattr__(self, '{{property2}}', {{property2}})
        object.__setattr__(self, 'occurred_at', occurred_at or datetime.now())

    @property
    def event_type(self) -> str:
        return "{{EventName}}"

    def to_dict(self) -> Dict[str, Any]:
        """Serializes the event to a dictionary"""
        return {
            'event_type': self.event_type,
            '{{property1}}': self.{{property1}},
            '{{property2}}': self.{{property2}},
            'occurred_at': self.occurred_at.isoformat(),
        }

    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> "{{EventName}}":
        """Deserializes the event from a dictionary"""
        return cls(
            {{property1}}=data['{{property1}}'],
            {{property2}}=data['{{property2}}'],
            occurred_at=datetime.fromisoformat(data['occurred_at']),
        )
