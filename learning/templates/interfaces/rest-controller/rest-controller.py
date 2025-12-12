"""
REST Controller for {{EntityName}} operations.

This controller is a primary adapter in hexagonal architecture.
It handles HTTP requests/responses and delegates business logic to use cases.

Responsibilities:
- Route HTTP requests to appropriate handlers
- Validate incoming requests
- Invoke application layer use cases
- Map domain results to HTTP responses
- Handle errors and return appropriate status codes
"""

# FastAPI imports
from fastapi import APIRouter, Depends, HTTPException, status, Query
from fastapi.responses import Response
from typing import List, Optional

# Flask imports (alternative)
# from flask import Blueprint, request, jsonify
# from werkzeug.exceptions import BadRequest, NotFound, InternalServerError

# Django imports (alternative)
# from django.http import JsonResponse
# from django.views import View
# from django.views.decorators.http import require_http_methods

from ...application.use_cases.create_{{entity_name}} import Create{{EntityName}}UseCase
from ...application.use_cases.get_{{entity_name}} import Get{{EntityName}}UseCase
from ...application.use_cases.update_{{entity_name}} import Update{{EntityName}}UseCase
from ...application.use_cases.delete_{{entity_name}} import Delete{{EntityName}}UseCase
from ...application.use_cases.list_{{entity_name}}s import List{{EntityName}}sUseCase
from ...application.commands.create_{{entity_name}}_command import Create{{EntityName}}Command
from ...application.commands.update_{{entity_name}}_command import Update{{EntityName}}Command
from ...application.commands.delete_{{entity_name}}_command import Delete{{EntityName}}Command
from ...application.queries.get_{{entity_name}}_query import Get{{EntityName}}Query
from ...application.queries.list_{{entity_name}}s_query import List{{EntityName}}sQuery
from .dto.{{entity_name}}_request import Create{{EntityName}}Request, Update{{EntityName}}Request
from .dto.{{entity_name}}_response import {{EntityName}}Response
from ...infrastructure.dependencies import (
    get_create_{{entity_name}}_use_case,
    get_get_{{entity_name}}_use_case,
    get_update_{{entity_name}}_use_case,
    get_delete_{{entity_name}}_use_case,
    get_list_{{entity_name}}s_use_case,
)


# ============================================================================
# FastAPI Implementation
# ============================================================================

router = APIRouter(
    prefix="/api/v1/{{entity-name}}s",
    tags=["{{EntityName}}"],
)


@router.post(
    "",
    response_model={{EntityName}}Response,
    status_code=status.HTTP_201_CREATED,
    summary="Create a new {{entityName}}",
    description="Creates a new {{entityName}} with the provided data",
    responses={
        201: {"description": "{{EntityName}} created successfully"},
        400: {"description": "Invalid request data"},
        500: {"description": "Internal server error"},
    },
)
async def create_{{entity_name}}(
    request: Create{{EntityName}}Request,
    use_case: Create{{EntityName}}UseCase = Depends(get_create_{{entity_name}}_use_case),
) -> {{EntityName}}Response:
    """
    Create a new {{entityName}}.
    
    Args:
        request: The {{entityName}} creation request
        use_case: The create {{entityName}} use case (injected)
    
    Returns:
        The created {{entityName}}
    
    Raises:
        HTTPException: If validation fails or creation fails
    """
    try:
        command = Create{{EntityName}}Command(
            title=request.title,
            description=request.description,
            # Add other fields as needed
        )
        
        {{entity_name}} = await use_case.execute(command)
        return {{EntityName}}Response.from_domain({{entity_name}})
    except ValidationError as e:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e),
        )
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to create {{entityName}}: {str(e)}",
        )


