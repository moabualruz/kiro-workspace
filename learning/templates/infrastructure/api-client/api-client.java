package {{package}}.infrastructure.external;

import com.fasterxml.jackson.databind.ObjectMapper;
import io.github.resilience4j.circuitbreaker.CircuitBreaker;
import io.github.resilience4j.circuitbreaker.CircuitBreakerConfig;
import io.github.resilience4j.retry.Retry;
import io.github.resilience4j.retry.RetryConfig;
import okhttp3.*;
import org.springframework.stereotype.Component;

import java.io.IOException;
import java.time.Duration;
import java.util.concurrent.TimeUnit;

/**
 * HTTP client for {{ServiceName}} API.
 * Implements resilience patterns: retry logic, circuit breaker, timeout handling.
 */
@Component
public class {{ServiceName}}ApiClient {
    
    private static final MediaType JSON = MediaType.get("application/json; charset=utf-8");
    
    private final String baseUrl;
    private final OkHttpClient httpClient;
    private final ObjectMapper objectMapper;
    private final CircuitBreaker circuitBreaker;
    private final Retry retry;
    
    public {{ServiceName}}ApiClient(
            String baseUrl,
            Duration timeout,
            int maxRetries,
            String apiKey
    ) {
        this.baseUrl = baseUrl.endsWith("/") ? baseUrl.substring(0, baseUrl.length() - 1) : baseUrl;
        this.objectMapper = new ObjectMapper();
        this.httpClient = createHttpClient(timeout, apiKey);
        this.circuitBreaker = createCircuitBreaker();
        this.retry = createRetry(maxRetries);
    }
    
    /**
     * Create configured OkHttp client
     */
    private OkHttpClient createHttpClient(Duration timeout, String apiKey) {
        OkHttpClient.Builder builder = new OkHttpClient.Builder()
                .connectTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
                .readTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
                .writeTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS);
        
        // Add authentication interceptor
        if (apiKey != null && !apiKey.isEmpty()) {
            builder.addInterceptor(chain -> {
                Request original = chain.request();
                Request request = original.newBuilder()
                        .header("Authorization", "Bearer " + apiKey)
                        .header("Content-Type", "application/json")
                        .header("Accept", "application/json")
                        .build();
                return chain.proceed(request);
            });
        }
        
