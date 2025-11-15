<?php

declare(strict_types=1);

namespace {{Namespace}}\Interfaces\Http\Controller;

use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Annotation\Route;
use Symfony\Component\Validator\Validator\ValidatorInterface;
use OpenApi\Attributes as OA;

use {{Namespace}}\Application\UseCase\Create{{EntityName}}UseCase;
use {{Namespace}}\Application\UseCase\Get{{EntityName}}UseCase;
use {{Namespace}}\Application\UseCase\Update{{EntityName}}UseCase;
use {{Namespace}}\Application\UseCase\Delete{{EntityName}}UseCase;
use {{Namespace}}\Application\UseCase\List{{EntityName}}sUseCase;
use {{Namespace}}\Application\Command\Create{{EntityName}}Command;
use {{Namespace}}\Application\Command\Update{{EntityName}}Command;
use {{Namespace}}\Application\Command\Delete{{EntityName}}Command;
use {{Namespace}}\Application\Query\Get{{EntityName}}Query;
use {{Namespace}}\Application\Query\List{{EntityName}}sQuery;
use {{Namespace}}\Interfaces\Http\DTO\Create{{EntityName}}Request;
use {{Namespace}}\Interfaces\Http\DTO\Update{{EntityName}}Request;
use {{Namespace}}\Interfaces\Http\DTO\{{EntityName}}Response;
use {{Namespace}}\Domain\Exception\ValidationException;
use {{Namespace}}\Domain\Exception\NotFoundException;

/**
 * REST Controller for {{EntityName}} operations.
 * 
 * This controller is a primary adapter in hexagonal architecture.
 * It handles HTTP requests/responses and delegates business logic to use cases.
 * 
 * Responsibilities:
 * - Route HTTP requests to appropriate handlers
 * - Validate incoming requests
 * - Invoke application layer use cases
 * - Map domain results to HTTP responses
 * - Handle errors and return appropriate status codes
 */
#[Route('/api/v1/{{entity-name}}s')]
#[OA\Tag(name: '{{EntityName}}')]
class {{EntityName}}Controller extends AbstractController
{
    public function __construct(
        private readonly Create{{EntityName}}UseCase $create{{EntityName}}UseCase,
        private readonly Get{{EntityName}}UseCase $get{{EntityName}}UseCase,
        private readonly Update{{EntityName}}UseCase $update{{EntityName}}UseCase,
        private readonly Delete{{EntityName}}UseCase $delete{{EntityName}}UseCase,
        private readonly List{{EntityName}}sUseCase $list{{EntityName}}sUseCase,
        private readonly ValidatorInterface $validator,
    ) {
    }

