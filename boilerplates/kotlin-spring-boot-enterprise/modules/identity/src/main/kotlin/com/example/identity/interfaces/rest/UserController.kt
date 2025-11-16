package com.example.identity.interfaces.rest

import com.example.identity.application.CreateUserCommand
import com.example.identity.application.CreateUserUseCase
import com.example.identity.infrastructure.UserRepository
import com.example.shared.tenant.TenantContext
import io.swagger.v3.oas.annotations.Operation
import io.swagger.v3.oas.annotations.tags.Tag
import org.springframework.http.HttpStatus
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.*

/**
 * REST controller for user management.
 * Supports OpenAPI 3.1 documentation via Springdoc.
 */
@RestController
@RequestMapping("/api/v1/users")
@Tag(name = "Users", description = "User management endpoints")
class UserController(
    private val createUserUseCase: CreateUserUseCase,
    private val userRepository: UserRepository
) {

    @PostMapping
    @Operation(summary = "Create a new user")
    fun createUser(@RequestBody request: CreateUserRequest): ResponseEntity<UserResponse> {
        val command = CreateUserCommand(
            email = request.email,
            password = request.password,
            roles = request.roles
        )
        val user = createUserUseCase.execute(command)
        return ResponseEntity.status(HttpStatus.CREATED).body(user.toResponse())
    }

    @GetMapping
    @Operation(summary = "List all users for current tenant")
    fun listUsers(): ResponseEntity<List<UserResponse>> {
        val tenantId = TenantContext.getTenantId()
            ?: throw IllegalStateException("Tenant context not set")
        
        val users = userRepository.findAllByTenantId(tenantId)
        return ResponseEntity.ok(users.map { it.toResponse() })
    }

    @GetMapping("/{id}")
    @Operation(summary = "Get user by ID")
    fun getUser(@PathVariable id: String): ResponseEntity<UserResponse> {
        val user = userRepository.findById(id)
            .orElseThrow { NoSuchElementException("User not found") }
        
        // Verify tenant access
        val tenantId = TenantContext.getTenantId()
        if (user.tenantId != tenantId) {
            throw IllegalAccessException("Access denied")
        }
        
        return ResponseEntity.ok(user.toResponse())
    }
}

data class CreateUserRequest(
    val email: String,
    val password: String,
    val roles: Set<String> = setOf("USER")
)

data class UserResponse(
    val id: String,
    val email: String,
    val roles: Set<String>,
    val enabled: Boolean,
    val mfaEnabled: Boolean
)

private fun com.example.identity.domain.User.toResponse() = UserResponse(
    id = id,
    email = email,
    roles = roles,
    enabled = enabled,
    mfaEnabled = mfaEnabled
)
