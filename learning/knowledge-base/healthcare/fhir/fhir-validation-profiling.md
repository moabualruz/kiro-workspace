# FHIR Validation and Profiling

## Overview

FHIR validation ensures that resources conform to the FHIR specification and any additional constraints defined in profiles. Profiling allows you to customize FHIR resources for specific use cases while maintaining interoperability.

## Validation

### What is Validation?

Validation checks that a FHIR resource:

- Has correct structure (valid JSON/XML)
- Contains required elements
- Uses valid data types
- Follows cardinality rules
- Uses valid code systems and value sets
- Conforms to specified profiles

### Validation Levels

1. **Structure Validation**: Valid JSON/XML syntax
2. **Schema Validation**: Conforms to FHIR schema
3. **Profile Validation**: Conforms to specific profiles
4. **Terminology Validation**: Uses valid codes from value sets
5. **Business Rule Validation**: Custom business logic

## FHIR Validator Tools

### Official HL7 Validator

The official FHIR validator from HL7:

```bash
# Download validator
wget https://github.com/hapifhir/org.hl7.fhir.core/releases/latest/download/validator_cli.jar

# Validate a resource
java -jar validator_cli.jar patient.json -version 4.0.1

# Validate against a profile
java -jar validator_cli.jar patient.json \
  -version 4.0.1 \
  -ig hl7.fhir.us.core \
  -profile http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient
```

### HAPI FHIR Validator

HAPI FHIR provides a comprehensive validation framework.

#### Kotlin Implementation

```kotlin
import ca.uhn.fhir.context.FhirContext
import ca.uhn.fhir.context.support.DefaultProfileValidationSupport
import ca.uhn.fhir.context.support.IValidationSupport
import ca.uhn.fhir.validation.FhirValidator
import ca.uhn.fhir.validation.ValidationResult
import org.hl7.fhir.common.hapi.validation.support.*
import org.hl7.fhir.common.hapi.validation.validator.FhirInstanceValidator
import org.hl7.fhir.r4.model.Resource

class FhirValidationService {
    private val fhirContext: FhirContext = FhirContext.forR4()
    private val validator: FhirValidator = createValidator()

    private fun createValidator(): FhirValidator {
        // Create validation support chain
        val validationSupportChain = ValidationSupportChain(
            DefaultProfileValidationSupport(fhirContext),
            InMemoryTerminologyServerValidationSupport(fhirContext),
            CommonCodeSystemsTerminologyService(fhirContext),
            SnapshotGeneratingValidationSupport(fhirContext)
        )

        // Create validator
        val validator = fhirContext.newValidator()

        // Add instance validator module
        val instanceValidator = FhirInstanceValidator(validationSupportChain)
        validator.registerValidatorModule(instanceValidator)

        return validator
    }

    fun validateResource(resource: Resource): ValidationResult {
        return validator.validateWithResult(resource)
    }

    fun validateResourceWithProfile(
        resource: Resource,
        profileUrl: String
    ): ValidationResult {
        // Set profile on resource meta
        resource.meta.addProfile(profileUrl)
        return validator.validateWithResult(resource)
    }

    fun printValidationResult(result: ValidationResult) {
        if (result.isSuccessful) {
            println("✓ Validation successful")
        } else {
            println("✗ Validation failed")
            result.messages.forEach { message ->
                val severity = message.severity.name
                val location = message.locationString
                val msg = message.message
                println("  [$severity] $location: $msg")
            }
        }
    }
}

// Usage
fun example() {
    val validationService = FhirValidationService()

    val patient = Patient().apply {
        // Missing required elements
        addName(HumanName().apply {
            family = "Smith"
        })
    }

    val result = validationService.validateResource(patient)
    validationService.printValidationResult(result)
}
```

### Custom Validation Rules

