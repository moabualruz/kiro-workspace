package {{PACKAGE_NAME}}.application.usecase

import {{PACKAGE_NAME}}.domain.User
import {{PACKAGE_NAME}}.domain.UserRole
import {{PACKAGE_NAME}}.domain.UserStatus
import {{PACKAGE_NAME}}.infrastructure.repository.UserRepository
import {{PACKAGE_NAME}}.infrastructure.security.PasswordEncoder
import {{PACKAGE_NAME}}.infrastructure.email.EmailService
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional
import java.time.LocalDateTime

/**
 * Create User Use Case
 *
 * Handles user account creation with validation and email notification.
 *
 * Business Rules:
 * - Email must be unique within tenant
 * - Email must be valid format
 * - Password must meet security requirements
 * - User starts in PENDING_VERIFICATION status
 */
@Service
class CreateUserUseCase(
  private val userRepository: UserRepository,
  private val passwordEncoder: PasswordEncoder,
  private val emailService: EmailService,
  private val tenantContext: TenantContext
) : CommandUseCase<CreateUserCommand, CreateUserResult>() {

  @Transactional
  override fun execute(command: CreateUserCommand): CreateUserResult {
    logStart(command)

    try {
      // 1. Validate input
      validate(command)

      // 2. Check business rules
      checkBusinessRules(command)

      // 3. Create user entity
      val user = createUserEntity(command)

      // 4. Persist to database
      val savedUser = userRepository.save(user)
      logSuccess(savedUser)

      // 5. Send verification email (async)
      emailService.sendVerificationEmail(savedUser.email, savedUser.id)

      // 6. Return result
      return CreateUserResult(
        userId = savedUser.id,
        email = savedUser.email,
        firstName = savedUser.firstName,
        lastName = savedUser.lastName,
        createdAt = savedUser.createdAt
      )
    } catch (e: CreateUserException) {
      logError(e)
      throw e
    } catch (e: Exception) {
      logError(e)
      throw CreateUserException.CreationFailed("Failed to create user: ${e.message}")
    }
  }

  /**
   * Validate input request
   */
  override fun validate(command: CreateUserCommand) {
    // Email validation
    if (command.email.isBlank()) {
      throw CreateUserException.ValidationError("Email is required")
    }
    if (!isValidEmail(command.email)) {
      throw CreateUserException.ValidationError("Invalid email format")
    }

    // Name validation
    if (command.firstName.isBlank()) {
      throw CreateUserException.ValidationError("First name is required")
    }
    if (command.lastName.isBlank()) {
      throw CreateUserException.ValidationError("Last name is required")
    }

    // Password validation
    if (command.password.isBlank()) {
      throw CreateUserException.ValidationError("Password is required")
    }
    if (!isStrongPassword(command.password)) {
      throw CreateUserException.ValidationError(
        "Password must be at least 12 characters with uppercase, lowercase, number, and special character"
      )
    }
  }

  /**
   * Check business rules
   */
  private fun checkBusinessRules(command: CreateUserCommand) {
    val tenantId = tenantContext.getCurrentTenantId()

    // Check if email already exists
    if (userRepository.existsByEmailAndTenantId(command.email, tenantId)) {
      throw CreateUserException.EmailAlreadyExists(command.email)
    }
  }

  /**
   * Create user entity from command
   */
  private fun createUserEntity(command: CreateUserCommand): User {
    val tenantId = tenantContext.getCurrentTenantId()
    val now = LocalDateTime.now()

    return User(
      id = generateUserId(),
      email = command.email.lowercase(),
      firstName = command.firstName.trim(),
      lastName = command.lastName.trim(),
      displayName = "${command.firstName} ${command.lastName}",
      passwordHash = passwordEncoder.encode(command.password),
      role = command.role ?: UserRole.USER,
      status = UserStatus.PENDING_VERIFICATION,
      emailVerified = false,
      tenantId = tenantId,
      createdAt = now,
      updatedAt = now
    )
  }

  /**
   * Validate email format
   */
  private fun isValidEmail(email: String): Boolean {
    val emailRegex = "^[A-Za-z0-9+_.-]+@(.+)$".toRegex()
    return emailRegex.matches(email) && email.length <= 254
  }

  /**
   * Validate password strength
   */
  private fun isStrongPassword(password: String): Boolean {
    if (password.length < 12) return false
    if (!password.any { it.isUpperCase() }) return false
    if (!password.any { it.isLowerCase() }) return false
    if (!password.any { it.isDigit() }) return false
    if (!password.any { !it.isLetterOrDigit() }) return false
    return true
  }

  /**
   * Generate unique user ID
   */
  private fun generateUserId(): String {
    return "usr_${System.currentTimeMillis()}_${(0..9999).random()}"
  }
}

/**
 * Create User Command
 */
data class CreateUserCommand(
  val email: String,
  val firstName: String,
  val lastName: String,
  val password: String,
  val role: UserRole? = null
)

/**
 * Create User Result
 */
data class CreateUserResult(
  val userId: String,
  val email: String,
  val firstName: String,
  val lastName: String,
  val createdAt: LocalDateTime
)

/**
 * Create User Exceptions
 */
sealed class CreateUserException(message: String) : Exception(message) {
  data class ValidationError(val message: String) : CreateUserException(message)
  data class EmailAlreadyExists(val email: String) : CreateUserException("Email already exists: $email")
  data class InvalidEmail(val email: String) : CreateUserException("Invalid email: $email")
  data class PasswordTooWeak(val message: String) : CreateUserException(message)
  data class CreationFailed(val message: String) : CreateUserException(message)
}

/**
 * Tenant Context Interface
 *
 * Provides current tenant information
 */
interface TenantContext {
  fun getCurrentTenantId(): String
  fun getCurrentUserId(): String?
}