        return builder.build();
    }
    
    /**
     * Create circuit breaker for fault tolerance
     */
    private CircuitBreaker createCircuitBreaker() {
        CircuitBreakerConfig config = CircuitBreakerConfig.custom()
                .failureRateThreshold(50.0f)
                .waitDurationInOpenState(Duration.ofSeconds(30))
                .slidingWindowSize(10)
                .build();
        
        CircuitBreaker breaker = CircuitBreaker.of("{{serviceName}}Api", config);
        
        breaker.getEventPublisher().onStateTransition(event -> {
            System.out.println("Circuit breaker state transition: " + event.getStateTransition());
        });
        
        return breaker;
    }
    
    /**
     * Create retry configuration
     */
    private Retry createRetry(int maxRetries) {
        RetryConfig config = RetryConfig.custom()
                .maxAttempts(maxRetries)
                .waitDuration(Duration.ofSeconds(1))
                .retryOnException(e -> 
                    e instanceof IOException ||
                    (e instanceof ApiClientException && ((ApiClientException) e).isServerError())
                )
                .build();
        
        return Retry.of("{{serviceName}}ApiRetry", config);
    }
    
    /**
     * Execute GET request
     */
    public <T> T get(String path, Class<T> responseType) throws ApiClientException {
        Request request = new Request.Builder()
                .url(buildUrl(path))
                .get()
                .build();
        
        return executeRequest(request, responseType);
    }
    
    /**
     * Execute POST request
     */
    public <T, D> T post(String path, D data, Class<T> responseType) throws ApiClientException {
        try {
            String json = objectMapper.writeValueAsString(data);
            RequestBody body = RequestBody.create(json, JSON);
            
            Request request = new Request.Builder()
                    .url(buildUrl(path))
                    .post(body)
                    .build();
            
            return executeRequest(request, responseType);
        } catch (IOException e) {
            throw new ApiClientException("Failed to serialize request body", 0, null, e);
        }
    }
    
    /**
     * Execute PUT request
     */
    public <T, D> T put(String path, D data, Class<T> responseType) throws ApiClientException {
        try {
            String json = objectMapper.writeValueAsString(data);
            RequestBody body = RequestBody.create(json, JSON);
            
            Request request = new Request.Builder()
                    .url(buildUrl(path))
                    .put(body)
                    .build();
            
            return executeRequest(request, responseType);
        } catch (IOException e) {
            throw new ApiClientException("Failed to serialize request body", 0, null, e);
        }
    }
    
    /**
     * Execute PATCH request
     */
    public <T, D> T patch(String path, D data, Class<T> responseType) throws ApiClientException {
        try {
            String json = objectMapper.writeValueAsString(data);
            RequestBody body = RequestBody.create(json, JSON);
            
            Request request = new Request.Builder()
                    .url(buildUrl(path))
                    .patch(body)
                    .build();
            
            return executeRequest(request, responseType);
        } catch (IOException e) {
            throw new ApiClientException("Failed to serialize request body", 0, null, e);
        }
    }
    
    /**
     * Execute DELETE request
     */
    public <T> T delete(String path, Class<T> responseType) throws ApiClientException {
        Request request = new Request.Builder()
                .url(buildUrl(path))
                .delete()
                .build();
        
        return executeRequest(request, responseType);
    }
    
    /**
     * Execute HTTP request with resilience patterns
     */
    private <T> T executeRequest(Request request, Class<T> responseType) throws ApiClientException {
        try {
            return CircuitBreaker.decorateSupplier(circuitBreaker,
                    () -> Retry.decorateSupplier(retry, () -> {
                        try (Response response = httpClient.newCall(request).execute()) {
                            if (!response.isSuccessful()) {
                                String body = response.body() != null ? response.body().string() : "";
                                throw new ApiClientException(
                                        "HTTP error: " + response.code() + " - " + response.message(),
                                        response.code(),
                                        body
                                );
                            }
                            
                            if (responseType == Void.class) {
                                return null;
                            }
                            
                            String body = response.body() != null ? response.body().string() : "{}";
                            return objectMapper.readValue(body, responseType);
                        } catch (IOException e) {
                            throw new ApiClientException("Request failed: " + e.getMessage(), 0, null, e);
                        }
                    }).get()
            ).get();
        } catch (ApiClientException e) {
            throw e;
        } catch (Exception e) {
            throw new ApiClientException("Request failed: " + e.getMessage(), 0, null, e);
        }
    }
    
    /**
     * Build full URL from path
     */
    private String buildUrl(String path) {
        String cleanPath = path.startsWith("/") ? path.substring(1) : path;
        return baseUrl + "/" + cleanPath;
    }
    
    // Add domain-specific methods here
    // Example:
    // public {{Resource}}Response get{{Resource}}(String id) throws ApiClientException {
    //     return get("/{{resources}}/" + id, {{Resource}}Response.class);
    // }
    //
    // public {{Resource}}Response create{{Resource}}(Create{{Resource}}Request data) throws ApiClientException {
    //     return post("/{{resources}}", data, {{Resource}}Response.class);
    // }
    //
    // public {{Resource}}Response update{{Resource}}(String id, Update{{Resource}}Request data) throws ApiClientException {
    //     return put("/{{resources}}/" + id, data, {{Resource}}Response.class);
    // }
    //
    // public void delete{{Resource}}(String id) throws ApiClientException {
    //     delete("/{{resources}}/" + id, Void.class);
    // }
}

/**
 * Exception thrown when API client operations fail
 */
class ApiClientException extends Exception {
    private final int statusCode;
    private final String responseBody;
    
    public ApiClientException(String message, int statusCode, String responseBody) {
        super(message);
        this.statusCode = statusCode;
        this.responseBody = responseBody;
    }
    
    public ApiClientException(String message, int statusCode, String responseBody, Throwable cause) {
        super(message, cause);
        this.statusCode = statusCode;
        this.responseBody = responseBody;
    }
    
    public int getStatusCode() {
        return statusCode;
    }
    
    public String getResponseBody() {
        return responseBody;
    }
    
    public boolean isNetworkError() {
        return statusCode == 0;
    }
    
    public boolean isClientError() {
        return statusCode >= 400 && statusCode < 500;
    }
    
    public boolean isServerError() {
        return statusCode >= 500;
    }
}
