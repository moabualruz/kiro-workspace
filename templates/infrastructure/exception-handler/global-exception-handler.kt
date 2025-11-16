package {{PACKAGE_NAME}}.infrastructure.exception

import org.slf4j.LoggerFactory
import org.slf4j.MDC
import org.springframework.http.HttpStatus
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.MethodArgumentNotValidException
import org.springframework.web.bind.annotation.ExceptionHandler
import org.springframework.web.bind.annotation.RestControllerAdvice
import org.springframework.web.context.request.WebRequest
import org.springframework.web.servlet.mvc.method.annotation.ResponseEntityExceptionHandler
import java.time.LocalDateTime
import java.util.*

/**
 * Global Exception Handler
 *
 * Centralized exception handling for all REST controllers.
 * Provides consistent error responses across the application.
 */
@RestControllerAdvice
class GlobalExceptionHandler : ResponseEntityExceptionHandler() {

  private val logger = LoggerFactory.getLogger(this::class.java)

  /**
   * Handle validation errors
   */
  @ExceptionHandler(MethodArgumentNotValidException::class)
  fun handleValidationError(
    e: MethodArgumentNotValidException,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.warn("Validation error: {}", e.message)

    val errors = e.bindingResult.fieldErrors.map { error ->
      ErrorDetail(
        field = error.field,
        message = error.defaultMessage ?: "Invalid value",
        rejectedValue = error.rejectedValue?.toString()
      )
    }

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "VALIDATION_ERROR",
        message = "Validation failed",
        details = errors
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.BAD_REQUEST).body(response)
  }

  /**
   * Handle resource not found
   */
  @ExceptionHandler(ResourceNotFoundException::class)
  fun handleResourceNotFound(
    e: ResourceNotFoundException,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.warn("Resource not found: {}", e.message)

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "NOT_FOUND",
        message = e.message
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.NOT_FOUND).body(response)
  }

  /**
   * Handle conflict errors
   */
  @ExceptionHandler(ConflictException::class)
  fun handleConflict(
    e: ConflictException,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.warn("Conflict error: {}", e.message)

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "CONFLICT",
        message = e.message
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.CONFLICT).body(response)
  }

  /**
   * Handle unauthorized errors
   */
  @ExceptionHandler(UnauthorizedException::class)
  fun handleUnauthorized(
    e: UnauthorizedException,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.warn("Unauthorized access: {}", e.message)

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "UNAUTHORIZED",
        message = e.message
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.UNAUTHORIZED).body(response)
  }

  /**
   * Handle forbidden errors
   */
  @ExceptionHandler(ForbiddenException::class)
  fun handleForbidden(
    e: ForbiddenException,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.warn("Forbidden access: {}", e.message)

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "FORBIDDEN",
        message = e.message
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.FORBIDDEN).body(response)
  }

  /**
   * Handle business rule violations
   */
  @ExceptionHandler(BusinessRuleViolationException::class)
  fun handleBusinessRuleViolation(
    e: BusinessRuleViolationException,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.warn("Business rule violation: {}", e.message)

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "BUSINESS_RULE_VIOLATION",
        message = e.message
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.UNPROCESSABLE_ENTITY).body(response)
  }

  /**
   * Handle rate limit exceeded
   */
  @ExceptionHandler(RateLimitExceededException::class)
  fun handleRateLimitExceeded(
    e: RateLimitExceededException,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.warn("Rate limit exceeded: {}", e.message)

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "RATE_LIMIT_EXCEEDED",
        message = e.message
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.TOO_MANY_REQUESTS).body(response)
  }

  /**
   * Handle generic exceptions
   */
  @ExceptionHandler(Exception::class)
  fun handleGenericException(
    e: Exception,
    request: WebRequest
  ): ResponseEntity<ErrorResponse> {
    logger.error("Unexpected error", e)

    val response = ErrorResponse(
      error = ErrorInfo(
        code = "INTERNAL_ERROR",
        message = "An unexpected error occurred"
      ),
      timestamp = LocalDateTime.now(),
      path = request.getDescription(false).replace("uri=", ""),
      traceId = getTraceId()
    )

    return ResponseEntity.status(HttpStatus.INTERNAL_SERVER_ERROR).body(response)
  }

  /**
   * Get trace ID from MDC or generate new one
   */
  private fun getTraceId(): String {
    return MDC.get("traceId") ?: UUID.randomUUID().toString()
  }
}

// ============================================================================
// Custom Exceptions
// ============================================================================

sealed class ApplicationException(message: String, cause: Throwable? = null) : Exception(message, cause)

data class ResourceNotFoundException(override val message: String) : ApplicationException(message)

data class ConflictException(override val message: String) : ApplicationException(message)

data class UnauthorizedException(override val message: String) : ApplicationException(message)

data class ForbiddenException(override val message: String) : ApplicationException(message)

data class BusinessRuleViolationException(override val message: String) : ApplicationException(message)

data class RateLimitExceededException(override val message: String) : ApplicationException(message)

// ============================================================================
// Error Response DTOs
// ============================================================================

data class ErrorResponse(
  val error: ErrorInfo,
  val timestamp: LocalDateTime,
  val path: String,
  val traceId: String
)

data class ErrorInfo(
  val code: String,
  val message: String,
  val details: List<ErrorDetail>? = null
)

data class ErrorDetail(
  val field: String? = null,
  val message: String,
  val rejectedValue: String? = null
)
