package {{PACKAGE_NAME}}.interfaces

import io.swagger.v3.oas.annotations.Operation
import io.swagger.v3.oas.annotations.Parameter
import io.swagger.v3.oas.annotations.media.Content
import io.swagger.v3.oas.annotations.media.Schema
import io.swagger.v3.oas.annotations.responses.ApiResponse
import io.swagger.v3.oas.annotations.security.SecurityRequirement
import io.swagger.v3.oas.annotations.tags.Tag
import jakarta.validation.Valid
import org.springframework.data.domain.Page
import org.springframework.data.domain.PageRequest
import org.springframework.http.HttpStatus
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.*

/**
 * User Management REST Controller
 *
 * Provides endpoints for user CRUD operations with OpenAPI 3.1 documentation.
 * All endpoints require JWT authentication and validate tenant context.
 */
@RestController
@RequestMapping("/api/v1/users")
@Tag(
  name = "Users",
  description = "User management endpoints"
)
@SecurityRequirement(name = "bearerAuth")
class UserController(
  private val userService: UserService
) {

  /**
   * Get current authenticated user
   */
  @GetMapping("/me")
  @Operation(
    summary = "Get current user",
    description = "Retrieve the profile of the currently authenticated user"
  )
  @ApiResponse(
    responseCode = "200",
    description = "Current user profile",
    content = [Content(mediaType = "application/json", schema = Schema(implementation = UserResponse::class))]
  )
  @ApiResponse(responseCode = "401", description = "Unauthorized")
  fun getCurrentUser(): ResponseEntity<UserResponse> {
    val user = userService.getCurrentUser()
    return ResponseEntity.ok(user.toResponse())
  }

  /**
   * Get user by ID
   */
  @GetMapping("/{id}")
  @Operation(
    summary = "Get user by ID",
    description = "Retrieve a user by their unique identifier"
  )
  @ApiResponse(
    responseCode = "200",
    description = "User found",
    content = [Content(mediaType = "application/json", schema = Schema(implementation = UserResponse::class))]
  )
  @ApiResponse(responseCode = "404", description = "User not found")
  @ApiResponse(responseCode = "403", description = "Access denied")
  fun getUser(
    @PathVariable
    @Parameter(description = "User ID")
    id: String
  ): ResponseEntity<UserResponse> {
    val user = userService.getUserById(id)
      ?: return ResponseEntity.notFound().build()
    return ResponseEntity.ok(user.toResponse())
  }

  /**
   * List users with pagination and filtering
   */
  @GetMapping
  @Operation(
    summary = "List users",
    description = "Retrieve a paginated list of users with optional filtering"
  )
  @ApiResponse(
    responseCode = "200",
    description = "Users retrieved successfully",
    content = [Content(mediaType = "application/json", schema = Schema(implementation = Page::class))]
  )
  fun listUsers(
    @RequestParam(defaultValue = "0")
    @Parameter(description = "Page number (0-indexed)")
    page: Int,

    @RequestParam(defaultValue = "20")
    @Parameter(description = "Page size")
    size: Int,

    @RequestParam(required = false)
    @Parameter(description = "Filter by status")
    status: String?,

    @RequestParam(required = false)
    @Parameter(description = "Search query")
    search: String?
  ): ResponseEntity<Page<UserResponse>> {
    val pageable = PageRequest.of(page, size)
    val users = userService.listUsers(pageable, status, search)
    return ResponseEntity.ok(users.map { it.toResponse() })
  }

  /**
   * Create new user
   */
  @PostMapping
  @Operation(
    summary = "Create user",
    description = "Create a new user account"
  )
  @ApiResponse(
    responseCode = "201",
    description = "User created successfully",
    content = [Content(mediaType = "application/json", schema = Schema(implementation = UserResponse::class))]
  )
  @ApiResponse(responseCode = "400", description = "Invalid input")
  @ApiResponse(responseCode = "409", description = "User already exists")
  fun createUser(
    @Valid @RequestBody request: CreateUserRequest
  ): ResponseEntity<UserResponse> {
    val user = userService.createUser(request)
    return ResponseEntity.status(HttpStatus.CREATED).body(user.toResponse())
  }

  /**
   * Update user
   */
  @PutMapping("/{id}")
  @Operation(
    summary = "Update user",
    description = "Update an existing user's information"
  )
  @ApiResponse(
    responseCode = "200",
    description = "User updated successfully",
    content = [Content(mediaType = "application/json", schema = Schema(implementation = UserResponse::class))]
  )
  @ApiResponse(responseCode = "404", description = "User not found")
  @ApiResponse(responseCode = "400", description = "Invalid input")
  fun updateUser(
    @PathVariable
    @Parameter(description = "User ID")
    id: String,

    @Valid @RequestBody request: UpdateUserRequest
  ): ResponseEntity<UserResponse> {
    val user = userService.updateUser(id, request)
      ?: return ResponseEntity.notFound().build()
    return ResponseEntity.ok(user.toResponse())
  }

  /**
   * Delete user
   */
  @DeleteMapping("/{id}")
  @Operation(
    summary = "Delete user",
    description = "Delete a user account"
  )
  @ApiResponse(responseCode = "204", description = "User deleted successfully")
  @ApiResponse(responseCode = "404", description = "User not found")
  fun deleteUser(
    @PathVariable
    @Parameter(description = "User ID")
    id: String
  ): ResponseEntity<Void> {
    userService.deleteUser(id)
    return ResponseEntity.noContent().build()
  }

  /**
   * Change password
   */
  @PostMapping("/{id}/change-password")
  @Operation(
    summary = "Change password",
    description = "Change user password"
  )
  @ApiResponse(responseCode = "200", description = "Password changed successfully")
  @ApiResponse(responseCode = "400", description = "Invalid current password")
  fun changePassword(
    @PathVariable id: String,
    @Valid @RequestBody request: ChangePasswordRequest
  ): ResponseEntity<Void> {
    userService.changePassword(id, request.oldPassword, request.newPassword)
    return ResponseEntity.ok().build()
  }
}

// ============================================================================
// DTOs
// ============================================================================

data class UserResponse(
  val id: String,
  val email: String,
  val firstName: String,
  val lastName: String,
  val displayName: String,
  val role: String,
  val status: String,
  val emailVerified: Boolean,
  val createdAt: String,
  val updatedAt: String
)

data class CreateUserRequest(
  val email: String,
  val firstName: String,
  val lastName: String,
  val password: String,
  val role: String? = "USER"
)

data class UpdateUserRequest(
  val firstName: String? = null,
  val lastName: String? = null,
  val displayName: String? = null,
  val role: String? = null,
  val status: String? = null
)

data class ChangePasswordRequest(
  val oldPassword: String,
  val newPassword: String
)

// ============================================================================
// Extension Functions
// ============================================================================

fun User.toResponse() = UserResponse(
  id = this.id,
  email = this.email,
  firstName = this.firstName,
  lastName = this.lastName,
  displayName = this.displayName,
  role = this.role.toString(),
  status = this.status.toString(),
  emailVerified = this.emailVerified,
  createdAt = this.createdAt.toString(),
  updatedAt = this.updatedAt.toString()
)
