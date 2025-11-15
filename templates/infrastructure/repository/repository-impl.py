"""SQLAlchemy implementation of {{EntityName}}Repository."""

from typing import List, Optional

from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.exc import SQLAlchemyError

from ...domain.entities.{{entity_name}} import {{EntityName}}
from ...domain.repositories.{{entity_name}}_repository import {{EntityName}}Repository
from ...domain.value_objects.{{id_type}} import {{IdType}}
from .models import {{EntityName}}Model


class SQLAlchemy{{EntityName}}Repository({{EntityName}}Repository):
    """
    SQLAlchemy implementation of {{EntityName}}Repository.
    
    This is an adapter that implements the repository port using SQLAlchemy.
    """

    def __init__(self, session: AsyncSession):
        """
        Initialize repository with database session.
        
        Args:
            session: SQLAlchemy async session
        """
        self._session = session

    async def save(self, {{entity_name}}: {{EntityName}}) -> {{EntityName}}:
        """
        Save a {{entity_name}} (create or update).
        
        Args:
            {{entity_name}}: {{EntityName}} entity to save
            
        Returns:
            Saved {{entity_name}} entity
            
        Raises:
            RepositoryException: If save operation fails
        """
        try:
            # Check if {{entity_name}} exists
            stmt = select({{EntityName}}Model).where(
                {{EntityName}}Model.id == {{entity_name}}.id.value
            )
            result = await self._session.execute(stmt)
            existing_model = result.scalar_one_or_none()

            if existing_model:
                # Update existing
                self._update_model(existing_model, {{entity_name}})
                model = existing_model
            else:
                # Create new
                model = self._to_model({{entity_name}})
                self._session.add(model)

            await self._session.commit()
            await self._session.refresh(model)

            return self._to_entity(model)
        except SQLAlchemyError as e:
            await self._session.rollback()
            raise RepositoryException(f"Failed to save {{entity_name}}: {str(e)}") from e

    async def find_by_id(self, {{entity_name}}_id: {{IdType}}) -> Optional[{{EntityName}}]:
        """
        Find a {{entity_name}} by its ID.
        
        Args:
            {{entity_name}}_id: {{EntityName}} identifier
            
        Returns:
            {{EntityName}} entity if found, None otherwise
            
        Raises:
            RepositoryException: If find operation fails
        """
        try:
            stmt = select({{EntityName}}Model).where(
                {{EntityName}}Model.id == {{entity_name}}_id.value
            )
            result = await self._session.execute(stmt)
            model = result.scalar_one_or_none()

            if model is None:
                return None

            return self._to_entity(model)
        except SQLAlchemyError as e:
            raise RepositoryException(
                f"Failed to find {{entity_name}} by id: {str(e)}"
            ) from e

    async def find_all(self) -> List[{{EntityName}}]:
        """
        Retrieve all {{entity_name}}s.
        
        Returns:
            List of all {{entity_name}} entities
            
        Raises:
            RepositoryException: If find operation fails
        """
        try:
            stmt = select({{EntityName}}Model).order_by({{EntityName}}Model.created_at.desc())
            result = await self._session.execute(stmt)
            models = result.scalars().all()

            return [self._to_entity(model) for model in models]
        except SQLAlchemyError as e:
            raise RepositoryException(f"Failed to find all {{entity_name}}s: {str(e)}") from e

    async def delete(self, {{entity_name}}_id: {{IdType}}) -> bool:
        """
        Delete a {{entity_name}} by its ID.
        
        Args:
            {{entity_name}}_id: {{EntityName}} identifier
            
        Returns:
            True if {{entity_name}} was deleted, False if not found
            
        Raises:
            RepositoryException: If delete operation fails
        """
        try:
            stmt = select({{EntityName}}Model).where(
                {{EntityName}}Model.id == {{entity_name}}_id.value
            )
            result = await self._session.execute(stmt)
            model = result.scalar_one_or_none()

            if model is None:
                return False

            await self._session.delete(model)
            await self._session.commit()

            return True
        except SQLAlchemyError as e:
            await self._session.rollback()
            raise RepositoryException(f"Failed to delete {{entity_name}}: {str(e)}") from e

    async def exists(self, {{entity_name}}_id: {{IdType}}) -> bool:
        """
        Check if a {{entity_name}} exists.
        
        Args:
            {{entity_name}}_id: {{EntityName}} identifier
            
        Returns:
            True if {{entity_name}} exists, False otherwise
            
        Raises:
            RepositoryException: If exists check fails
        """
        try:
            stmt = select({{EntityName}}Model.id).where(
                {{EntityName}}Model.id == {{entity_name}}_id.value
            )
            result = await self._session.execute(stmt)
            return result.scalar_one_or_none() is not None
        except SQLAlchemyError as e:
            raise RepositoryException(
                f"Failed to check {{entity_name}} existence: {str(e)}"
            ) from e

    # Add custom query methods here
    # Example:
    # async def find_by_{{property1}}(self, {{property1}}: {{Property1Type}}) -> List[{{EntityName}}]:
    #     """Find {{entity_name}}s by {{property1}}."""
    #     try:
    #         stmt = select({{EntityName}}Model).where(
    #             {{EntityName}}Model.{{property1}} == {{property1}}.value
    #         )
    #         result = await self._session.execute(stmt)
    #         models = result.scalars().all()
    #         return [self._to_entity(model) for model in models]
    #     except SQLAlchemyError as e:
    #         raise RepositoryException(
    #             f"Failed to find {{entity_name}}s by {{property1}}: {str(e)}"
    #         ) from e

    @staticmethod
    def _to_model({{entity_name}}: {{EntityName}}) -> {{EntityName}}Model:
        """
        Convert domain entity to database model.
        
        Args:
            {{entity_name}}: {{EntityName}} entity
            
        Returns:
            {{EntityName}}Model instance
        """
        return {{EntityName}}Model(
            id={{entity_name}}.id.value,
            # Add other fields here
            created_at={{entity_name}}.created_at,
            updated_at={{entity_name}}.updated_at,
        )

    @staticmethod
    def _update_model(model: {{EntityName}}Model, {{entity_name}}: {{EntityName}}) -> None:
        """
        Update database model from domain entity.
        
        Args:
            model: {{EntityName}}Model instance to update
            {{entity_name}}: {{EntityName}} entity with new values
        """
        # Update fields here
        # model.field = {{entity_name}}.field
        model.updated_at = {{entity_name}}.updated_at

    @staticmethod
    def _to_entity(model: {{EntityName}}Model) -> {{EntityName}}:
        """
        Convert database model to domain entity.
        
        Args:
            model: {{EntityName}}Model instance
            
        Returns:
            {{EntityName}} entity
        """
        return {{EntityName}}(
            {{entity_name}}_id={{IdType}}(model.id),
            # Add other fields here
            created_at=model.created_at,
            updated_at=model.updated_at,
        )


class RepositoryException(Exception):
    """Exception raised when repository operations fail."""
    pass
