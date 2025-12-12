package client

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"sync"
	"time"
)

// {{ServiceName}}ApiClient is an HTTP client for {{ServiceName}} API.
// Implements resilience patterns: retry logic, circuit breaker, timeout handling.
type {{ServiceName}}ApiClient struct {
	baseURL        string
	client         *http.Client
	apiKey         string
	maxRetries     int
	circuitBreaker *CircuitBreaker
}

// New{{ServiceName}}ApiClient creates a new API client instance
func New{{ServiceName}}ApiClient(
	baseURL string,
	timeout time.Duration,
	maxRetries int,
	apiKey string,
) *{{ServiceName}}ApiClient {
	return &{{ServiceName}}ApiClient{
		baseURL: strings.TrimSuffix(baseURL, "/"),
		client: &http.Client{
			Timeout: timeout,
		},
		apiKey:         apiKey,
		maxRetries:     maxRetries,
		circuitBreaker: NewCircuitBreaker(5, 30*time.Second),
	}
}

// Get executes a GET request
func (c *{{ServiceName}}ApiClient) Get(ctx context.Context, path string, result interface{}) error {
	return c.request(ctx, http.MethodGet, path, nil, result)
}

// Post executes a POST request
func (c *{{ServiceName}}ApiClient) Post(ctx context.Context, path string, body interface{}, result interface{}) error {
	return c.request(ctx, http.MethodPost, path, body, result)
}

// Put executes a PUT request
func (c *{{ServiceName}}ApiClient) Put(ctx context.Context, path string, body interface{}, result interface{}) error {
	return c.request(ctx, http.MethodPut, path, body, result)
}

// Patch executes a PATCH request
func (c *{{ServiceName}}ApiClient) Patch(ctx context.Context, path string, body interface{}, result interface{}) error {
	return c.request(ctx, http.MethodPatch, path, body, result)
}

// Delete executes a DELETE request
func (c *{{ServiceName}}ApiClient) Delete(ctx context.Context, path string, result interface{}) error {
	return c.request(ctx, http.MethodDelete, path, nil, result)
}

// request executes an HTTP request with resilience patterns
func (c *{{ServiceName}}ApiClient) request(
	ctx context.Context,
	method string,
	path string,
	body interface{},
	result interface{},
) error {
	// Check circuit breaker
	if err := c.circuitBreaker.Call(func() error {
		return c.executeWithRetry(ctx, method, path, body, result)
	}); err != nil {
		return err
	}

	return nil
}

// executeWithRetry executes request with retry logic
func (c *{{ServiceName}}ApiClient) executeWithRetry(
	ctx context.Context,
	method string,
	path string,
	body interface{},
	result interface{},
) error {
	var lastErr error

	for attempt := 0; attempt <= c.maxRetries; attempt++ {
		if attempt > 0 {
			// Exponential backoff
			backoff := time.Duration(attempt) * time.Second
			select {
			case <-time.After(backoff):
			case <-ctx.Done():
				return ctx.Err()
			}
		}

		err := c.executeRequest(ctx, method, path, body, result)
		if err == nil {
			return nil
		}

		lastErr = err

		// Don't retry on client errors (4xx)
		if apiErr, ok := err.(*ApiClientError); ok {
			if apiErr.IsClientError() {
				return err
			}
		}
	}

	return lastErr
}

// executeRequest executes a single HTTP request
func (c *{{ServiceName}}ApiClient) executeRequest(
	ctx context.Context,
	method string,
	path string,
	body interface{},
	result interface{},
) error {
	url := fmt.Sprintf("%s/%s", c.baseURL, strings.TrimPrefix(path, "/"))

	var bodyReader io.Reader
	if body != nil {
		jsonBody, err := json.Marshal(body)
		if err != nil {
			return &ApiClientError{
				Message:    fmt.Sprintf("failed to marshal request body: %v", err),
				StatusCode: 0,
			}
		}
		bodyReader = bytes.NewReader(jsonBody)
	}

	req, err := http.NewRequestWithContext(ctx, method, url, bodyReader)
	if err != nil {
		return &ApiClientError{
			Message:    fmt.Sprintf("failed to create request: %v", err),
			StatusCode: 0,
		}
	}

	// Set headers
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("Accept", "application/json")

	if c.apiKey != "" {
		req.Header.Set("Authorization", fmt.Sprintf("Bearer %s", c.apiKey))
	}

	// Execute request
	resp, err := c.client.Do(req)
	if err != nil {
		return &ApiClientError{
			Message:    fmt.Sprintf("request failed: %v", err),
			StatusCode: 0,
		}
	}
	defer resp.Body.Close()

	// Read response body
	respBody, err := io.ReadAll(resp.Body)
	if err != nil {
		return &ApiClientError{
			Message:    fmt.Sprintf("failed to read response: %v", err),
			StatusCode: resp.StatusCode,
		}
	}

	// Check status code
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return &ApiClientError{
			Message:      fmt.Sprintf("HTTP error: %s", resp.Status),
			StatusCode:   resp.StatusCode,
			ResponseBody: string(respBody),
		}
	}

	// Parse response
	if result != nil && len(respBody) > 0 {
		if err := json.Unmarshal(respBody, result); err != nil {
			return &ApiClientError{
				Message:    fmt.Sprintf("failed to parse response: %v", err),
				StatusCode: resp.StatusCode,
			}
		}
	}

	return nil
}