@router.get(
    "/{id}",
    response_model={{EntityName}}Response,
    summary="Get {{entityName}} by ID",
    description="Retrieves a {{entityName}} by its unique identifier",
    responses={
        200: {"description": "{{EntityName}} found"},
        404: {"description": "{{EntityName}} not found"},
        500: {"description": "Internal server error"},
    },
)
async def get_{{entity_name}}(
    id: str,
    use_case: Get{{EntityName}}UseCase = Depends(get_get_{{entity_name}}_use_case),
) -> {{EntityName}}Response:
    """
    Get a {{entityName}} by ID.
    
    Args:
        id: The {{entityName}} ID
        use_case: The get {{entityName}} use case (injected)
    
    Returns:
        The {{entityName}}
    
    Raises:
        HTTPException: If {{entityName}} not found or retrieval fails
    """
    try:
        query = Get{{EntityName}}Query(id=id)
        {{entity_name}} = await use_case.execute(query)
        return {{EntityName}}Response.from_domain({{entity_name}})
    except NotFoundError as e:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"{{EntityName}} with id {id} not found",
        )
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to retrieve {{entityName}}: {str(e)}",
        )


@router.get(
    "",
    response_model=List[{{EntityName}}Response],
    summary="List all {{entityName}}s",
    description="Retrieves a paginated list of {{entityName}}s",
    responses={
        200: {"description": "{{EntityName}}s retrieved successfully"},
        500: {"description": "Internal server error"},
    },
)
async def list_{{entity_name}}s(
    page: int = Query(1, ge=1, description="Page number"),
    limit: int = Query(10, ge=1, le=100, description="Items per page"),
    use_case: List{{EntityName}}sUseCase = Depends(get_list_{{entity_name}}s_use_case),
) -> List[{{EntityName}}Response]:
    """
    List all {{entityName}}s with optional pagination.
    
    Args:
        page: Page number (default: 1)
        limit: Page size (default: 10, max: 100)
        use_case: The list {{entityName}}s use case (injected)
    
    Returns:
        List of {{entityName}}s
    
    Raises:
        HTTPException: If listing fails
    """
    try:
        query = List{{EntityName}}sQuery(page=page, limit=limit)
        {{entity_name}}s = await use_case.execute(query)
        return [{{EntityName}}Response.from_domain({{entity_name}}) for {{entity_name}} in {{entity_name}}s]
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to list {{entityName}}s: {str(e)}",
        )


@router.put(
    "/{id}",
    response_model={{EntityName}}Response,
    summary="Update {{entityName}}",
    description="Updates an existing {{entityName}} with the provided data",
    responses={
        200: {"description": "{{EntityName}} updated successfully"},
        400: {"description": "Invalid request data"},
        404: {"description": "{{EntityName}} not found"},
        500: {"description": "Internal server error"},
    },
)
async def update_{{entity_name}}(
    id: str,
    request: Update{{EntityName}}Request,
    use_case: Update{{EntityName}}UseCase = Depends(get_update_{{entity_name}}_use_case),
) -> {{EntityName}}Response:
    """
    Update an existing {{entityName}}.
    
    Args:
        id: The {{entityName}} ID
        request: The {{entityName}} update request
        use_case: The update {{entityName}} use case (injected)
    
    Returns:
        The updated {{entityName}}
    
    Raises:
        HTTPException: If {{entityName}} not found, validation fails, or update fails
    """
    try:
        command = Update{{EntityName}}Command(
            id=id,
            title=request.title,
            description=request.description,
            # Add other fields as needed
        )
        
        {{entity_name}} = await use_case.execute(command)
        return {{EntityName}}Response.from_domain({{entity_name}})
    except NotFoundError as e:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"{{EntityName}} with id {id} not found",
        )
    except ValidationError as e:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e),
        )
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to update {{entityName}}: {str(e)}",
        )


@router.delete(
    "/{id}",
    status_code=status.HTTP_204_NO_CONTENT,
    summary="Delete {{entityName}}",
    description="Deletes a {{entityName}} by its unique identifier",
    responses={
        204: {"description": "{{EntityName}} deleted successfully"},
        404: {"description": "{{EntityName}} not found"},
        500: {"description": "Internal server error"},
    },
)
async def delete_{{entity_name}}(
    id: str,
    use_case: Delete{{EntityName}}UseCase = Depends(get_delete_{{entity_name}}_use_case),
) -> Response:
    """
    Delete a {{entityName}}.
    
    Args:
        id: The {{entityName}} ID
        use_case: The delete {{entityName}} use case (injected)
    
    Returns:
        Empty response with 204 status
    
    Raises:
        HTTPException: If {{entityName}} not found or deletion fails
    """
    try:
        command = Delete{{EntityName}}Command(id=id)
        await use_case.execute(command)
        return Response(status_code=status.HTTP_204_NO_CONTENT)
    except NotFoundError as e:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"{{EntityName}} with id {id} not found",
        )
    except Exception as e:
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to delete {{entityName}}: {str(e)}",
        )


