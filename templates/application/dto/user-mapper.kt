package {{PACKAGE_NAME}}.application.dto

import {{PACKAGE_NAME}}.domain.User
import {{PACKAGE_NAME}}.domain.UserRole
import {{PACKAGE_NAME}}.domain.UserStatus
import org.mapstruct.*
import org.springframework.stereotype.Component

/**
 * User Mapper
 *
 * Handles conversion between User entity and DTOs using MapStruct.
 * Automatically generates implementation at compile time.
 */
@Mapper(
  componentModel = "spring",
  unmappedTargetPolicy = ReportingPolicy.WARN,
  nullValuePropertyMappingStrategy = NullValuePropertyMappingStrategy.IGNORE
)
interface UserMapper {

  /**
   * Map User entity to UserResponse DTO
   */
  @Mapping(source = "role", target = "role", qualifiedByName = ["roleToString"])
  @Mapping(source = "status", target = "status", qualifiedByName = ["statusToString"])
  fun toResponse(user: User): UserResponse

  /**
   * Map CreateUserRequest DTO to User entity
   */
  @Mapping(target = "id", ignore = true)
  @Mapping(target = "passwordHash", ignore = true)
  @Mapping(target = "emailVerified", constant = "false")
  @Mapping(target = "lastLoginAt", ignore = true)
  @Mapping(target = "createdAt", ignore = true)
  @Mapping(target = "updatedAt", ignore = true)
  @Mapping(target = "tenantId", ignore = true)
  @Mapping(source = "role", target = "role", qualifiedByName = ["stringToRole"])
  fun toEntity(request: CreateUserRequest): User

  /**
   * Map UpdateUserRequest DTO to User entity (partial update)
   */
  @Mapping(target = "id", ignore = true)
  @Mapping(target = "email", ignore = true)
  @Mapping(target = "passwordHash", ignore = true)
  @Mapping(target = "emailVerified", ignore = true)
  @Mapping(target = "lastLoginAt", ignore = true)
  @Mapping(target = "createdAt", ignore = true)
  @Mapping(target = "updatedAt", ignore = true)
  @Mapping(target = "tenantId", ignore = true)
  @Mapping(source = "role", target = "role", qualifiedByName = ["stringToRole"])
  @Mapping(source = "status", target = "status", qualifiedByName = ["stringToStatus"])
  fun updateEntity(request: UpdateUserRequest, @MappingTarget entity: User): User

  /**
   * Map User entity to UserListItemResponse DTO
   */
  @Mapping(source = "role", target = "role", qualifiedByName = ["roleToString"])
  @Mapping(source = "status", target = "status", qualifiedByName = ["statusToString"])
  fun toListItem(user: User): UserListItemResponse

  /**
   * Map User entity to UserProfileResponse DTO
   */
  @Mapping(source = "role", target = "user.role", qualifiedByName = ["roleToString"])
  @Mapping(source = "status", target = "user.status", qualifiedByName = ["statusToString"])
  fun toProfile(user: User): UserProfileResponse

  /**
   * Map list of User entities to list of UserResponse DTOs
   */
  fun toResponseList(users: List<User>): List<UserResponse>

  /**
   * Map list of User entities to list of UserListItemResponse DTOs
   */
  fun toListItemList(users: List<User>): List<UserListItemResponse>

  /**
   * Convert UserRole enum to String
   */
  @Named("roleToString")
  fun roleToString(role: UserRole): String = role.name

  /**
   * Convert String to UserRole enum
   */
  @Named("stringToRole")
  fun stringToRole(role: String?): UserRole? = role?.let { UserRole.valueOf(it) }

  /**
   * Convert UserStatus enum to String
   */
  @Named("statusToString")
  fun statusToString(status: UserStatus): String = status.name

  /**
   * Convert String to UserStatus enum
   */
  @Named("stringToStatus")
  fun stringToStatus(status: String?): UserStatus? = status?.let { UserStatus.valueOf(it) }
}

/**
 * Manual Mapper Implementation (Alternative to MapStruct)
 *
 * Use this if you prefer manual mapping or need custom logic
 */
@Component
class UserMapperManual {

  fun toResponse(user: User): UserResponse = UserResponse(
    id = user.id,
    email = user.email,
    firstName = user.firstName,
    lastName = user.lastName,
    displayName = user.displayName,
    role = user.role.name,
    status = user.status.name,
    emailVerified = user.emailVerified,
    lastLoginAt = user.lastLoginAt,
    createdAt = user.createdAt,
    updatedAt = user.updatedAt
  )

  fun toEntity(request: CreateUserRequest): User = User(
    id = "",  // Will be generated
    email = request.email.lowercase(),
    firstName = request.firstName.trim(),
    lastName = request.lastName.trim(),
    displayName = "${request.firstName} ${request.lastName}",
    passwordHash = "",  // Will be hashed
    role = request.role?.let { UserRole.valueOf(it) } ?: UserRole.USER,
    status = UserStatus.PENDING_VERIFICATION,
    emailVerified = false,
    lastLoginAt = null,
    createdAt = java.time.LocalDateTime.now(),
    updatedAt = java.time.LocalDateTime.now(),
    tenantId = ""  // Will be set from context
  )

  fun updateEntity(request: UpdateUserRequest, entity: User): User = entity.copy(
    firstName = request.firstName?.trim() ?: entity.firstName,
    lastName = request.lastName?.trim() ?: entity.lastName,
    displayName = request.displayName ?: entity.displayName,
    role = request.role?.let { UserRole.valueOf(it) } ?: entity.role,
    status = request.status?.let { UserStatus.valueOf(it) } ?: entity.status,
    updatedAt = java.time.LocalDateTime.now()
  )

  fun toListItem(user: User): UserListItemResponse = UserListItemResponse(
    id = user.id,
    email = user.email,
    displayName = user.displayName,
    role = user.role.name,
    status = user.status.name,
    createdAt = user.createdAt
  )

  fun toResponseList(users: List<User>): List<UserResponse> = users.map { toResponse(it) }

  fun toListItemList(users: List<User>): List<UserListItemResponse> = users.map { toListItem(it) }
}
