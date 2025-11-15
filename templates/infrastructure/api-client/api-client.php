<?php

declare(strict_types=1);

namespace {{Namespace}}\Infrastructure\External;

use GuzzleHttp\Client;
use GuzzleHttp\Exception\GuzzleException;
use GuzzleHttp\Exception\RequestException;
use GuzzleHttp\HandlerStack;
use GuzzleHttp\Middleware;
use Psr\Http\Message\RequestInterface;
use Psr\Http\Message\ResponseInterface;

/**
 * HTTP client for {{ServiceName}} API.
 * Implements resilience patterns: retry logic, circuit breaker, timeout handling.
 */
final class {{ServiceName}}ApiClient
{
    private Client $client;
    private CircuitBreaker $circuitBreaker;
    private int $maxRetries;

    public function __construct(
        string $baseUrl,
        float $timeout = 5.0,
        int $maxRetries = 3,
        ?string $apiKey = null
    ) {
        $this->maxRetries = $maxRetries;
        $this->circuitBreaker = new CircuitBreaker(5, 30);
        $this->client = $this->createClient($baseUrl, $timeout, $apiKey);
    }

    /**
     * Create configured Guzzle client with retry middleware
     */
    private function createClient(string $baseUrl, float $timeout, ?string $apiKey): Client
    {
        $stack = HandlerStack::create();

        // Add retry middleware
        $stack->push(Middleware::retry(
            function (int $retries, RequestInterface $request, ?ResponseInterface $response, ?RequestException $exception) {
                // Don't retry if max retries reached
                if ($retries >= $this->maxRetries) {
                    return false;
                }

                // Retry on network errors
                if ($exception !== null) {
                    return true;
                }

                // Retry on 5xx errors
                if ($response && $response->getStatusCode() >= 500) {
                    return true;
                }

                return false;
            },
            function (int $retries) {
                // Exponential backoff
                return 1000 * (2 ** $retries);
            }
        ));

        $config = [
            'base_uri' => rtrim($baseUrl, '/') . '/',
            'timeout' => $timeout,
            'handler' => $stack,
            'headers' => [
                'Content-Type' => 'application/json',
                'Accept' => 'application/json',
            ],
        ];

        if ($apiKey !== null) {
            $config['headers']['Authorization'] = 'Bearer ' . $apiKey;
        }

        return new Client($config);
    }

    /**
     * Execute GET request
     *
     * @param string $path Request path
     * @param array<string, mixed> $query Query parameters
     * @return array<string, mixed> Response data
     * @throws ApiClientException
     */
    public function get(string $path, array $query = []): array
    {
        return $this->request('GET', $path, ['query' => $query]);
    }

    /**
     * Execute POST request
     *
     * @param string $path Request path
     * @param array<string, mixed> $data Request body
     * @return array<string, mixed> Response data
     * @throws ApiClientException
     */
    public function post(string $path, array $data): array
    {
        return $this->request('POST', $path, ['json' => $data]);
    }

    /**
     * Execute PUT request
     *
     * @param string $path Request path
     * @param array<string, mixed> $data Request body
     * @return array<string, mixed> Response data
     * @throws ApiClientException
     */
    public function put(string $path, array $data): array
    {
        return $this->request('PUT', $path, ['json' => $data]);
    }

    /**
     * Execute PATCH request
     *
     * @param string $path Request path
     * @param array<string, mixed> $data Request body
     * @return array<string, mixed> Response data
     * @throws ApiClientException
     */
    public function patch(string $path, array $data): array
    {
        return $this->request('PATCH', $path, ['json' => $data]);
    }

    /**
     * Execute DELETE request
     *
     * @param string $path Request path
     * @return array<string, mixed>|null Response data or null if no content
     * @throws ApiClientException
     */
    public function delete(string $path): ?array
    {
        return $this->request('DELETE', $path);
    }