```kotlin
import ca.uhn.fhir.validation.IValidatorModule
import ca.uhn.fhir.validation.ResultSeverityEnum
import ca.uhn.fhir.validation.SingleValidationMessage
import ca.uhn.fhir.validation.ValidationContext
import org.hl7.fhir.r4.model.Patient

class CustomPatientValidator : IValidatorModule {

    override fun validateResource(theCtx: ValidationContext<*>) {
        val resource = theCtx.resource

        if (resource is Patient) {
            validatePatient(resource, theCtx)
        }
    }

    private fun validatePatient(patient: Patient, ctx: ValidationContext<*>) {
        // Rule: Patient must have at least one identifier
        if (patient.identifier.isEmpty()) {
            ctx.addValidationMessage(
                SingleValidationMessage().apply {
                    severity = ResultSeverityEnum.ERROR
                    message = "Patient must have at least one identifier"
                    locationString = "Patient"
                }
            )
        }

        // Rule: Patient must have active status set
        if (!patient.hasActive()) {
            ctx.addValidationMessage(
                SingleValidationMessage().apply {
                    severity = ResultSeverityEnum.WARNING
                    message = "Patient should have active status set"
                    locationString = "Patient.active"
                }
            )
        }

        // Rule: If email is provided, it must be valid format
        patient.telecom
            .filter { it.system == ContactPoint.ContactPointSystem.EMAIL }
            .forEach { telecom ->
                if (!isValidEmail(telecom.value)) {
                    ctx.addValidationMessage(
                        SingleValidationMessage().apply {
                            severity = ResultSeverityEnum.ERROR
                            message = "Invalid email format: ${telecom.value}"
                            locationString = "Patient.telecom"
                        }
                    )
                }
            }
    }

    private fun isValidEmail(email: String): Boolean {
        return email.matches(Regex("^[A-Za-z0-9+_.-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,}$"))
    }
}

// Register custom validator
fun createValidatorWithCustomRules(): FhirValidator {
    val fhirContext = FhirContext.forR4()
    val validator = fhirContext.newValidator()

    // Add custom validator
    validator.registerValidatorModule(CustomPatientValidator())

    return validator
}
```

## Profiling

### What is a Profile?

A profile (StructureDefinition) defines constraints on a FHIR resource:

- Make optional elements required
- Restrict cardinality (e.g., 0..* to 1..1)
- Constrain value sets
- Add extensions
- Provide additional documentation

### Creating a Profile

```kotlin
import org.hl7.fhir.r4.model.*

object ProfileBuilder {

    fun createUsPatientProfile(): StructureDefinition {
        return StructureDefinition().apply {
            url = "http://example.org/fhir/StructureDefinition/us-patient"
            name = "USPatientProfile"
            title = "US Patient Profile"
            status = Enumerations.PublicationStatus.DRAFT
            kind = StructureDefinition.StructureDefinitionKind.RESOURCE
            abstract = false
            type = "Patient"
            baseDefinition = "http://hl7.org/fhir/StructureDefinition/Patient"
            derivation = StructureDefinition.TypeDerivationRule.CONSTRAINT

            // Add differential (constraints)
            differential = StructureDefinition.StructureDefinitionDifferentialComponent().apply {
                // Make identifier required (1..*)
                addElement(
                    ElementDefinition().apply {
                        id = "Patient.identifier"
                        path = "Patient.identifier"
                        min = 1
                        mustSupport = true
                    }
                )

                // Make name required (1..*)
                addElement(
                    ElementDefinition().apply {
                        id = "Patient.name"
                        path = "Patient.name"
                        min = 1
                        mustSupport = true
                    }
                )

                // Make gender required (1..1)
                addElement(
                    ElementDefinition().apply {
                        id = "Patient.gender"
                        path = "Patient.gender"
                        min = 1
                        max = "1"
                        mustSupport = true
                    }
                )

                // Make birthDate required (1..1)
                addElement(
                    ElementDefinition().apply {
                        id = "Patient.birthDate"
                        path = "Patient.birthDate"
                        min = 1
                        max = "1"
                        mustSupport = true
                    }
                )

                // Constrain identifier type to MRN only
                addElement(
                    ElementDefinition().apply {
                        id = "Patient.identifier.type"
                        path = "Patient.identifier.type"
                        binding = ElementDefinition.ElementDefinitionBindingComponent().apply {
                            strength = Enumerations.BindingStrength.REQUIRED
                            valueSet = "http://example.org/fhir/ValueSet/patient-identifier-types"
                        }
                    }
                )
            }
        }
    }
}
```