# ============================================================================
# Flask Alternative Implementation
# ============================================================================

"""
{{entity_name}}_bp = Blueprint('{{entity_name}}', __name__, url_prefix='/api/v1/{{entity-name}}s')


@{{entity_name}}_bp.route('', methods=['POST'])
def create_{{entity_name}}():
    try:
        data = request.get_json()
        request_dto = Create{{EntityName}}Request(**data)
        command = Create{{EntityName}}Command(
            title=request_dto.title,
            description=request_dto.description,
        )
        
        use_case = get_create_{{entity_name}}_use_case()
        {{entity_name}} = use_case.execute(command)
        response = {{EntityName}}Response.from_domain({{entity_name}})
        
        return jsonify(response.dict()), 201
    except ValidationError as e:
        return jsonify({'error': str(e)}), 400
    except Exception as e:
        return jsonify({'error': f'Failed to create {{entityName}}: {str(e)}'}), 500


@{{entity_name}}_bp.route('/<id>', methods=['GET'])
def get_{{entity_name}}(id: str):
    try:
        query = Get{{EntityName}}Query(id=id)
        use_case = get_get_{{entity_name}}_use_case()
        {{entity_name}} = use_case.execute(query)
        response = {{EntityName}}Response.from_domain({{entity_name}})
        
        return jsonify(response.dict()), 200
    except NotFoundError as e:
        return jsonify({'error': f'{{EntityName}} with id {id} not found'}), 404
    except Exception as e:
        return jsonify({'error': f'Failed to retrieve {{entityName}}: {str(e)}'}), 500


@{{entity_name}}_bp.route('', methods=['GET'])
def list_{{entity_name}}s():
    try:
        page = request.args.get('page', 1, type=int)
        limit = request.args.get('limit', 10, type=int)
        query = List{{EntityName}}sQuery(page=page, limit=limit)
        
        use_case = get_list_{{entity_name}}s_use_case()
        {{entity_name}}s = use_case.execute(query)
        responses = [{{EntityName}}Response.from_domain({{entity_name}}) for {{entity_name}} in {{entity_name}}s]
        
        return jsonify([r.dict() for r in responses]), 200
    except Exception as e:
        return jsonify({'error': f'Failed to list {{entityName}}s: {str(e)}'}), 500


@{{entity_name}}_bp.route('/<id>', methods=['PUT'])
def update_{{entity_name}}(id: str):
    try:
        data = request.get_json()
        request_dto = Update{{EntityName}}Request(**data)
        command = Update{{EntityName}}Command(
            id=id,
            title=request_dto.title,
            description=request_dto.description,
        )
        
        use_case = get_update_{{entity_name}}_use_case()
        {{entity_name}} = use_case.execute(command)
        response = {{EntityName}}Response.from_domain({{entity_name}})
        
        return jsonify(response.dict()), 200
    except NotFoundError as e:
        return jsonify({'error': f'{{EntityName}} with id {id} not found'}), 404
    except ValidationError as e:
        return jsonify({'error': str(e)}), 400
    except Exception as e:
        return jsonify({'error': f'Failed to update {{entityName}}: {str(e)}'}), 500


@{{entity_name}}_bp.route('/<id>', methods=['DELETE'])
def delete_{{entity_name}}(id: str):
    try:
        command = Delete{{EntityName}}Command(id=id)
        use_case = get_delete_{{entity_name}}_use_case()
        use_case.execute(command)
        
        return '', 204
    except NotFoundError as e:
        return jsonify({'error': f'{{EntityName}} with id {id} not found'}), 404
    except Exception as e:
        return jsonify({'error': f'Failed to delete {{entityName}}: {str(e)}'}), 500
"""


# ============================================================================
# Error Classes (if not defined elsewhere)
# ============================================================================

class ValidationError(Exception):
    """Raised when validation fails."""
    pass


class NotFoundError(Exception):
    """Raised when a resource is not found."""
    pass
