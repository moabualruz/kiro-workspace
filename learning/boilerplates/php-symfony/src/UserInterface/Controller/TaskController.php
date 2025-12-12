<?php

declare(strict_types=1);

namespace App\UserInterface\Controller;

use App\Application\DTO\CreateTaskRequest;
use App\Application\UseCase\CompleteTaskUseCase;
use App\Application\UseCase\CreateTaskUseCase;
use App\Application\UseCase\DeleteTaskUseCase;
use App\Application\UseCase\GetTaskUseCase;
use App\Application\UseCase\ListTasksUseCase;
use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\HttpFoundation\JsonResponse;
use Symfony\Component\HttpFoundation\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\Routing\Attribute\Route;

/**
 * REST controller for Task management.
 * Handles HTTP requests and delegates to use cases.
 */
#[Route('/api/tasks', name: 'api_tasks_')]
final class TaskController extends AbstractController
{
    #[Route('', name: 'list', methods: ['GET'])]
    public function list(ListTasksUseCase $useCase): JsonResponse
    {
        try {
            $tasks = $useCase->execute();
            return $this->json($tasks);
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to retrieve tasks', 'message' => $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    #[Route('/{id}', name: 'get', methods: ['GET'])]
    public function get(string $id, GetTaskUseCase $useCase): JsonResponse
    {
        try {
            $task = $useCase->execute($id);

            if ($task === null) {
                return $this->json(
                    ['error' => 'Task not found'],
                    Response::HTTP_NOT_FOUND
                );
            }

            return $this->json($task);
        } catch (\InvalidArgumentException $e) {
            return $this->json(
                ['error' => 'Invalid task ID', 'message' => $e->getMessage()],
                Response::HTTP_BAD_REQUEST
            );
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to retrieve task', 'message' => $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    #[Route('', name: 'create', methods: ['POST'])]
    public function create(Request $request, CreateTaskUseCase $useCase): JsonResponse
    {
        try {
            $data = json_decode($request->getContent(), true, 512, JSON_THROW_ON_ERROR);

            if (!isset($data['title'])) {
                return $this->json(
                    ['error' => 'Missing required field: title'],
                    Response::HTTP_BAD_REQUEST
                );
            }

            $dto = new CreateTaskRequest(
                $data['title'],
                $data['description'] ?? null
            );

            $task = $useCase->execute($dto);

            return $this->json($task, Response::HTTP_CREATED);
        } catch (\JsonException $e) {
            return $this->json(
                ['error' => 'Invalid JSON', 'message' => $e->getMessage()],
                Response::HTTP_BAD_REQUEST
            );
        } catch (\InvalidArgumentException $e) {
            return $this->json(
                ['error' => 'Validation failed', 'message' => $e->getMessage()],
                Response::HTTP_BAD_REQUEST
            );
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to create task', 'message' => $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    #[Route('/{id}/complete', name: 'complete', methods: ['PATCH'])]
    public function complete(string $id, CompleteTaskUseCase $useCase): JsonResponse
    {
        try {
            $task = $useCase->execute($id);

            if ($task === null) {
                return $this->json(
                    ['error' => 'Task not found'],
                    Response::HTTP_NOT_FOUND
                );
            }

            return $this->json($task);
        } catch (\DomainException $e) {
            return $this->json(
                ['error' => 'Cannot complete task', 'message' => $e->getMessage()],
                Response::HTTP_CONFLICT
            );
        } catch (\InvalidArgumentException $e) {
            return $this->json(
                ['error' => 'Invalid task ID', 'message' => $e->getMessage()],
                Response::HTTP_BAD_REQUEST
            );
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to complete task', 'message' => $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }

    #[Route('/{id}', name: 'delete', methods: ['DELETE'])]
    public function delete(string $id, DeleteTaskUseCase $useCase): JsonResponse
    {
        try {
            $deleted = $useCase->execute($id);

            if (!$deleted) {
                return $this->json(
                    ['error' => 'Task not found'],
                    Response::HTTP_NOT_FOUND
                );
            }

            return $this->json(null, Response::HTTP_NO_CONTENT);
        } catch (\InvalidArgumentException $e) {
            return $this->json(
                ['error' => 'Invalid task ID', 'message' => $e->getMessage()],
                Response::HTTP_BAD_REQUEST
            );
        } catch (\Exception $e) {
            return $this->json(
                ['error' => 'Failed to delete task', 'message' => $e->getMessage()],
                Response::HTTP_INTERNAL_SERVER_ERROR
            );
        }
    }
}