### Common Profile Patterns

#### Making Elements Required

```kotlin
// Make telecom required (at least one contact point)
ElementDefinition().apply {
    id = "Patient.telecom"
    path = "Patient.telecom"
    min = 1  // At least one
    mustSupport = true
}
```

#### Restricting Cardinality

```kotlin
// Allow only one address
ElementDefinition().apply {
    id = "Patient.address"
    path = "Patient.address"
    min = 0
    max = "1"  // Maximum one
}
```

#### Constraining Value Sets

```kotlin
// Restrict marital status to specific codes
ElementDefinition().apply {
    id = "Patient.maritalStatus"
    path = "Patient.maritalStatus"
    binding = ElementDefinition.ElementDefinitionBindingComponent().apply {
        strength = Enumerations.BindingStrength.REQUIRED
        valueSet = "http://example.org/fhir/ValueSet/marital-status"
        description = "Allowed marital status codes"
    }
}
```

#### Adding Extensions

```kotlin
// Add race extension
ElementDefinition().apply {
    id = "Patient.extension:race"
    path = "Patient.extension"
    sliceName = "race"
    min = 0
    max = "1"
    type = listOf(
        ElementDefinition.TypeRefComponent().apply {
            code = "Extension"
            profile = listOf(
                CanonicalType("http://hl7.org/fhir/us/core/StructureDefinition/us-core-race")
            )
        }
    )
}
```

## US Core Profiles

US Core defines profiles for common US healthcare use cases.

### Validating Against US Core

```kotlin
import ca.uhn.fhir.context.support.IValidationSupport
import org.hl7.fhir.common.hapi.validation.support.NpmPackageValidationSupport

class UsCoreValidationService {
    private val fhirContext = FhirContext.forR4()
    private val validator = createUsCoreValidator()

    private fun createUsCoreValidator(): FhirValidator {
        // Load US Core package
        val npmPackageSupport = NpmPackageValidationSupport(fhirContext)
        npmPackageSupport.loadPackageFromClasspath("classpath:package/hl7.fhir.us.core-5.0.1.tgz")

        // Create validation support chain
        val validationSupportChain = ValidationSupportChain(
            npmPackageSupport,
            DefaultProfileValidationSupport(fhirContext),
            InMemoryTerminologyServerValidationSupport(fhirContext),
            CommonCodeSystemsTerminologyService(fhirContext),
            SnapshotGeneratingValidationSupport(fhirContext)
        )

        // Create validator
        val validator = fhirContext.newValidator()
        val instanceValidator = FhirInstanceValidator(validationSupportChain)
        validator.registerValidatorModule(instanceValidator)

        return validator
    }

    fun validateUsCorePatient(patient: Patient): ValidationResult {
        patient.meta.addProfile(
            "http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient"
        )
        return validator.validateWithResult(patient)
    }

    fun validateUsCoreObservation(observation: Observation): ValidationResult {
        observation.meta.addProfile(
            "http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-lab"
        )
        return validator.validateWithResult(observation)
    }
}
```

### Creating US Core Compliant Resources

```kotlin
fun createUsCorePatient(
    mrn: String,
    familyName: String,
    givenNames: List<String>,
    gender: Enumerations.AdministrativeGender,
    birthDate: Date
): Patient {
    return Patient().apply {
        // Add US Core profile
        meta.addProfile(
            "http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient"
        )

        // Required: identifier (MRN)
        addIdentifier(
            Identifier().apply {
                use = Identifier.IdentifierUse.OFFICIAL
                type = CodeableConcept().apply {
                    addCoding(
                        Coding().apply {
                            system = "http://terminology.hl7.org/CodeSystem/v2-0203"
                            code = "MR"
                            display = "Medical Record Number"
                        }
                    )
                }
                system = "http://hospital.example.org/patients"
                value = mrn
            }
        )

        // Required: name
        addName(
            HumanName().apply {
                use = HumanName.NameUse.OFFICIAL
                family = familyName
                givenNames.forEach { addGiven(it) }
            }
        )

        // Required: gender
        this.gender = gender

        // Required: birthDate (US Core requires this)
        this.birthDate = birthDate

        // Required: active status
        active = true
    }
}
```

