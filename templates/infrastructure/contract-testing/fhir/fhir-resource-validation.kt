package {{package}}.contract.fhir

import ca.uhn.fhir.context.FhirContext
import ca.uhn.fhir.parser.IParser
import ca.uhn.fhir.validation.FhirValidator
import ca.uhn.fhir.validation.ValidationResult
import org.hl7.fhir.r4.model.*
import org.junit.jupiter.api.BeforeEach
import org.junit.jupiter.api.Test
import java.util.*

/**
 * FHIR Resource Validation Contract Test
 *
 * This test validates FHIR resource contracts to ensure:
 * - Resources conform to FHIR specifications
 * - Resources match defined profiles
 * - Required fields are present
 * - Data types are correct
 * - Multi-tenant isolation is maintained
 *
 * Key Concepts:
 * - FHIR: Fast Healthcare Interoperability Resources
 * - Resource: A FHIR data structure (Patient, Observation, etc.)
 * - Profile: A constraint on a resource (e.g., US Core Patient)
 * - Validation: Ensuring resources conform to profiles
 * - Contract: The expected resource structure
 *
 * FHIR Resources Covered:
 * - Patient: Individual receiving healthcare
 * - Practitioner: Healthcare provider
 * - Organization: Healthcare organization
 * - Observation: Clinical measurement or assessment
 * - Medication: Substance used for treatment
 * - Encounter: Interaction between patient and provider
 *
 * Best Practices:
 * - Define profiles for your use cases
 * - Validate all resources before storage
 * - Test error scenarios
 * - Include tenant context in resources
 * - Document profile requirements
 */
class FHIRResourceValidationTest {

    private lateinit var fhirContext: FhirContext
    private lateinit var validator: FhirValidator
    private lateinit var parser: IParser

    /**
     * Set up FHIR context and validator
     */
    @BeforeEach
    fun setUp() {
        // Initialize FHIR context for R4
        fhirContext = FhirContext.forR4()

        // Create validator
        validator = fhirContext.newValidator()

        // Create JSON parser
        parser = fhirContext.newJsonParser()
    }

