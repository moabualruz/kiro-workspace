"""
{{CommandName}} command module
"""
from dataclasses import dataclass
from typing import Protocol

from domain.entities.{{entity_name}} import {{EntityName}}
from domain.repositories.{{repository_name}} import {{RepositoryName}}
from domain.value_objects.{{id_type}} import {{IdType}}
from domain.events.domain_event import DomainEvent


@dataclass(frozen=True)
class {{CommandName}}Command:
    """
    {{CommandName}} command
    
    Represents the intent to {{command_name}}.
    Commands are immutable and represent user intentions.
    """
    {{field_1}}: str
    {{field_2}}: str
    # Add more command fields as needed


class EventBus(Protocol):
    """Event bus interface"""
    async def publish(self, event: DomainEvent) -> None:
        """Publishes a domain event"""
        ...


class {{CommandName}}CommandHandler:
    """
    {{CommandName}} command handler
    
    Executes the {{command_name}} command by coordinating domain entities and repositories.
    """

    def __init__(
        self,
        {{repository_name}}: {{RepositoryName}},
        event_bus: EventBus
        # Inject additional repositories or domain services here
    ):
        self._{{repository_name}} = {{repository_name}}
        self._event_bus = event_bus

    async def handle(self, command: {{CommandName}}Command) -> None:
        """
        Handles the {{command_name}} command
        
        Args:
            command: The command to execute
            
        Raises:
            ValidationError: If command is invalid
            ConflictError: If entity already exists
            NotFoundException: If required entity is not found
        """
        # 1. Validate command
        self._validate(command)

        # 2. Check business rules
        await self._check_business_rules(command)

        # 3. Create or retrieve domain entity
        {{entity_name}} = await self._create_or_retrieve_{{entity_name}}(command)

        # 4. Execute business logic (in entity)
        # {{entity_name}}.some_business_method()

        # 5. Persist entity
        await self._{{repository_name}}.save({{entity_name}})

        # 6. Publish domain events
        await self._publish_domain_events({{entity_name}})

    def _validate(self, command: {{CommandName}}Command) -> None:
        """Validates the command"""
        if not command.{{field_1}} or not command.{{field_1}}.strip():
            raise ValidationError("{{Field1}} is required")

        if not command.{{field_2}} or not command.{{field_2}}.strip():
            raise ValidationError("{{Field2}} is required")

        # Add more validation rules here

    async def _check_business_rules(self, command: {{CommandName}}Command) -> None:
        """Checks business rules before executing command"""
        # Example: Check if entity already exists
        # existing = await self._{{repository_name}}.find_by_{{field_1}}(command.{{field_1}})
        # if existing:
        #     raise ConflictError(f"{{EntityName}} with this {{field_1}} already exists")

        # Add more business rule checks here
        pass

    async def _create_or_retrieve_{{entity_name}}(
        self, command: {{CommandName}}Command
    ) -> {{EntityName}}:
        """Creates or retrieves the domain entity"""
        # Example: Create new entity
        {{entity_name}} = {{EntityName}}(
            id={{IdType}}.generate(),
            {{field_1}}=command.{{field_1}},
            {{field_2}}=command.{{field_2}}
        )

        # Example: Retrieve existing entity
        # {{entity_name}} = await self._{{repository_name}}.find_by_id(command.id)
        # if not {{entity_name}}:
        #     raise NotFoundException(f"{{EntityName}} {command.id} not found")

        return {{entity_name}}

    async def _publish_domain_events(self, {{entity_name}}: {{EntityName}}) -> None:
        """Publishes domain events from the entity"""
        events = {{entity_name}}.get_domain_events()
        
        for event in events:
            await self._event_bus.publish(event)
        
        {{entity_name}}.clear_domain_events()


# Custom exception classes

class ValidationError(Exception):
    """Raised when command validation fails"""
    pass


class ConflictError(Exception):
    """Raised when entity already exists"""
    pass


class NotFoundException(Exception):
    """Raised when entity is not found"""
    pass
