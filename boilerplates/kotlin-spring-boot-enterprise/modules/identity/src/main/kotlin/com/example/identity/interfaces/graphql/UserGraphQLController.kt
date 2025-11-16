package com.example.identity.interfaces.graphql

import com.example.identity.application.CreateUserCommand
import com.example.identity.application.CreateUserUseCase
import com.example.identity.infrastructure.UserRepository
import com.example.shared.tenant.TenantContext
import org.springframework.graphql.data.method.annotation.Argument
import org.springframework.graphql.data.method.annotation.MutationMapping
import org.springframework.graphql.data.method.annotation.QueryMapping
import org.springframework.stereotype.Controller

/**
 * GraphQL controller for user management.
 * Supports persisted queries for security and performance.
 */
@Controller
class UserGraphQLController(
    private val createUserUseCase: CreateUserUseCase,
    private val userRepository: UserRepository
) {

    @QueryMapping
    fun users(): List<UserGraphQLResponse> {
        val tenantId = TenantContext.getTenantId()
            ?: throw IllegalStateException("Tenant context not set")
        
        return userRepository.findAllByTenantId(tenantId)
            .map { it.toGraphQLResponse() }
    }

    @QueryMapping
    fun user(@Argument id: String): UserGraphQLResponse {
        val user = userRepository.findById(id)
            .orElseThrow { NoSuchElementException("User not found") }
        
        // Verify tenant access
        val tenantId = TenantContext.getTenantId()
        if (user.tenantId != tenantId) {
            throw IllegalAccessException("Access denied")
        }
        
        return user.toGraphQLResponse()
    }

    @MutationMapping
    fun createUser(@Argument input: CreateUserInput): UserGraphQLResponse {
        val command = CreateUserCommand(
            email = input.email,
            password = input.password,
            roles = input.roles
        )
        val user = createUserUseCase.execute(command)
        return user.toGraphQLResponse()
    }
}

data class CreateUserInput(
    val email: String,
    val password: String,
    val roles: Set<String> = setOf("USER")
)

data class UserGraphQLResponse(
    val id: String,
    val email: String,
    val roles: Set<String>,
    val enabled: Boolean,
    val mfaEnabled: Boolean
)

private fun com.example.identity.domain.User.toGraphQLResponse() = UserGraphQLResponse(
    id = id,
    email = email,
    roles = roles,
    enabled = enabled,
    mfaEnabled = mfaEnabled
)
