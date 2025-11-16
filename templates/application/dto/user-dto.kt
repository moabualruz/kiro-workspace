package {{PACKAGE_NAME}}.application.dto

import jakarta.validation.constraints.*
import java.time.LocalDateTime

/**
 * User Response DTO
 *
 * Returned by API endpoints for user data
 */
data class UserResponse(
  @field:NotBlank
  val id: String,

  @field:Email
  val email: String,

  @field:NotBlank
  val firstName: String,

  @field:NotBlank
  val lastName: String,

  @field:NotBlank
  val displayName: String,

  @field:NotBlank
  val role: String,

  @field:NotBlank
  val status: String,

  val emailVerified: Boolean,

  val lastLoginAt: LocalDateTime?,

  val createdAt: LocalDateTime,

  val updatedAt: LocalDateTime
)

/**
 * Create User Request DTO
 *
 * Accepted by POST /api/v1/users endpoint
 */
data class CreateUserRequest(
  @field:Email(message = "Email must be valid")
  @field:NotBlank(message = "Email is required")
  val email: String,

  @field:NotBlank(message = "First name is required")
  @field:Size(min = 2, max = 50, message = "First name must be between 2 and 50 characters")
  val firstName: String,

  @field:NotBlank(message = "Last name is required")
  @field:Size(min = 2, max = 50, message = "Last name must be between 2 and 50 characters")
  val lastName: String,

  @field:NotBlank(message = "Password is required")
  @field:Size(min = 12, message = "Password must be at least 12 characters")
  val password: String,

  @field:Pattern(
    regexp = "^(ADMIN|MANAGER|USER|GUEST)$",
    message = "Role must be one of: ADMIN, MANAGER, USER, GUEST"
  )
  val role: String? = "USER"
)

/**
 * Update User Request DTO
 *
 * Accepted by PUT /api/v1/users/{id} endpoint
 * All fields are optional for partial updates
 */
data class UpdateUserRequest(
  @field:Size(min = 2, max = 50, message = "First name must be between 2 and 50 characters")
  val firstName: String? = null,

  @field:Size(min = 2, max = 50, message = "Last name must be between 2 and 50 characters")
  val lastName: String? = null,

  @field:Size(min = 1, max = 100, message = "Display name must be between 1 and 100 characters")
  val displayName: String? = null,

  @field:Pattern(
    regexp = "^(ADMIN|MANAGER|USER|GUEST)$",
    message = "Role must be one of: ADMIN, MANAGER, USER, GUEST"
  )
  val role: String? = null,

  @field:Pattern(
    regexp = "^(ACTIVE|INACTIVE|SUSPENDED|PENDING_VERIFICATION)$",
    message = "Status must be one of: ACTIVE, INACTIVE, SUSPENDED, PENDING_VERIFICATION"
  )
  val status: String? = null
)

/**
 * Change Password Request DTO
 *
 * Accepted by POST /api/v1/users/{id}/change-password endpoint
 */
data class ChangePasswordRequest(
  @field:NotBlank(message = "Current password is required")
  val oldPassword: String,

  @field:NotBlank(message = "New password is required")
  @field:Size(min = 12, message = "New password must be at least 12 characters")
  val newPassword: String
)

/**
 * User Profile DTO
 *
 * Extended user information
 */
data class UserProfileResponse(
  val user: UserResponse,

  val bio: String?,

  @field:Pattern(regexp = "^\\+?[1-9]\\d{1,14}$", message = "Invalid phone number")
  val phone: String?,

  val location: String?,

  @field:Pattern(regexp = "^https?://.*", message = "Website must be a valid URL")
  val website: String?,

  val preferences: Map<String, Any>?
)

/**
 * User List Item DTO
 *
 * Lightweight DTO for list endpoints
 */
data class UserListItemResponse(
  val id: String,

  val email: String,

  val displayName: String,

  val role: String,

  val status: String,

  val createdAt: LocalDateTime
)

/**
 * User Search Result DTO
 *
 * Result from search endpoints
 */
data class UserSearchResult(
  val items: List<UserListItemResponse>,

  val totalCount: Long,

  val page: Int,

  val pageSize: Int,

  val totalPages: Int
)

/**
 * Batch User Update DTO
 *
 * For bulk operations
 */
data class BatchUpdateUserRequest(
  @field:NotEmpty(message = "User IDs list cannot be empty")
  val userIds: List<String>,

  @field:Pattern(
    regexp = "^(ACTIVE|INACTIVE|SUSPENDED)$",
    message = "Status must be one of: ACTIVE, INACTIVE, SUSPENDED"
  )
  val status: String? = null,

  @field:Pattern(
    regexp = "^(ADMIN|MANAGER|USER|GUEST)$",
    message = "Role must be one of: ADMIN, MANAGER, USER, GUEST"
  )
  val role: String? = null
)

/**
 * Batch Operation Result DTO
 */
data class BatchOperationResult(
  val successCount: Int,

  val failureCount: Int,

  val failures: List<BatchOperationFailure>
)

/**
 * Batch Operation Failure DTO
 */
data class BatchOperationFailure(
  val userId: String,

  val error: String
)

/**
 * User Statistics DTO
 */
data class UserStatisticsResponse(
  val totalUsers: Long,

  val activeUsers: Long,

  val inactiveUsers: Long,

  val suspendedUsers: Long,

  val unverifiedEmails: Long,

  val usersByRole: Map<String, Long>,

  val createdThisMonth: Long,

  val lastUpdated: LocalDateTime
)
