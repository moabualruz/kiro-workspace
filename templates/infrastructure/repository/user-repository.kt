package {{PACKAGE_NAME}}.infrastructure.repository

import {{PACKAGE_NAME}}.domain.User
import {{PACKAGE_NAME}}.domain.UserStatus
import org.springframework.data.domain.Page
import org.springframework.data.domain.Pageable
import org.springframework.data.jpa.repository.JpaRepository
import org.springframework.data.jpa.repository.Query
import org.springframework.data.repository.query.Param
import org.springframework.stereotype.Repository

/**
 * User Repository
 *
 * Provides data access operations for User entities.
 * Automatically enforces multi-tenant isolation.
 */
@Repository
interface UserRepository : JpaRepository<User, String> {

  /**
   * Find user by email within tenant
   */
  @Query("SELECT u FROM User u WHERE u.email = :email AND u.tenantId = :tenantId")
  fun findByEmailAndTenantId(
    @Param("email") email: String,
    @Param("tenantId") tenantId: String
  ): User?

  /**
   * Find users by status within tenant
   */
  @Query("SELECT u FROM User u WHERE u.status = :status AND u.tenantId = :tenantId")
  fun findByStatusAndTenantId(
    @Param("status") status: UserStatus,
    @Param("tenantId") tenantId: String
  ): List<User>

  /**
   * Find users by status within tenant with pagination
   */
  @Query("SELECT u FROM User u WHERE u.status = :status AND u.tenantId = :tenantId")
  fun findByStatusAndTenantId(
    @Param("status") status: UserStatus,
    @Param("tenantId") tenantId: String,
    pageable: Pageable
  ): Page<User>

  /**
   * Find all users within tenant
   */
  @Query("SELECT u FROM User u WHERE u.tenantId = :tenantId")
  fun findAllByTenantId(
    @Param("tenantId") tenantId: String
  ): List<User>

  /**
   * Find all users within tenant with pagination
   */
  @Query("SELECT u FROM User u WHERE u.tenantId = :tenantId")
  fun findAllByTenantId(
    @Param("tenantId") tenantId: String,
    pageable: Pageable
  ): Page<User>

  /**
   * Search users by name or email within tenant
   */
  @Query("""
    SELECT u FROM User u 
    WHERE u.tenantId = :tenantId 
    AND (
      LOWER(u.firstName) LIKE LOWER(CONCAT('%', :search, '%'))
      OR LOWER(u.lastName) LIKE LOWER(CONCAT('%', :search, '%'))
      OR LOWER(u.email) LIKE LOWER(CONCAT('%', :search, '%'))
    )
  """)
  fun searchByNameOrEmail(
    @Param("tenantId") tenantId: String,
    @Param("search") search: String,
    pageable: Pageable
  ): Page<User>

  /**
   * Find users by role within tenant
   */
  @Query("SELECT u FROM User u WHERE u.role = :role AND u.tenantId = :tenantId")
  fun findByRoleAndTenantId(
    @Param("role") role: String,
    @Param("tenantId") tenantId: String
  ): List<User>

  /**
   * Count users by status within tenant
   */
  @Query("SELECT COUNT(u) FROM User u WHERE u.status = :status AND u.tenantId = :tenantId")
  fun countByStatusAndTenantId(
    @Param("status") status: UserStatus,
    @Param("tenantId") tenantId: String
  ): Long

  /**
   * Count all users within tenant
   */
  @Query("SELECT COUNT(u) FROM User u WHERE u.tenantId = :tenantId")
  fun countByTenantId(
    @Param("tenantId") tenantId: String
  ): Long

  /**
   * Check if user exists by email within tenant
   */
  @Query("SELECT CASE WHEN COUNT(u) > 0 THEN true ELSE false END FROM User u WHERE u.email = :email AND u.tenantId = :tenantId")
  fun existsByEmailAndTenantId(
    @Param("email") email: String,
    @Param("tenantId") tenantId: String
  ): Boolean

  /**
   * Find user by ID within tenant
   */
  @Query("SELECT u FROM User u WHERE u.id = :id AND u.tenantId = :tenantId")
  fun findByIdAndTenantId(
    @Param("id") id: String,
    @Param("tenantId") tenantId: String
  ): User?

  /**
   * Delete all users within tenant
   */
  @Query("DELETE FROM User u WHERE u.tenantId = :tenantId")
  fun deleteAllByTenantId(
    @Param("tenantId") tenantId: String
  )

  /**
   * Find recently created users within tenant
   */
  @Query("""
    SELECT u FROM User u 
    WHERE u.tenantId = :tenantId 
    ORDER BY u.createdAt DESC
  """)
  fun findRecentUsers(
    @Param("tenantId") tenantId: String,
    pageable: Pageable
  ): Page<User>

  /**
   * Find users with unverified emails within tenant
   */
  @Query("""
    SELECT u FROM User u 
    WHERE u.tenantId = :tenantId 
    AND u.emailVerified = false
  """)
  fun findUnverifiedUsers(
    @Param("tenantId") tenantId: String,
    pageable: Pageable
  ): Page<User>
}