    /**
     * Execute HTTP request with circuit breaker
     *
     * @param string $method HTTP method
     * @param string $path Request path
     * @param array<string, mixed> $options Request options
     * @return array<string, mixed>|null Response data
     * @throws ApiClientException
     */
    private function request(string $method, string $path, array $options = []): ?array
    {
        if ($this->circuitBreaker->isOpen()) {
            throw new CircuitBreakerOpenException('Circuit breaker is open');
        }

        try {
            $response = $this->client->request($method, $path, $options);
            $this->circuitBreaker->recordSuccess();

            $statusCode = $response->getStatusCode();
            if ($statusCode === 204) {
                return null;
            }

            $body = (string) $response->getBody();
            $data = json_decode($body, true);

            if (json_last_error() !== JSON_ERROR_NONE) {
                throw new ApiClientException(
                    'Failed to parse JSON response: ' . json_last_error_msg(),
                    $statusCode,
                    $body
                );
            }

            return $data;
        } catch (RequestException $e) {
            $this->circuitBreaker->recordFailure();

            $statusCode = $e->getResponse() ? $e->getResponse()->getStatusCode() : 0;
            $responseBody = $e->getResponse() ? (string) $e->getResponse()->getBody() : null;

            throw new ApiClientException(
                sprintf('HTTP error: %s', $e->getMessage()),
                $statusCode,
                $responseBody,
                $e
            );
        } catch (GuzzleException $e) {
            $this->circuitBreaker->recordFailure();

            throw new ApiClientException(
                sprintf('Request failed: %s', $e->getMessage()),
                0,
                null,
                $e
            );
        }
    }

    // Add domain-specific methods here
    // Example:
    // public function get{{Resource}}(string $id): array
    // {
    //     return $this->get("/{{resources}}/{$id}");
    // }
    //
    // public function create{{Resource}}(array $data): array
    // {
    //     return $this->post('/{{resources}}', $data);
    // }
    //
    // public function update{{Resource}}(string $id, array $data): array
    // {
    //     return $this->put("/{{resources}}/{$id}", $data);
    // }
    //
    // public function delete{{Resource}}(string $id): void
    // {
    //     $this->delete("/{{resources}}/{$id}");
    // }
}

/**
 * Circuit breaker implementation
 */
final class CircuitBreaker
{
    private int $failureCount = 0;
    private int $failureThreshold;
    private int $recoveryTimeout;
    private ?float $lastFailureTime = null;
    private bool $isOpen = false;

    public function __construct(int $failureThreshold, int $recoveryTimeout)
    {
        $this->failureThreshold = $failureThreshold;
        $this->recoveryTimeout = $recoveryTimeout;
    }

    public function isOpen(): bool
    {
        if (!$this->isOpen) {
            return false;
        }

        // Check if recovery timeout has passed
        if ($this->lastFailureTime !== null) {
            $elapsed = microtime(true) - $this->lastFailureTime;
            if ($elapsed >= $this->recoveryTimeout) {
                // Try half-open state
                $this->isOpen = false;
                $this->failureCount = 0;
                return false;
            }
        }

        return true;
    }

    public function recordSuccess(): void
    {
        $this->failureCount = 0;
        $this->isOpen = false;
        $this->lastFailureTime = null;
    }

    public function recordFailure(): void
    {
        $this->failureCount++;
        $this->lastFailureTime = microtime(true);

        if ($this->failureCount >= $this->failureThreshold) {
            $this->isOpen = true;
            error_log('Circuit breaker opened');
        }
    }
}

/**
 * Exception thrown when API client operations fail
 */
final class ApiClientException extends \RuntimeException
{
    private int $statusCode;
    private ?string $responseBody;

    public function __construct(
        string $message,
        int $statusCode = 0,
        ?string $responseBody = null,
        ?\Throwable $previous = null
    ) {
        parent::__construct($message, 0, $previous);
        $this->statusCode = $statusCode;
        $this->responseBody = $responseBody;
    }

    public function getStatusCode(): int
    {
        return $this->statusCode;
    }

    public function getResponseBody(): ?string
    {
        return $this->responseBody;
    }

    public function isNetworkError(): bool
    {
        return $this->statusCode === 0;
    }

    public function isClientError(): bool
    {
        return $this->statusCode >= 400 && $this->statusCode < 500;
    }

    public function isServerError(): bool
    {
        return $this->statusCode >= 500;
    }
}

/**
 * Exception thrown when circuit breaker is open
 */
final class CircuitBreakerOpenException extends \RuntimeException
{
}
