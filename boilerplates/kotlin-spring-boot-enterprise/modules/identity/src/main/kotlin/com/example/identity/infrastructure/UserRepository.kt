package com.example.identity.infrastructure

import com.example.identity.domain.User
import org.springframework.data.jpa.repository.JpaRepository
import org.springframework.stereotype.Repository
import java.util.Optional

/**
 * Repository for User entity with tenant-aware queries.
 */
@Repository
interface UserRepository : JpaRepository<User, String> {
    fun findByEmailAndTenantId(email: String, tenantId: String): Optional<User>
    fun findAllByTenantId(tenantId: String): List<User>
    fun existsByEmailAndTenantId(email: String, tenantId: String): Boolean
}