## Validation in CI/CD Pipeline

### Gradle Task for Validation

```kotlin
// build.gradle.kts
tasks.register("validateFhirResources") {
    doLast {
        val validator = FhirValidationService()
        val resourcesDir = file("src/main/resources/fhir")
        val parser = FhirContext.forR4().newJsonParser()

        var hasErrors = false

        resourcesDir.walk()
            .filter { it.extension == "json" }
            .forEach { file ->
                println("Validating: ${file.name}")
                val resource = parser.parseResource(file.readText()) as Resource
                val result = validator.validateResource(resource)

                if (!result.isSuccessful) {
                    hasErrors = true
                    println("  ✗ Validation failed")
                    result.messages.forEach { message ->
                        println("    [${message.severity}] ${message.message}")
                    }
                } else {
                    println("  ✓ Valid")
                }
            }

        if (hasErrors) {
            throw GradleException("FHIR resource validation failed")
        }
    }
}
```

## Best Practices

### 1. Validate Early and Often

Validate resources before sending to server:

```kotlin
fun createAndValidatePatient(patient: Patient): Patient {
    val validator = FhirValidationService()
    val result = validator.validateResource(patient)

    if (!result.isSuccessful) {
        throw IllegalArgumentException(
            "Invalid patient: ${result.messages.joinToString { it.message }}"
        )
    }

    return fhirClient.create().resource(patient).execute().resource as Patient
}
```

### 2. Use Appropriate Validation Levels

- **Development**: Strict validation with warnings
- **Production**: Error-level validation only
- **Testing**: Full validation including terminology

### 3. Cache Validation Support

```kotlin
object ValidationSupportCache {
    private val validationSupport: IValidationSupport by lazy {
        createValidationSupport()
    }

    fun get(): IValidationSupport = validationSupport

    private fun createValidationSupport(): IValidationSupport {
        // Expensive operation - cache it
        val fhirContext = FhirContext.forR4()
        return ValidationSupportChain(
            DefaultProfileValidationSupport(fhirContext),
            InMemoryTerminologyServerValidationSupport(fhirContext),
            CommonCodeSystemsTerminologyService(fhirContext)
        )
    }
}
```

### 4. Document Profile Requirements

Always document what profiles your system supports and their requirements.

### 5. Test Profile Conformance

```kotlin
@Test
fun `patient should conform to US Core profile`() {
    val patient = createUsCorePatient(
        mrn = "MRN-123",
        familyName = "Smith",
        givenNames = listOf("John"),
        gender = Enumerations.AdministrativeGender.MALE,
        birthDate = Date()
    )

    val validator = UsCoreValidationService()
    val result = validator.validateUsCorePatient(patient)

    assertTrue(result.isSuccessful, "Patient should conform to US Core profile")
}
```

## Validation Tools and Services

### Online Validators

- **FHIR Validator**: <https://validator.fhir.org/>
- **Inferno**: <https://inferno.healthit.gov/>
- **Touchstone**: <https://touchstone.aegis.net/>

### Libraries

- **HAPI FHIR Validator**: Java/Kotlin
- **fhir.js**: JavaScript
- **fhirclient.py**: Python
- **firely-net-sdk**: .NET

## References

- [FHIR Validation](https://hl7.org/fhir/R4/validation.html)
- [FHIR Profiling](https://hl7.org/fhir/R4/profiling.html)
- [HAPI FHIR Validation](https://hapifhir.io/hapi-fhir/docs/validation/introduction.html)
- [US Core Implementation Guide](http://hl7.org/fhir/us/core/)
- [Inferno Testing Tool](https://inferno.healthit.gov/)