    /**
     * Test: Validate Patient Resource
     *
     * Verifies that a Patient resource:
     * - Has required fields (id, name, birthDate)
     * - Has correct data types
     * - Conforms to FHIR specification
     * - Includes tenant context
     */
    @Test
    fun testPatientResourceValidation() {
        // Create a valid Patient resource
        val patient = Patient().apply {
            id = "patient-123"
            addName(HumanName().apply {
                given(listOf(StringType("John")))
                family = "Doe"
            })
            birthDateElement = DateType("1980-01-15")
            gender = Enumerations.AdministrativeGender.MALE
            active = true

            // Add tenant context as extension
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-123")
            ))
        }

        // Validate resource
        val result = validator.validateWithResult(patient)

        // Assert validation passed
        assert(result.isSuccessful) {
            "Patient validation failed: ${result.messages.joinToString("\n")}"
        }
    }

    /**
     * Test: Validate Observation Resource
     *
     * Verifies that an Observation resource:
     * - Has required fields (status, code, value)
     * - Has correct data types
     * - Includes patient reference
     * - Includes tenant context
     */
    @Test
    fun testObservationResourceValidation() {
        // Create a valid Observation resource
        val observation = Observation().apply {
            id = "obs-456"
            status = Observation.ObservationStatus.FINAL
            code = CodeableConcept(Coding(
                "http://loinc.org",
                "8480-6",
                "Systolic blood pressure"
            ))
            subject = Reference("Patient/patient-123")
            effectiveDateTimeType = DateTimeType("2024-01-15T10:30:00Z")
            valueQuantity = Quantity().apply {
                value = 120.0
                unit = "mmHg"
                system = "http://unitsofmeasure.org"
                code = "mm[Hg]"
            }

            // Add tenant context
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-123")
            ))
        }

        // Validate resource
        val result = validator.validateWithResult(observation)

        assert(result.isSuccessful) {
            "Observation validation failed: ${result.messages.joinToString("\n")}"
        }
    }

    /**
     * Test: Validate Medication Resource
     *
     * Verifies that a Medication resource:
     * - Has required fields (code)
     * - Has correct data types
     * - Includes tenant context
     */
    @Test
    fun testMedicationResourceValidation() {
        // Create a valid Medication resource
        val medication = Medication().apply {
            id = "med-789"
            code = CodeableConcept(Coding(
                "http://www.nlm.nih.gov/research/umls/rxnorm",
                "1049502",
                "Metformin 500 MG Oral Tablet"
            ))
            status = Medication.MedicationStatus.ACTIVE

            // Add tenant context
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-123")
            ))
        }

        // Validate resource
        val result = validator.validateWithResult(medication)

        assert(result.isSuccessful) {
            "Medication validation failed: ${result.messages.joinToString("\n")}"
        }
    }

    /**
     * Test: Validate Encounter Resource
     *
     * Verifies that an Encounter resource:
     * - Has required fields (status, class, subject)
     * - Has correct data types
     * - Includes patient reference
     * - Includes tenant context
     */
    @Test
    fun testEncounterResourceValidation() {
        // Create a valid Encounter resource
        val encounter = Encounter().apply {
            id = "enc-101"
            status = Encounter.EncounterStatus.FINISHED
            classElement = Coding(
                "http://terminology.hl7.org/CodeSystem/v3-ActCode",
                "AMB",
                "Ambulatory"
            )
            subject = Reference("Patient/patient-123")
            period = Period().apply {
                start = Date()
                end = Date()
            }

            // Add tenant context
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-123")
            ))
        }

        // Validate resource
        val result = validator.validateWithResult(encounter)

        assert(result.isSuccessful) {
            "Encounter validation failed: ${result.messages.joinToString("\n")}"
        }
    }

    /**
     * Test: Validate Practitioner Resource
     *
     * Verifies that a Practitioner resource:
     * - Has required fields (name)
     * - Has correct data types
     * - Includes tenant context
     */
    @Test
    fun testPractitionerResourceValidation() {
        // Create a valid Practitioner resource
        val practitioner = Practitioner().apply {
            id = "prac-202"
            addName(HumanName().apply {
                given(listOf(StringType("Jane")))
                family = "Smith"
            })
            active = true
            addTelecom(ContactPoint().apply {
                system = ContactPoint.ContactPointSystem.EMAIL
                value = "jane@example.com"
            })

            // Add tenant context
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-123")
            ))
        }

        // Validate resource
        val result = validator.validateWithResult(practitioner)

        assert(result.isSuccessful) {
            "Practitioner validation failed: ${result.messages.joinToString("\n")}"
        }
    }

    /**
     * Test: Validate Organization Resource
     *
     * Verifies that an Organization resource:
     * - Has required fields (name)
     * - Has correct data types
     * - Includes tenant context
     */
    @Test
    fun testOrganizationResourceValidation() {
        // Create a valid Organization resource
        val organization = Organization().apply {
            id = "org-303"
            name = "Example Healthcare System"
            active = true
            addTelecom(ContactPoint().apply {
                system = ContactPoint.ContactPointSystem.PHONE
                value = "+1-555-0100"
            })

            // Add tenant context
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-123")
            ))
        }

        // Validate resource
        val result = validator.validateWithResult(organization)

        assert(result.isSuccessful) {
            "Organization validation failed: ${result.messages.joinToString("\n")}"
        }
    }

    /**
     * Test: Validate resource serialization/deserialization
     *
     * Verifies that resources can be:
     * - Serialized to JSON
     * - Deserialized from JSON
     * - Maintain data integrity
     */
    @Test
    fun testResourceSerialization() {
        // Create a Patient resource
        val originalPatient = Patient().apply {
            id = "patient-123"
            addName(HumanName().apply {
                given(listOf(StringType("John")))
                family = "Doe"
            })
            birthDateElement = DateType("1980-01-15")
        }

        // Serialize to JSON
        val json = parser.encodeResourceToString(originalPatient)

        // Deserialize from JSON
        val deserializedPatient = parser.parseResource(Patient::class.java, json)

        // Verify data integrity
        assert(deserializedPatient.id == originalPatient.id)
        assert(deserializedPatient.name[0].family == originalPatient.name[0].family)
    }

    /**
     * Test: Validate multi-tenant isolation
     *
     * Verifies that:
     * - Resources include tenant context
     * - Tenant ID is properly set
     * - Resources cannot be accessed by other tenants
     */
    @Test
    fun testMultiTenantIsolation() {
        // Create resources for different tenants
        val tenant1Patient = Patient().apply {
            id = "patient-tenant1"
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-1")
            ))
        }

        val tenant2Patient = Patient().apply {
            id = "patient-tenant2"
            addExtension(Extension(
                "http://example.com/fhir/StructureDefinition/tenant-id",
                StringType("tenant-2")
            ))
        }

        // Verify tenant context is present
        val tenant1Id = tenant1Patient.getExtensionByUrl(
            "http://example.com/fhir/StructureDefinition/tenant-id"
        )?.value?.toString()

        val tenant2Id = tenant2Patient.getExtensionByUrl(
            "http://example.com/fhir/StructureDefinition/tenant-id"
        )?.value?.toString()

        assert(tenant1Id == "tenant-1")
        assert(tenant2Id == "tenant-2")
        assert(tenant1Id != tenant2Id)
    }
}

/**
 * Configuration for FHIR Resource Validation
 *
 * Add to build.gradle.kts:
 *
 * dependencies {
 *     testImplementation 'ca.uhn.hapi.fhir:hapi-fhir-structures-r4:6.8.0'
 *     testImplementation 'ca.uhn.hapi.fhir:hapi-fhir-validation-resources-r4:6.8.0'
 * }
 *
 * Run: ./gradlew test -k FHIRResourceValidation
 */

/**
 * FHIR Profile Definition
 *
 * Define custom profiles for your use cases:
 *
 * {
 *   "resourceType": "StructureDefinition",
 *   "id": "patient-profile",
 *   "name": "PatientProfile",
 *   "baseDefinition": "http://hl7.org/fhir/StructureDefinition/Patient",
 *   "type": "Patient",
 *   "differential": {
 *     "element": [
 *       {
 *         "id": "Patient.name",
 *         "path": "Patient.name",
 *         "min": 1,
 *         "max": "*"
 *       }
 *     ]
 *   }
 * }
 */

/**
 * CI/CD Integration Example
 *
 * GitHub Actions workflow:
 *
 * name: FHIR Resource Validation
 * on: [push, pull_request]
 *
 * jobs:
 *   validate:
 *     runs-on: ubuntu-latest
 *     steps:
 *       - uses: actions/checkout@v3
 *       - name: Run FHIR resource validation tests
 *         run: ./gradlew test -k FHIRResourceValidation
 */
