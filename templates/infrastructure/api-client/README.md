# API Client Templates

## Overview

API client templates provide HTTP clients for integrating with external services. They implement resilience patterns including retry logic, circuit breakers, and timeout handling to ensure robust communication with external APIs.

## API Client Pattern

An API client in hexagonal architecture has the following characteristics:

- **Adapter**: Implements integration with external services
- **Resilience**: Includes retry logic, circuit breakers, and timeout handling
- **Error Handling**: Wraps HTTP errors in domain-appropriate exceptions
- **Authentication**: Supports various authentication mechanisms (API keys, OAuth, JWT)
- **Type Safety**: Provides strongly-typed request/response models
- **Infrastructure Layer**: Lives in the infrastructure layer, not domain

## Template Structure

Each API client template includes:

1. **HTTP Client Configuration**: Setup with timeout, headers, and authentication
2. **Request/Response Mapping**: Serialization and deserialization of JSON
3. **Error Handling**: Catching and wrapping HTTP errors
4. **Retry Logic**: Exponential backoff for transient failures
5. **Circuit Breaker Pattern**: Prevents cascading failures
6. **Timeout Handling**: Configurable request timeouts

## Available Templates

- `api-client.ts` - TypeScript with Axios (NestJS compatible)
- `api-client.py` - Python with httpx (async)
- `api-client.kt` - Kotlin with OkHttp and Resilience4j
- `api-client.rs` - Rust with reqwest
- `api-client.go` - Go with net/http
- `api-client.php` - PHP with Guzzle
- `api-client.java` - Java with OkHttp and Resilience4j
- `api-client.dart` - Dart with http package

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{ServiceName}}` - The name of the external service (e.g., `Payment`, `Notification`, `User`)
- `{{serviceName}}` - Camel case version (e.g., `payment`, `notification`, `user`)
- `{{Resource}}` - Resource name for domain-specific methods (e.g., `Invoice`, `Order`)
- `{{resources}}` - Plural resource name for endpoints (e.g., `invoices`, `orders`)
- `{{package}}` / `{{Namespace}}` / `{{module}}` - Package/namespace/module name

## Usage Instructions

### 1. Choose the Template

Select the template for your target language:

```bash
# For TypeScript
cp templates/infrastructure/api-client/api-client.ts \
   src/infrastructure/external/payment-api-client.ts

# For Python
cp templates/infrastructure/api-client/api-client.py \
   src/infrastructure/external/payment_api_client.py

# For Kotlin
cp templates/infrastructure/api-client/api-client.kt \
   src/main/kotlin/infrastructure/external/PaymentApiClient.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific service details:

**Example for a Payment service:**

- `{{ServiceName}}` → `Payment`
- `{{serviceName}}` → `payment`
- `{{Resource}}` → `Invoice`
- `{{resources}}` → `invoices`
- `{{package}}` → `com.example.myapp`

### 3. Add Domain-Specific Methods

Implement service-specific API methods:

```typescript
// TypeScript example
export class PaymentApiClient {
  // ... base methods ...
  
  async getInvoice(id: string): Promise<InvoiceResponse> {
    return this.get<InvoiceResponse>(`/invoices/${id}`);
  }
  
  async createInvoice(data: CreateInvoiceRequest): Promise<InvoiceResponse> {
    return this.post<InvoiceResponse>(`/invoices`, data);
  }
  
  async processPayment(invoiceId: string, data: PaymentRequest): Promise<PaymentResponse> {
    return this.post<PaymentResponse>(`/invoices/${invoiceId}/payments`, data);
  }
}
```

### 4. Configure Client

Configure the client with base URL, timeout, and authentication:

```python
# Python example
payment_client = PaymentApiClient(
    base_url="https://api.payment-service.com",
    timeout=5.0,
    max_retries=3,
    api_key=os.getenv("PAYMENT_API_KEY")
)

# Use the client
async with payment_client:
    invoice = await payment_client.get_invoice("inv_123")
    print(f"Invoice total: {invoice['total']}")
```

### 5. Register in Dependency Injection

Register the client in your DI container:

```typescript
// NestJS example
@Module({
  providers: [
    {
      provide: 'PaymentApiClient',
      useFactory: (configService: ConfigService) => {
        return new PaymentApiClient(
          configService.get('PAYMENT_API_URL'),
          5000,
          3,
          configService.get('PAYMENT_API_KEY'),
        );
      },
      inject: [ConfigService],
    },
  ],
  exports: ['PaymentApiClient'],
})
export class ExternalServicesModule {}
```

## Best Practices

### 1. Use Resilience Patterns

Always implement retry logic and circuit breakers:

```kotlin
// ✅ Good: Resilience patterns included
class PaymentApiClient(
    baseUrl: String,
    timeout: Duration = Duration.ofSeconds(5),
    maxRetries: Int = 3,
    apiKey: String? = null
) {
    private val circuitBreaker = createCircuitBreaker()
    private val retry = createRetry(maxRetries)
    
    fun getInvoice(id: String): InvoiceResponse {
        return executeRequest(request) // Uses circuit breaker and retry
    }
}

// ❌ Bad: No resilience patterns
class PaymentApiClient(baseUrl: String) {
    fun getInvoice(id: String): InvoiceResponse {
        return httpClient.get("$baseUrl/invoices/$id") // ❌ No retry or circuit breaker
    }
}
```

