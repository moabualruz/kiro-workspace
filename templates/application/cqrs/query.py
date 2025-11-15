"""
{{QueryName}} query module
"""
from dataclasses import dataclass
from datetime import datetime

from domain.entities.{{entity_name}} import {{EntityName}}
from domain.repositories.{{repository_name}} import {{RepositoryName}}


@dataclass(frozen=True)
class {{QueryName}}Query:
    """
    {{QueryName}} query
    
    Represents a request to {{query_name}}.
    Queries are immutable and represent read operations.
    """
    {{parameter_1}}: str
    # Add more query parameters as needed


@dataclass
class {{ResultType}}:
    """Result DTO for {{QueryName}} query"""
    {{field_1}}: str
    {{field_2}}: str
    created_at: datetime
    # Add more result fields as needed


class {{QueryName}}QueryHandler:
    """
    {{QueryName}} query handler
    
    Executes the {{query_name}} query by retrieving data from repositories.
    Queries are read-only and do not modify system state.
    """

    def __init__(
        self,
        {{repository_name}}: {{RepositoryName}}
        # Inject additional repositories or read models here
    ):
        self._{{repository_name}} = {{repository_name}}

    async def handle(self, query: {{QueryName}}Query) -> {{ResultType}}:
        """
        Handles the {{query_name}} query
        
        Args:
            query: The query to execute
            
        Returns:
            The query result
            
        Raises:
            NotFoundException: If entity is not found
        """
        # 1. Validate query parameters
        self._validate(query)

        # 2. Fetch data from repository or read model
        {{entity_name}} = await self._fetch_{{entity_name}}(query)

        # 3. Map to DTO
        return self._to_dto({{entity_name}})

    def _validate(self, query: {{QueryName}}Query) -> None:
        """Validates the query parameters"""
        if not query.{{parameter_1}} or not query.{{parameter_1}}.strip():
            raise ValidationError("{{Parameter1}} is required")

        # Add more validation rules here

    async def _fetch_{{entity_name}}(self, query: {{QueryName}}Query) -> {{EntityName}}:
        """Fetches the entity from repository"""
        # Example: Find by ID
        {{entity_name}} = await self._{{repository_name}}.find_by_id(query.{{parameter_1}})
        
        if not {{entity_name}}:
            raise NotFoundException(f"{{EntityName}} {query.{{parameter_1}}} not found")

        # Example: Find by other criteria
        # {{entity_name}} = await self._{{repository_name}}.find_by_{{parameter_1}}(query.{{parameter_1}})

        return {{entity_name}}

    def _to_dto(self, {{entity_name}}: {{EntityName}}) -> {{ResultType}}:
        """Maps domain entity to DTO"""
        return {{ResultType}}(
            {{field_1}}={{entity_name}}.id.value,
            {{field_2}}={{entity_name}}.{{field_2}},
            created_at={{entity_name}}.created_at
            # Map more fields as needed
        )


# Custom exception classes

class ValidationError(Exception):
    """Raised when query validation fails"""
    pass


class NotFoundException(Exception):
    """Raised when entity is not found"""
    pass
