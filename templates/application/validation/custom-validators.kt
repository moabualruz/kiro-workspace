package {{PACKAGE_NAME}}.application.validation

import jakarta.validation.Constraint
import jakarta.validation.ConstraintValidator
import jakarta.validation.ConstraintValidatorContext
import jakarta.validation.Payload
import kotlin.reflect.KClass

/**
 * Strong Password Validator
 *
 * Validates that password meets security requirements:
 * - At least 12 characters
 * - Contains uppercase letter
 * - Contains lowercase letter
 * - Contains digit
 * - Contains special character
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [StrongPasswordValidator::class])
annotation class StrongPassword(
  val message: String = "Password must be at least 12 characters with uppercase, lowercase, number, and special character",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class StrongPasswordValidator : ConstraintValidator<StrongPassword, String> {
  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true

    val hasMinLength = value.length >= 12
    val hasUpperCase = value.any { it.isUpperCase() }
    val hasLowerCase = value.any { it.isLowerCase() }
    val hasDigit = value.any { it.isDigit() }
    val hasSpecialChar = value.any { !it.isLetterOrDigit() }

    return hasMinLength && hasUpperCase && hasLowerCase && hasDigit && hasSpecialChar
  }
}

/**
 * Valid Email Domain Validator
 *
 * Validates that email domain is not from a disposable email service
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [ValidEmailDomainValidator::class])
annotation class ValidEmailDomain(
  val message: String = "Email domain is not allowed",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class ValidEmailDomainValidator : ConstraintValidator<ValidEmailDomain, String> {
  private val disposableDomains = setOf(
    "tempmail.com",
    "guerrillamail.com",
    "mailinator.com",
    "10minutemail.com",
    "throwaway.email"
  )

  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true

    val domain = value.substringAfterLast("@").lowercase()
    return !disposableDomains.contains(domain)
  }
}

/**
 * Unique Email Validator
 *
 * Validates that email is unique within tenant
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [UniqueEmailValidator::class])
annotation class UniqueEmail(
  val message: String = "Email already exists",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class UniqueEmailValidator : ConstraintValidator<UniqueEmail, String> {
  // Inject repository or service to check uniqueness
  // This is a template - implement based on your architecture

  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true

    // TODO: Implement email uniqueness check
    // val userRepository = // get from context
    // return !userRepository.existsByEmail(value)

    return true
  }
}

/**
 * Valid Phone Number Validator
 *
 * Validates international phone number format
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [ValidPhoneNumberValidator::class])
annotation class ValidPhoneNumber(
  val message: String = "Invalid phone number format",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class ValidPhoneNumberValidator : ConstraintValidator<ValidPhoneNumber, String> {
  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true

    // International phone number format: +1-234-567-8900 or +1234567890
    val phoneRegex = "^\\+?[1-9]\\d{1,14}$".toRegex()
    return phoneRegex.matches(value)
  }
}

/**
 * Valid URL Validator
 *
 * Validates URL format
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [ValidUrlValidator::class])
annotation class ValidUrl(
  val message: String = "Invalid URL format",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class ValidUrlValidator : ConstraintValidator<ValidUrl, String> {
  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true

    return try {
      java.net.URL(value)
      true
    } catch (e: Exception) {
      false
    }
  }
}

/**
 * Valid Enum Validator
 *
 * Validates that string value is valid enum constant
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [ValidEnumValidator::class])
annotation class ValidEnum(
  val enumClass: KClass<out Enum<*>>,
  val message: String = "Invalid enum value",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class ValidEnumValidator : ConstraintValidator<ValidEnum, String> {
  private lateinit var enumClass: KClass<out Enum<*>>

  override fun initialize(annotation: ValidEnum) {
    enumClass = annotation.enumClass
  }

  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true

    return try {
      val enumConstants = enumClass.java.enumConstants
      enumConstants?.any { it.name == value } ?: false
    } catch (e: Exception) {
      false
    }
  }
}

/**
 * Valid Date Range Validator
 *
 * Validates that date is within specified range
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [ValidDateRangeValidator::class])
annotation class ValidDateRange(
  val minDaysAgo: Int = 0,
  val maxDaysInFuture: Int = 0,
  val message: String = "Date is outside valid range",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class ValidDateRangeValidator : ConstraintValidator<ValidDateRange, java.time.LocalDate> {
  private var minDaysAgo: Int = 0
  private var maxDaysInFuture: Int = 0

  override fun initialize(annotation: ValidDateRange) {
    minDaysAgo = annotation.minDaysAgo
    maxDaysInFuture = annotation.maxDaysInFuture
  }

  override fun isValid(value: java.time.LocalDate?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true

    val today = java.time.LocalDate.now()
    val minDate = today.minusDays(minDaysAgo.toLong())
    val maxDate = today.plusDays(maxDaysInFuture.toLong())

    return value in minDate..maxDate
  }
}

/**
 * No Whitespace Validator
 *
 * Validates that string contains no whitespace
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [NoWhitespaceValidator::class])
annotation class NoWhitespace(
  val message: String = "Must not contain whitespace",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class NoWhitespaceValidator : ConstraintValidator<NoWhitespace, String> {
  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true
    return !value.any { it.isWhitespace() }
  }
}

/**
 * Alphanumeric Validator
 *
 * Validates that string contains only alphanumeric characters
 */
@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [AlphanumericValidator::class])
annotation class Alphanumeric(
  val message: String = "Must contain only alphanumeric characters",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)

class AlphanumericValidator : ConstraintValidator<Alphanumeric, String> {
  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true
    return value.all { it.isLetterOrDigit() }
  }
}
