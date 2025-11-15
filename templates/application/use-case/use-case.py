"""
{{UseCaseName}} use case module
"""
from dataclasses import dataclass
from datetime import datetime
from typing import Protocol

from domain.entities.{{entity_name}} import {{EntityName}}
from domain.repositories.{{repository_name}} import {{RepositoryName}}
from domain.value_objects.{{id_type}} import {{IdType}}


@dataclass
class {{UseCaseName}}Input:
    """Input DTO for {{UseCaseName}} use case"""
    {{input_field_1}}: str
    {{input_field_2}}: str
    # Add more input fields as needed


@dataclass
class {{UseCaseName}}Output:
    """Output DTO for {{UseCaseName}} use case"""
    {{output_field_1}}: str
    {{output_field_2}}: str
    created_at: datetime
    # Add more output fields as needed


class {{UseCaseName}}UseCase:
    """
    {{UseCaseName}} use case
    
    Orchestrates the {{use_case_name}} operation by coordinating domain entities and repositories.
    """

    def __init__(
        self,
        {{repository_name}}: {{RepositoryName}}
        # Inject additional repositories or domain services here
    ):
        self._{{repository_name}} = {{repository_name}}

    async def execute(self, input_data: {{UseCaseName}}Input) -> {{UseCaseName}}Output:
        """
        Executes the {{use_case_name}} operation
        
        Args:
            input_data: The input data for the operation
            
        Returns:
            The result of the operation
            
        Raises:
            ValidationError: If input is invalid
            ConflictError: If entity already exists
            NotFoundError: If required entity is not found
        """
        # 1. Validate input (basic validation, domain validation in entity)
        self._validate_input(input_data)

        # 2. Check business rules (e.g., uniqueness, existence)
        await self._check_business_rules(input_data)

        # 3. Create or retrieve domain entity
        {{entity_name}} = await self._create_or_retrieve_{{entity_name}}(input_data)

        # 4. Execute business logic (in entity)
        # {{entity_name}}.some_business_method()

        # 5. Persist entity
        await self._{{repository_name}}.save({{entity_name}})

        # 6. Publish domain events
        await self._publish_domain_events({{entity_name}})

        # 7. Return output DTO
        return self._to_output({{entity_name}})

    def _validate_input(self, input_data: {{UseCaseName}}Input) -> None:
        """Validates the input data"""
        if not input_data.{{input_field_1}} or not input_data.{{input_field_1}}.strip():
            raise ValidationError("{{InputField1}} is required")

        if not input_data.{{input_field_2}} or not input_data.{{input_field_2}}.strip():
            raise ValidationError("{{InputField2}} is required")

        # Add more validation rules here

    async def _check_business_rules(self, input_data: {{UseCaseName}}Input) -> None:
        """Checks business rules before creating/updating entity"""
        # Example: Check if entity already exists
        # existing = await self._{{repository_name}}.find_by_{{input_field_1}}(input_data.{{input_field_1}})
        # if existing:
        #     raise ConflictError(f"{{EntityName}} with this {{input_field_1}} already exists")

        # Add more business rule checks here
        pass

    async def _create_or_retrieve_{{entity_name}}(
        self, input_data: {{UseCaseName}}Input
    ) -> {{EntityName}}:
        """Creates or retrieves the domain entity"""
        # Example: Create new entity
        {{entity_name}} = {{EntityName}}(
            id={{IdType}}.generate(),
            {{input_field_1}}=input_data.{{input_field_1}},
            {{input_field_2}}=input_data.{{input_field_2}}
        )

        # Example: Retrieve existing entity
        # {{entity_name}} = await self._{{repository_name}}.find_by_id(input_data.id)
        # if not {{entity_name}}:
        #     raise NotFoundError(f"{{EntityName}} {input_data.id} not found")

        return {{entity_name}}

    async def _publish_domain_events(self, {{entity_name}}: {{EntityName}}) -> None:
        """Publishes domain events from the entity"""
        events = {{entity_name}}.get_domain_events()
        
        for event in events:
            # Publish event to event bus
            # await self._event_publisher.publish(event)
            print(f"Domain event: {event}")
        
        {{entity_name}}.clear_domain_events()

    def _to_output(self, {{entity_name}}: {{EntityName}}) -> {{UseCaseName}}Output:
        """Converts domain entity to output DTO"""
        return {{UseCaseName}}Output(
            {{output_field_1}}={{entity_name}}.id.value,
            {{output_field_2}}={{entity_name}}.{{input_field_1}},
            created_at={{entity_name}}.created_at
            # Map more fields as needed
        )


# Custom exception classes

class ValidationError(Exception):
    """Raised when input validation fails"""
    pass


class ConflictError(Exception):
    """Raised when entity already exists"""
    pass


class NotFoundError(Exception):
    """Raised when entity is not found"""
    pass