// Add domain-specific methods here
// Example:
// func (c *{{ServiceName}}ApiClient) Get{{Resource}}(ctx context.Context, id string) (*{{Resource}}Response, error) {
// 	var result {{Resource}}Response
// 	err := c.Get(ctx, fmt.Sprintf("/{{resources}}/%s", id), &result)
// 	if err != nil {
// 		return nil, err
// 	}
// 	return &result, nil
// }
//
// func (c *{{ServiceName}}ApiClient) Create{{Resource}}(ctx context.Context, data *Create{{Resource}}Request) (*{{Resource}}Response, error) {
// 	var result {{Resource}}Response
// 	err := c.Post(ctx, "/{{resources}}", data, &result)
// 	if err != nil {
// 		return nil, err
// 	}
// 	return &result, nil
// }
//
// func (c *{{ServiceName}}ApiClient) Update{{Resource}}(ctx context.Context, id string, data *Update{{Resource}}Request) (*{{Resource}}Response, error) {
// 	var result {{Resource}}Response
// 	err := c.Put(ctx, fmt.Sprintf("/{{resources}}/%s", id), data, &result)
// 	if err != nil {
// 		return nil, err
// 	}
// 	return &result, nil
// }
//
// func (c *{{ServiceName}}ApiClient) Delete{{Resource}}(ctx context.Context, id string) error {
// 	return c.Delete(ctx, fmt.Sprintf("/{{resources}}/%s", id), nil)
// }

// CircuitBreaker implements the circuit breaker pattern
type CircuitBreaker struct {
	mu               sync.RWMutex
	failureCount     int
	failureThreshold int
	recoveryTimeout  time.Duration
	lastFailureTime  time.Time
	state            CircuitBreakerState
}

// CircuitBreakerState represents the state of the circuit breaker
type CircuitBreakerState int

const (
	StateClosed CircuitBreakerState = iota
	StateOpen
	StateHalfOpen
)

// NewCircuitBreaker creates a new circuit breaker
func NewCircuitBreaker(failureThreshold int, recoveryTimeout time.Duration) *CircuitBreaker {
	return &CircuitBreaker{
		failureThreshold: failureThreshold,
		recoveryTimeout:  recoveryTimeout,
		state:            StateClosed,
	}
}

// Call executes a function with circuit breaker protection
func (cb *CircuitBreaker) Call(fn func() error) error {
	cb.mu.RLock()
	state := cb.state
	cb.mu.RUnlock()

	if state == StateOpen {
		cb.mu.Lock()
		// Check if recovery timeout has passed
		if time.Since(cb.lastFailureTime) >= cb.recoveryTimeout {
			cb.state = StateHalfOpen
			cb.mu.Unlock()
		} else {
			cb.mu.Unlock()
			return &CircuitBreakerOpenError{}
		}
	}

	err := fn()

	cb.mu.Lock()
	defer cb.mu.Unlock()

	if err != nil {
		cb.recordFailure()
		return err
	}

	cb.recordSuccess()
	return nil
}

func (cb *CircuitBreaker) recordSuccess() {
	cb.failureCount = 0
	cb.state = StateClosed
}

func (cb *CircuitBreaker) recordFailure() {
	cb.failureCount++
	cb.lastFailureTime = time.Now()

	if cb.failureCount >= cb.failureThreshold {
		cb.state = StateOpen
		fmt.Println("Circuit breaker opened")
	}
}

// ApiClientError represents an API client error
type ApiClientError struct {
	Message      string
	StatusCode   int
	ResponseBody string
}

func (e *ApiClientError) Error() string {
	return e.Message
}

func (e *ApiClientError) IsNetworkError() bool {
	return e.StatusCode == 0
}

func (e *ApiClientError) IsClientError() bool {
	return e.StatusCode >= 400 && e.StatusCode < 500
}

func (e *ApiClientError) IsServerError() bool {
	return e.StatusCode >= 500
}

// CircuitBreakerOpenError is returned when the circuit breaker is open
type CircuitBreakerOpenError struct{}

func (e *CircuitBreakerOpenError) Error() string {
	return "circuit breaker is open"
}