### 2. Handle Errors Appropriately

Wrap HTTP errors in domain-appropriate exceptions:

```rust
// ✅ Good: Wrapping HTTP errors
async fn get_invoice(&self, id: &str) -> Result<InvoiceResponse, ApiClientError> {
    match self.get(&format!("/invoices/{}", id)).await {
        Ok(response) => Ok(response),
        Err(e) => Err(ApiClientError::HttpError {
            status_code: e.status_code,
            body: e.body,
        }),
    }
}

// ❌ Bad: Letting HTTP errors propagate
async fn get_invoice(&self, id: &str) -> Result<InvoiceResponse, reqwest::Error> {
    self.client.get(&format!("/invoices/{}", id))
        .send()
        .await? // ❌ reqwest::Error leaks to domain
        .json()
        .await
}
```

### 3. Use Timeouts

Always configure request timeouts:

```go
// ✅ Good: Timeout configured
client := NewPaymentApiClient(
    "https://api.payment-service.com",
    5*time.Second, // ✅ Timeout set
    3,
    apiKey,
)

// ❌ Bad: No timeout
client := &http.Client{} // ❌ No timeout, can hang indefinitely
```

### 4. Implement Authentication Properly

Support various authentication mechanisms:

```php
// ✅ Good: Authentication in headers
private function createClient(string $baseUrl, ?string $apiKey): Client
{
    $config = [
        'base_uri' => $baseUrl,
        'headers' => [
            'Content-Type' => 'application/json',
        ],
    ];
    
    if ($apiKey !== null) {
        $config['headers']['Authorization'] = 'Bearer ' . $apiKey;
    }
    
    return new Client($config);
}

// ❌ Bad: API key in URL
$url = $baseUrl . '/invoices?api_key=' . $apiKey; // ❌ Insecure
```

### 5. Log Appropriately

Log requests and responses for debugging:

```dart
// ✅ Good: Logging with sensitive data redacted
Future<Map<String, dynamic>> _executeRequest(
  String method,
  Uri uri, {
  Map<String, dynamic>? body,
}) async {
  print('API Request: $method $uri');
  
  final response = await _httpClient.post(uri, body: jsonEncode(body));
  
  print('API Response: ${response.statusCode}');
  // ❌ Don't log: response.body (may contain sensitive data)
  
  return jsonDecode(response.body);
}

// ❌ Bad: Logging sensitive data
print('API Key: $apiKey'); // ❌ Never log credentials
print('Response: ${response.body}'); // ❌ May contain PII
```

## Resilience Patterns

### Retry Logic

Retry transient failures with exponential backoff:

```typescript
// Retry configuration
const maxRetries = 3;
let attempt = 0;

while (attempt <= maxRetries) {
  try {
    return await executeRequest();
  } catch (error) {
    if (attempt < maxRetries && isRetryable(error)) {
      const delay = 100 * Math.pow(2, attempt); // Exponential backoff
      await sleep(delay);
      attempt++;
    } else {
      throw error;
    }
  }
}
```

### Circuit Breaker

Prevent cascading failures:

```python
class CircuitBreaker:
    def __init__(self, failure_threshold: int, recovery_timeout: float):
        self._failure_count = 0
        self._failure_threshold = failure_threshold
        self._recovery_timeout = recovery_timeout
        self._circuit_open = False
        self._circuit_open_time: Optional[float] = None
    
    def is_open(self) -> bool:
        if not self._circuit_open:
            return False
        
        # Check if recovery timeout has passed
        if self._circuit_open_time is not None:
            elapsed = time.time() - self._circuit_open_time
            if elapsed >= self._recovery_timeout:
                return False  # Try half-open state
        
        return True
    
    def record_success(self) -> None:
        self._failure_count = 0
        self._circuit_open = False
    
    def record_failure(self) -> None:
        self._failure_count += 1
        if self._failure_count >= self._failure_threshold:
            self._circuit_open = True
            self._circuit_open_time = time.time()
```

### Timeout Handling

Configure appropriate timeouts:

```kotlin
private fun createHttpClient(timeout: Duration): OkHttpClient {
    return OkHttpClient.Builder()
        .connectTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
        .readTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
        .writeTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
        .build()
}
```

## Authentication Strategies

### API Key

```typescript
// Add API key to headers
const headers = {
  'Authorization': `Bearer ${apiKey}`,
  'Content-Type': 'application/json',
};
```

### OAuth 2.0

```python
# OAuth token refresh
async def _get_access_token(self) -> str:
    if self._token_expires_at and time.time() < self._token_expires_at:
        return self._access_token
    
    # Refresh token
    response = await self._client.post(
        '/oauth/token',
        json={
            'grant_type': 'client_credentials',
            'client_id': self._client_id,
            'client_secret': self._client_secret,
        }
    )
    
    data = response.json()
    self._access_token = data['access_token']
    self._token_expires_at = time.time() + data['expires_in']
    
    return self._access_token
```

