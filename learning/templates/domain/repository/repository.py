"""{{EntityName}} repository interface module"""

from abc import ABC, abstractmethod
from typing import List, Optional

from ..entities.{{entity_name}} import {{EntityName}}
from ..value_objects.{{id_type}} import {{IdType}}


class {{EntityName}}Repository(ABC):
    """
    {{EntityName}} repository interface
    
    Defines the contract for persisting and retrieving {{EntityName}} entities.
    This is a port in hexagonal architecture.
    """

    @abstractmethod
    async def save(self, {{entity_name}}: {{EntityName}}) -> None:
        """Saves a {{entity_name}} (create or update)"""
        pass

    @abstractmethod
    async def find_by_id(self, id: {{IdType}}) -> Optional[{{EntityName}}]:
        """
        Finds a {{entity_name}} by ID
        
        Returns:
            The {{entity_name}} if found, None otherwise
        """
        pass

    @abstractmethod
    async def find_all(self) -> List[{{EntityName}}]:
        """Finds all {{entity_name}}s"""
        pass

    @abstractmethod
    async def delete(self, id: {{IdType}}) -> None:
        """Deletes a {{entity_name}} by ID"""
        pass

    @abstractmethod
    async def exists(self, id: {{IdType}}) -> bool:
        """Checks if a {{entity_name}} exists by ID"""
        pass

    @abstractmethod
    async def count(self) -> int:
        """Counts all {{entity_name}}s"""
        pass

    # Add custom query methods here
    # Example:
    # @abstractmethod
    # async def find_by_{{property1}}(self, {{property1}}: {{property1Type}}) -> List[{{EntityName}}]:
    #     """Finds {{entity_name}}s by {{property1}}"""
    #     pass
