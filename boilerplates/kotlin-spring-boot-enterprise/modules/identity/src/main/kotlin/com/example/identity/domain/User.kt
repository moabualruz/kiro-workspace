package com.example.identity.domain

import com.example.shared.types.EmailAddress
import jakarta.persistence.*
import java.time.Instant
import java.util.UUID

/**
 * User entity representing a user in the identity module.
 * Supports multi-tenant isolation via tenantId.
 */
@Entity
@Table(
    name = "users",
    indexes = [
        Index(name = "idx_user_email_tenant", columnList = "email, tenant_id", unique = true),
        Index(name = "idx_user_tenant", columnList = "tenant_id")
    ]
)
class User(
    @Id
    val id: String = UUID.randomUUID().toString(),

    @Column(nullable = false)
    var email: String,

    @Column(nullable = false)
    var passwordHash: String,

    @Column(nullable = false)
    val tenantId: String,

    @ElementCollection(fetch = FetchType.EAGER)
    @CollectionTable(name = "user_roles", joinColumns = [JoinColumn(name = "user_id")])
    @Column(name = "role")
    var roles: MutableSet<String> = mutableSetOf(),

    @Column(nullable = false)
    var enabled: Boolean = true,

    @Column(nullable = false)
    var mfaEnabled: Boolean = false,

    @Column
    var mfaSecret: String? = null,

    @Column(nullable = false)
    val createdAt: Instant = Instant.now(),

    @Column(nullable = false)
    var updatedAt: Instant = Instant.now()
) {
    fun getEmailAddress(): EmailAddress = EmailAddress(email)

    fun hasRole(role: String): Boolean = roles.contains(role)

    fun addRole(role: String) {
        roles.add(role)
        updatedAt = Instant.now()
    }

    fun removeRole(role: String) {
        roles.remove(role)
        updatedAt = Instant.now()
    }

    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is User) return false
        return id == other.id
    }

    override fun hashCode(): Int = id.hashCode()
}