    /**
     * Create a new {{entityName}}.
     */
    #[Route('', methods: ['POST'])]
    #[OA\Post(
        path: '/api/v1/{{entity-name}}s',
        summary: 'Create a new {{entityName}}',
        description: 'Creates a new {{entityName}} with the provided data',
        requestBody: new OA\RequestBody(
            required: true,
            content: new OA\JsonContent(ref: '#/components/schemas/Create{{EntityName}}Request')
        ),
        tags: ['{{EntityName}}'],
        responses: [
            new OA\Response(
                response: 201,
                description: '{{EntityName}} created successfully',
                content: new OA\JsonContent(ref: '#/components/schemas/{{EntityName}}Response')
            ),
            new OA\Response(response: 400, description: 'Invalid request data'),
            new OA\Response(response: 500, description: 'Internal server error'),
        ]
    )]
    public function create(Request $request): JsonResponse
    {
        try {
            $data = json_decode($request->getContent(), true);
            $requestDto = Create{{EntityName}}Request::fromArray($data);
            
            // Validate request
            $errors = $this->validator->validate($requestDto);
            if (count($errors) > 0) {
                return $this->json(['errors' => (string) $errors], Response::HTTP_BAD_REQUEST);
            }
            
            $command = new Create{{EntityName}}Command(
                title: $requestDto->title,
                description: $requestDto->description,
                // Add other fields as needed
            );
            
            ${{entityName}} = $this->create{{EntityName}}UseCase->execute($command);
            $response = {{EntityName}}Response::fromDomain(${{entityName}});
            
            return $this->json($response, Response::HTTP_CREATED);
        } catch (ValidationException $e) {
            return $this->json(['error' => $e->getMessage()], Response::HTTP_BAD_REQUEST);
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to create {{entityName}}: ' . $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    /**
     * Get a {{entityName}} by ID.
     */
    #[Route('/{id}', methods: ['GET'])]
    #[OA\Get(
        path: '/api/v1/{{entity-name}}s/{id}',
        summary: 'Get {{entityName}} by ID',
        description: 'Retrieves a {{entityName}} by its unique identifier',
        tags: ['{{EntityName}}'],
        parameters: [
            new OA\Parameter(
                name: 'id',
                in: 'path',
                required: true,
                description: '{{EntityName}} ID',
                schema: new OA\Schema(type: 'string')
            ),
        ],
        responses: [
            new OA\Response(
                response: 200,
                description: '{{EntityName}} found',
                content: new OA\JsonContent(ref: '#/components/schemas/{{EntityName}}Response')
            ),
            new OA\Response(response: 404, description: '{{EntityName}} not found'),
            new OA\Response(response: 500, description: 'Internal server error'),
        ]
    )]
    public function get(string $id): JsonResponse
    {
        try {
            $query = new Get{{EntityName}}Query($id);
            ${{entityName}} = $this->get{{EntityName}}UseCase->execute($query);
            $response = {{EntityName}}Response::fromDomain(${{entityName}});
            
            return $this->json($response);
        } catch (NotFoundException $e) {
            return $this->json(
                ['error' => "{{EntityName}} with id {$id} not found"],
                Response::HTTP_NOT_FOUND
            );
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to retrieve {{entityName}}: ' . $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    /**
     * List all {{entityName}}s with optional pagination.
     */
    #[Route('', methods: ['GET'])]
    #[OA\Get(
        path: '/api/v1/{{entity-name}}s',
        summary: 'List all {{entityName}}s',
        description: 'Retrieves a paginated list of {{entityName}}s',
        tags: ['{{EntityName}}'],
        parameters: [
            new OA\Parameter(
                name: 'page',
                in: 'query',
                required: false,
                description: 'Page number',
                schema: new OA\Schema(type: 'integer', default: 1)
            ),
            new OA\Parameter(
                name: 'limit',
                in: 'query',
                required: false,
                description: 'Items per page',
                schema: new OA\Schema(type: 'integer', default: 10)
            ),
        ],
        responses: [
            new OA\Response(
                response: 200,
                description: '{{EntityName}}s retrieved successfully',
                content: new OA\JsonContent(
                    type: 'array',
                    items: new OA\Items(ref: '#/components/schemas/{{EntityName}}Response')
                )
            ),
            new OA\Response(response: 500, description: 'Internal server error'),
        ]
    )]
    public function list(Request $request): JsonResponse
    {
        try {
            $page = (int) $request->query->get('page', 1);
            $limit = (int) $request->query->get('limit', 10);
            
            $query = new List{{EntityName}}sQuery($page, $limit);
            ${{entityName}}s = $this->list{{EntityName}}sUseCase->execute($query);
            $responses = array_map(
                fn(${{entityName}}) => {{EntityName}}Response::fromDomain(${{entityName}}),
                ${{entityName}}s
            );
            
            return $this->json($responses);
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to list {{entityName}}s: ' . $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    /**
     * Update an existing {{entityName}}.
     */
    #[Route('/{id}', methods: ['PUT'])]
    #[OA\Put(
        path: '/api/v1/{{entity-name}}s/{id}',
        summary: 'Update {{entityName}}',
        description: 'Updates an existing {{entityName}} with the provided data',
        requestBody: new OA\RequestBody(
            required: true,
            content: new OA\JsonContent(ref: '#/components/schemas/Update{{EntityName}}Request')
        ),
        tags: ['{{EntityName}}'],
        parameters: [
            new OA\Parameter(
                name: 'id',
                in: 'path',
                required: true,
                description: '{{EntityName}} ID',
                schema: new OA\Schema(type: 'string')
            ),
        ],
        responses: [
            new OA\Response(
                response: 200,
                description: '{{EntityName}} updated successfully',
                content: new OA\JsonContent(ref: '#/components/schemas/{{EntityName}}Response')
            ),
            new OA\Response(response: 400, description: 'Invalid request data'),
            new OA\Response(response: 404, description: '{{EntityName}} not found'),
            new OA\Response(response: 500, description: 'Internal server error'),
        ]
    )]
    public function update(string $id, Request $request): JsonResponse
    {
        try {
            $data = json_decode($request->getContent(), true);
            $requestDto = Update{{EntityName}}Request::fromArray($data);
            
            // Validate request
            $errors = $this->validator->validate($requestDto);
            if (count($errors) > 0) {
                return $this->json(['errors' => (string) $errors], Response::HTTP_BAD_REQUEST);
            }
            
            $command = new Update{{EntityName}}Command(
                id: $id,
                title: $requestDto->title,
                description: $requestDto->description,
                // Add other fields as needed
            );
            
            ${{entityName}} = $this->update{{EntityName}}UseCase->execute($command);
            $response = {{EntityName}}Response::fromDomain(${{entityName}});
            
            return $this->json($response);
        } catch (NotFoundException $e) {
            return $this->json(
                ['error' => "{{EntityName}} with id {$id} not found"],
                Response::HTTP_NOT_FOUND
            );
        } catch (ValidationException $e) {
            return $this->json(['error' => $e->getMessage()], Response::HTTP_BAD_REQUEST);
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to update {{entityName}}: ' . $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    /**
     * Delete a {{entityName}}.
     */
    #[Route('/{id}', methods: ['DELETE'])]
    #[OA\Delete(
        path: '/api/v1/{{entity-name}}s/{id}',
        summary: 'Delete {{entityName}}',
        description: 'Deletes a {{entityName}} by its unique identifier',
        tags: ['{{EntityName}}'],
        parameters: [
            new OA\Parameter(
                name: 'id',
                in: 'path',
                required: true,
                description: '{{EntityName}} ID',
                schema: new OA\Schema(type: 'string')
            ),
        ],
        responses: [
            new OA\Response(response: 204, description: '{{EntityName}} deleted successfully'),
            new OA\Response(response: 404, description: '{{EntityName}} not found'),
            new OA\Response(response: 500, description: 'Internal server error'),
        ]
    )]
    public function delete(string $id): JsonResponse
    {
        try {
            $command = new Delete{{EntityName}}Command($id);
            $this->delete{{EntityName}}UseCase->execute($command);
            
            return $this->json(null, Response::HTTP_NO_CONTENT);
        } catch (NotFoundException $e) {
            return $this->json(
                ['error' => "{{EntityName}} with id {$id} not found"],
                Response::HTTP_NOT_FOUND
            );
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to delete {{entityName}}: ' . $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }
}