### JWT

```rust
// Add JWT to headers
let token = self.get_jwt_token()?;
request = request.header("Authorization", format!("Bearer {}", token));
```

## Testing API Clients

### Unit Tests with Mocking

```typescript
describe('PaymentApiClient', () => {
  let client: PaymentApiClient;
  let mockAxios: jest.Mocked<AxiosInstance>;
  
  beforeEach(() => {
    mockAxios = {
      get: jest.fn(),
      post: jest.fn(),
    } as any;
    
    client = new PaymentApiClient('https://api.example.com', 5000, 3);
    (client as any).client = mockAxios;
  });
  
  it('should get invoice by id', async () => {
    const mockInvoice = { id: '123', total: 100 };
    mockAxios.get.mockResolvedValue({ data: mockInvoice });
    
    const result = await client.getInvoice('123');
    
    expect(result).toEqual(mockInvoice);
    expect(mockAxios.get).toHaveBeenCalledWith('/invoices/123');
  });
  
  it('should retry on network error', async () => {
    mockAxios.get
      .mockRejectedValueOnce(new Error('Network error'))
      .mockRejectedValueOnce(new Error('Network error'))
      .mockResolvedValue({ data: { id: '123' } });
    
    const result = await client.getInvoice('123');
    
    expect(mockAxios.get).toHaveBeenCalledTimes(3);
    expect(result).toEqual({ id: '123' });
  });
});
```

### Integration Tests

```python
@pytest.mark.integration
async def test_payment_api_client_integration():
    """Test PaymentApiClient with real API (or test server)."""
    client = PaymentApiClient(
        base_url="http://localhost:8080",
        timeout=5.0,
        max_retries=3,
    )
    
    async with client:
        # Create invoice
        invoice = await client.create_invoice({
            'amount': 100.00,
            'currency': 'USD',
        })
        
        assert invoice['id'] is not None
        assert invoice['amount'] == 100.00
        
        # Get invoice
        retrieved = await client.get_invoice(invoice['id'])
        assert retrieved['id'] == invoice['id']
```

## Common Mistakes

### 1. No Error Handling

❌ **Bad**: Letting errors propagate

```go
func (c *PaymentApiClient) GetInvoice(ctx context.Context, id string) (*Invoice, error) {
    resp, err := c.client.Get(fmt.Sprintf("%s/invoices/%s", c.baseURL, id))
    // ❌ No error handling
    defer resp.Body.Close()
    
    var invoice Invoice
    json.NewDecoder(resp.Body).Decode(&invoice)
    return &invoice, nil
}
```

✅ **Good**: Proper error handling

```go
func (c *PaymentApiClient) GetInvoice(ctx context.Context, id string) (*Invoice, error) {
    resp, err := c.client.Get(fmt.Sprintf("%s/invoices/%s", c.baseURL, id))
    if err != nil {
        return nil, &ApiClientError{Message: fmt.Sprintf("request failed: %v", err)}
    }
    defer resp.Body.Close()
    
    if resp.StatusCode != http.StatusOK {
        body, _ := io.ReadAll(resp.Body)
        return nil, &ApiClientError{
            Message: fmt.Sprintf("HTTP error: %d", resp.StatusCode),
            StatusCode: resp.StatusCode,
            ResponseBody: string(body),
        }
    }
    
    var invoice Invoice
    if err := json.NewDecoder(resp.Body).Decode(&invoice); err != nil {
        return nil, &ApiClientError{Message: fmt.Sprintf("failed to decode response: %v", err)}
    }
    
    return &invoice, nil
}
```

### 2. No Timeout

❌ **Bad**: No timeout configured

```php
$client = new Client([
    'base_uri' => $baseUrl,
    // ❌ No timeout
]);
```

✅ **Good**: Timeout configured

```php
$client = new Client([
    'base_uri' => $baseUrl,
    'timeout' => 5.0, // ✅ 5 second timeout
]);
```

### 3. Hardcoded URLs

❌ **Bad**: Hardcoded base URL

```dart
class PaymentApiClient {
  final String baseUrl = 'https://api.payment-service.com'; // ❌ Hardcoded
}
```

✅ **Good**: Configurable base URL

```dart
class PaymentApiClient {
  final String baseUrl;
  
  PaymentApiClient({required this.baseUrl}); // ✅ Injected
}
```

### 4. Logging Sensitive Data

❌ **Bad**: Logging credentials

```kotlin
println("API Key: $apiKey") // ❌ Never log credentials
println("Response: ${response.body}") // ❌ May contain PII
```

✅ **Good**: Redacting sensitive data

```kotlin
println("API Request: $method $url")
println("API Response: ${response.code}") // ✅ Only log status code
```

## Further Reading

- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [Resilience Patterns](https://martinfowler.com/articles/microservice-trade-offs.html)
- [Circuit Breaker Pattern](https://martinfowler.com/bliki/CircuitBreaker.html)
- [API Security Best Practices](../../best-practices/security/authentication-authorization.md)
- [Testing Strategy](../../best-practices/testing/testing-strategy.md)

