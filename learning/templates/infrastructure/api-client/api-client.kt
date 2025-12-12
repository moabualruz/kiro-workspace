package {{package}}.infrastructure.external

import io.github.resilience4j.circuitbreaker.CircuitBreaker
import io.github.resilience4j.circuitbreaker.CircuitBreakerConfig
import io.github.resilience4j.retry.Retry
import io.github.resilience4j.retry.RetryConfig
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.Response
import org.springframework.stereotype.Component
import java.time.Duration
import java.util.concurrent.TimeUnit
import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.module.kotlin.jacksonObjectMapper

/**
 * HTTP client for {{ServiceName}} API.
 * Implements resilience patterns: retry logic, circuit breaker, timeout handling.
 */
@Component
class {{ServiceName}}ApiClient(
    private val baseUrl: String,
    private val timeout: Duration = Duration.ofSeconds(5),
    private val maxRetries: Int = 3,
    private val apiKey: String? = null
) {
    private val objectMapper: ObjectMapper = jacksonObjectMapper()
    private val httpClient: OkHttpClient = createHttpClient()
    private val circuitBreaker: CircuitBreaker = createCircuitBreaker()
    private val retry: Retry = createRetry()

    /**
     * Create configured OkHttp client
     */
    private fun createHttpClient(): OkHttpClient {
        return OkHttpClient.Builder()
            .connectTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
            .readTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
            .writeTimeout(timeout.toMillis(), TimeUnit.MILLISECONDS)
            .addInterceptor { chain ->
                val original = chain.request()
                val requestBuilder = original.newBuilder()
                    .header("Content-Type", "application/json")
                    .header("Accept", "application/json")
                
                // Add authentication if API key is provided
                apiKey?.let {
                    requestBuilder.header("Authorization", "Bearer $it")
                }
                
                val request = requestBuilder.build()
                chain.proceed(request)
            }
            .build()
    }

    /**
     * Create circuit breaker for fault tolerance
     */
    private fun createCircuitBreaker(): CircuitBreaker {
        val config = CircuitBreakerConfig.custom()
            .failureRateThreshold(50.0f)
            .waitDurationInOpenState(Duration.ofSeconds(30))
            .slidingWindowSize(10)
            .build()
        
        return CircuitBreaker.of("{{serviceName}}Api", config).apply {
            eventPublisher.onStateTransition { event ->
                println("Circuit breaker state transition: ${event.stateTransition}")
            }
        }
    }

    /**
     * Create retry configuration
     */
    private fun createRetry(): Retry {
        val config = RetryConfig.custom<Response>()
            .maxAttempts(maxRetries)
            .waitDuration(Duration.ofSeconds(1))
            .retryOnException { e ->
                e is java.net.SocketTimeoutException ||
                e is java.net.ConnectException ||
                e is java.io.IOException
            }
            .retryOnResult { response ->
                response.code >= 500
            }
            .build()
        
        return Retry.of("{{serviceName}}ApiRetry", config)
    }

    /**
     * Execute GET request
     */
    inline fun <reified T> get(path: String, queryParams: Map<String, String> = emptyMap()): T {
        val url = buildUrl(path, queryParams)
        val request = Request.Builder()
            .url(url)
            .get()
            .build()
        
        return executeRequest(request)
    }

    /**
     * Execute POST request
     */
    inline fun <reified T, reified D> post(path: String, data: D): T {
        val url = buildUrl(path)
        val json = objectMapper.writeValueAsString(data)
        val body = json.toRequestBody()
        
        val request = Request.Builder()
            .url(url)
            .post(body)
            .build()
        
        return executeRequest(request)
    }

    /**
     * Execute PUT request
     */
    inline fun <reified T, reified D> put(path: String, data: D): T {
        val url = buildUrl(path)
        val json = objectMapper.writeValueAsString(data)
        val body = json.toRequestBody()
        
        val request = Request.Builder()
            .url(url)
            .put(body)
            .build()
        
        return executeRequest(request)
    }

    /**
     * Execute PATCH request
     */
    inline fun <reified T, reified D> patch(path: String, data: D): T {
        val url = buildUrl(path)
        val json = objectMapper.writeValueAsString(data)
        val body = json.toRequestBody()
        
        val request = Request.Builder()
            .url(url)
            .patch(body)
            .build()
        
        return executeRequest(request)
    }

    /**
     * Execute DELETE request
     */
    inline fun <reified T> delete(path: String): T {
        val url = buildUrl(path)
        val request = Request.Builder()
            .url(url)
            .delete()
            .build()
        
        return executeRequest(request)
    }

    /**
     * Execute HTTP request with resilience patterns
     */
    inline fun <reified T> executeRequest(request: Request): T {
        return try {
            val decoratedSupplier = CircuitBreaker.decorateSupplier(circuitBreaker) {
                Retry.decorateSupplier(retry) {
                    httpClient.newCall(request).execute()
                }.get()
            }
            
            val response = decoratedSupplier.get()
            
            if (!response.isSuccessful) {
                throw ApiClientException(
                    "HTTP error: ${response.code} - ${response.message}",
                    response.code,
                    response.body?.string()
                )
            }
            
            val body = response.body?.string() ?: throw ApiClientException(
                "Empty response body",
                response.code,
                null
            )
            
            if (T::class == Unit::class) {
                Unit as T
            } else {
                objectMapper.readValue(body, T::class.java)
            }
        } catch (e: ApiClientException) {
            throw e
        } catch (e: Exception) {
            throw ApiClientException(
                "Request failed: ${e.message}",
                0,
                null,
                e
            )
        }
    }

    /**
     * Build full URL with query parameters
     */
    private fun buildUrl(path: String, queryParams: Map<String, String> = emptyMap()): String {
        val cleanPath = path.trimStart('/')
        var url = "$baseUrl/$cleanPath"
        
        if (queryParams.isNotEmpty()) {
            val queryString = queryParams.entries.joinToString("&") { (key, value) ->
                "$key=$value"
            }
            url += "?$queryString"
        }
        
        return url
    }

    // Add domain-specific methods here
    // Example:
    // fun get{{Resource}}(id: String): {{Resource}}Response {
    //     return get("/{{resources}}/$id")
    // }
    //
    // fun create{{Resource}}(data: Create{{Resource}}Request): {{Resource}}Response {
    //     return post("/{{resources}}", data)
    // }
    //
    // fun update{{Resource}}(id: String, data: Update{{Resource}}Request): {{Resource}}Response {
    //     return put("/{{resources}}/$id", data)
    // }
    //
    // fun delete{{Resource}}(id: String) {
    //     delete<Unit>("/{{resources}}/$id")
    // }
}

/**
 * Exception thrown when API client operations fail
 */
class ApiClientException(
    message: String,
    val statusCode: Int,
    val responseData: String?,
    cause: Throwable? = null
) : RuntimeException(message, cause) {
    
    fun isNetworkError(): Boolean = statusCode == 0
    
    fun isClientError(): Boolean = statusCode in 400..499
    
    fun isServerError(): Boolean = statusCode >= 500
}
