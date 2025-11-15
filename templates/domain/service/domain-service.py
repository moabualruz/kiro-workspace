"""{{ServiceName}} domain service module"""

from ..entities.{{entity1}} import {{Entity1}}
from ..repositories.{{repository1}} import {{Repository1}}


class {{ServiceName}}:
    """
    {{ServiceName}} domain service
    
    Encapsulates domain logic that doesn't naturally fit within a single entity.
    This service is stateless and contains business rules.
    """

    def __init__(self, {{repository1}}: {{Repository1}}):
        self._{{repository1}} = {{repository1}}

    async def perform_operation(self, {{entity1}}: {{Entity1}}) -> None:
        """
        Example domain operation
        
        Performs a domain-specific operation involving business logic.
        """
        # Validate business rules
        self._validate_business_rules({{entity1}})

        # Perform domain logic
        # Add your business logic here

        # Persist changes if needed
        await self._{{repository1}}.save({{entity1}})

    def _validate_business_rules(self, {{entity1}}: {{Entity1}}) -> None:
        """Validates business rules"""
        # Add validation logic here
        if {{entity1}} is None:
            raise ValueError("{{Entity1}} cannot be None")

    # Add more domain operations here
