package com.example.identity.application

import com.example.identity.domain.User
import com.example.identity.domain.UserCreatedEvent
import com.example.identity.infrastructure.UserRepository
import com.example.shared.tenant.TenantContext
import de.mkammerer.argon2.Argon2Factory
import org.springframework.context.ApplicationEventPublisher
import org.springframework.stereotype.Service
import org.springframework.transaction.annotation.Transactional

/**
 * Use case for creating a new user.
 * Publishes UserCreatedEvent after successful creation.
 */
@Service
class CreateUserUseCase(
    private val userRepository: UserRepository,
    private val eventPublisher: ApplicationEventPublisher
) {
    private val argon2 = Argon2Factory.create()

    @Transactional
    fun execute(command: CreateUserCommand): User {
        val tenantId = TenantContext.getTenantId()
            ?: throw IllegalStateException("Tenant context not set")

        // Check if user already exists
        if (userRepository.existsByEmailAndTenantId(command.email, tenantId)) {
            throw IllegalArgumentException("User with email ${command.email} already exists")
        }

        // Hash password with Argon2id
        val passwordHash = argon2.hash(10, 65536, 1, command.password.toCharArray())

        // Create user
        val user = User(
            email = command.email,
            passwordHash = passwordHash,
            tenantId = tenantId,
            roles = command.roles.toMutableSet()
        )

        val savedUser = userRepository.save(user)

        // Publish domain event
        val event = UserCreatedEvent(
            aggregateId = savedUser.id,
            tenantId = tenantId,
            email = savedUser.email,
            roles = savedUser.roles
        )
        eventPublisher.publishEvent(event)

        return savedUser
    }
}

data class CreateUserCommand(
    val email: String,
    val password: String,
    val roles: Set<String> = setOf("USER")
)
