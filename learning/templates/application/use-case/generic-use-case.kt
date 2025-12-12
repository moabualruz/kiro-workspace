package {{PACKAGE_NAME}}.application.usecase

import org.slf4j.LoggerFactory
import org.springframework.transaction.annotation.Transactional

/**
 * Generic Use Case Base Class
 *
 * Provides common functionality for all use cases including:
 * - Logging
 * - Transaction management
 * - Error handling
 * - Metrics
 *
 * @param Request Input type
 * @param Response Output type
 */
abstract class UseCase<Request, Response> {

  protected val logger = LoggerFactory.getLogger(this::class.java)

  /**
   * Execute the use case
   *
   * @param request Input request
   * @return Response result
   * @throws UseCaseException if execution fails
   */
  @Transactional
  abstract fun execute(request: Request): Response

  /**
   * Validate request before execution
   *
   * Override to add custom validation
   */
  protected open fun validate(request: Request) {
    // Default: no validation
  }

  /**
   * Log execution start
   */
  protected fun logStart(request: Request) {
    logger.debug("Executing {} with request: {}", this::class.simpleName, request)
  }

  /**
   * Log execution success
   */
  protected fun logSuccess(response: Response) {
    logger.debug("Successfully executed {} with response: {}", this::class.simpleName, response)
  }

  /**
   * Log execution error
   */
  protected fun logError(error: Throwable) {
    logger.error("Error executing {}", this::class.simpleName, error)
  }
}

/**
 * Query Use Case Base Class
 *
 * For read-only operations (no transaction needed)
 */
abstract class QueryUseCase<Request, Response> {

  protected val logger = LoggerFactory.getLogger(this::class.java)

  /**
   * Execute the query
   *
   * @param request Input request
   * @return Response result
   */
  abstract fun execute(request: Request): Response

  /**
   * Validate request before execution
   */
  protected open fun validate(request: Request) {
    // Default: no validation
  }

  /**
   * Log execution start
   */
  protected fun logStart(request: Request) {
    logger.debug("Executing query {} with request: {}", this::class.simpleName, request)
  }

  /**
   * Log execution success
   */
  protected fun logSuccess(response: Response) {
    logger.debug("Query {} completed successfully", this::class.simpleName)
  }

  /**
   * Log execution error
   */
  protected fun logError(error: Throwable) {
    logger.error("Error executing query {}", this::class.simpleName, error)
  }
}

/**
 * Command Use Case Base Class
 *
 * For write operations with transaction management
 */
abstract class CommandUseCase<Command, Result> {

  protected val logger = LoggerFactory.getLogger(this::class.java)

  /**
   * Execute the command
   *
   * @param command Input command
   * @return Result result
   * @throws CommandException if execution fails
   */
  @Transactional
  abstract fun execute(command: Command): Result

  /**
   * Validate command before execution
   */
  protected open fun validate(command: Command) {
    // Default: no validation
  }

  /**
   * Log command start
   */
  protected fun logStart(command: Command) {
    logger.info("Executing command {} with: {}", this::class.simpleName, command)
  }

  /**
   * Log command success
   */
  protected fun logSuccess(result: Result) {
    logger.info("Command {} completed successfully", this::class.simpleName)
  }

  /**
   * Log command error
   */
  protected fun logError(error: Throwable) {
    logger.error("Error executing command {}", this::class.simpleName, error)
  }
}

/**
 * Use Case Exception Base Class
 */
sealed class UseCaseException(message: String, cause: Throwable? = null) : Exception(message, cause) {
  data class ValidationError(val message: String) : UseCaseException(message)
  data class BusinessRuleViolation(val message: String) : UseCaseException(message)
  data class ResourceNotFound(val message: String) : UseCaseException(message)
  data class ConflictError(val message: String) : UseCaseException(message)
  data class UnauthorizedError(val message: String) : UseCaseException(message)
  data class InternalError(val message: String, val cause: Throwable? = null) : UseCaseException(message, cause)
}

/**
 * Use Case Result Wrapper
 *
 * Wraps use case results with success/failure information
 */
sealed class UseCaseResult<T> {
  data class Success<T>(val data: T) : UseCaseResult<T>()
  data class Failure<T>(val error: UseCaseException) : UseCaseResult<T>()

  fun getOrNull(): T? = when (this) {
    is Success -> data
    is Failure -> null
  }

  fun getOrThrow(): T = when (this) {
    is Success -> data
    is Failure -> throw error
  }

  fun <R> map(transform: (T) -> R): UseCaseResult<R> = when (this) {
    is Success -> Success(transform(data))
    is Failure -> Failure(error)
  }

  fun <R> flatMap(transform: (T) -> UseCaseResult<R>): UseCaseResult<R> = when (this) {
    is Success -> transform(data)
    is Failure -> Failure(error)
  }
}
