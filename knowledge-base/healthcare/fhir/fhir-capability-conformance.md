# FHIR Capability Statements and Conformance

## Overview

A CapabilityStatement describes the capabilities of a FHIR server - what resources it supports, what operations are available, and what search parameters can be used. This is essential for interoperability and helps clients understand what functionality a server provides.

## CapabilityStatement Resource

### Purpose

- **Discovery**: Clients can query `/metadata` to discover server capabilities
- **Conformance**: Declare conformance to implementation guides
- **Documentation**: Serve as API documentation
- **Validation**: Enable automated conformance testing

### Key Elements

- **status**: draft | active | retired
- **kind**: instance | capability | requirements
- **fhirVersion**: FHIR version supported
- **format**: Supported formats (json, xml)
- **rest**: RESTful capabilities
- **messaging**: Messaging capabilities
- **document**: Document capabilities

## Retrieving Capability Statement

### HTTP Request

```http
GET [base]/metadata
Accept: application/fhir+json
```

### Response Example

```json
{
  "resourceType": "CapabilityStatement",
  "status": "active",
  "date": "2024-11-16T10:00:00Z",
  "kind": "instance",
  "software": {
    "name": "Example FHIR Server",
    "version": "1.0.0"
  },
  "implementation": {
    "description": "Example Healthcare System FHIR API",
    "url": "https://fhir.example.org/r4"
  },
  "fhirVersion": "4.0.1",
  "format": ["json", "xml"],
  "rest": [
    {
      "mode": "server",
      "security": {
        "cors": true,
        "service": [
          {
            "coding": [
              {
                "system": "http://terminology.hl7.org/CodeSystem/restful-security-service",
                "code": "SMART-on-FHIR",
                "display": "SMART-on-FHIR"
              }
            ]
          }
        ]
      },
      "resource": [
        {
          "type": "Patient",
          "profile": "http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient",
          "interaction": [
            {"code": "read"},
            {"code": "search-type"},
            {"code": "create"},
            {"code": "update"}
          ],
          "versioning": "versioned",
          "readHistory": true,
          "updateCreate": false,
          "conditionalCreate": true,
          "conditionalUpdate": true,
          "conditionalDelete": "not-supported",
          "searchParam": [
            {
              "name": "family",
              "type": "string",
              "documentation": "A portion of the family name of the patient"
            },
            {
              "name": "given",
              "type": "string",
              "documentation": "A portion of the given name of the patient"
            },
            {
              "name": "identifier",
              "type": "token",
              "documentation": "A patient identifier"
            },
            {
              "name": "birthdate",
              "type": "date",
              "documentation": "The patient's date of birth"
            }
          ]
        },
        {
          "type": "Observation",
          "profile": "http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-lab",
          "interaction": [
            {"code": "read"},
            {"code": "search-type"},
            {"code": "create"}
          ],
          "searchParam": [
            {
              "name": "patient",
              "type": "reference",
              "documentation": "The patient this observation is about"
            },
            {
              "name": "category",
              "type": "token",
              "documentation": "The classification of the type of observation"
            },
            {
              "name": "code",
              "type": "token",
              "documentation": "The code of the observation type"
            },
            {
              "name": "date",
              "type": "date",
              "documentation": "Obtained date/time"
            }
          ]
        }
      ],
      "interaction": [
        {
          "code": "transaction"
        },
        {
          "code": "batch"
        },
        {
          "code": "search-system"
        }
      ]
    }
  ]
}
```

## Creating a CapabilityStatement

### Kotlin Implementation

```kotlin
import org.hl7.fhir.r4.model.*
import java.util.*

object CapabilityStatementBuilder {

    fun buildServerCapabilityStatement(
        serverName: String,
        serverVersion: String,
        serverUrl: String,
        fhirVersion: String = "4.0.1"
    ): CapabilityStatement {
        return CapabilityStatement().apply {
            status = Enumerations.PublicationStatus.ACTIVE
            date = Date()
            kind = CapabilityStatement.CapabilityStatementKind.INSTANCE

            // Software information
            software = CapabilityStatement.CapabilityStatementSoftwareComponent().apply {
                name = serverName
                version = serverVersion
            }

            // Implementation details
            implementation = CapabilityStatement.CapabilityStatementImplementationComponent().apply {
                description = "$serverName FHIR API"
                url = serverUrl
            }

            this.fhirVersion = Enumerations.FHIRVersion.fromCode(fhirVersion)

            // Supported formats
            format = listOf(
                CodeType("json"),
                CodeType("xml")
            )

            // REST capabilities
            addRest(buildRestComponent())
        }
    }

    private fun buildRestComponent(): CapabilityStatement.CapabilityStatementRestComponent {
        return CapabilityStatement.CapabilityStatementRestComponent().apply {
            mode = CapabilityStatement.RestfulCapabilityMode.SERVER

            // Security
            security = CapabilityStatement.CapabilityStatementRestSecurityComponent().apply {
                cors = true
                addService(
                    CodeableConcept().apply {
                        addCoding(
                            Coding().apply {
                                system = "http://terminology.hl7.org/CodeSystem/restful-security-service"
                                code = "SMART-on-FHIR"
                                display = "SMART-on-FHIR"
                            }
                        )
                    }
                )
                description = "OAuth2 using SMART-on-FHIR profile"
            }

            // Add resource capabilities
            addResource(buildPatientCapability())
            addResource(buildObservationCapability())
            addResource(buildMedicationRequestCapability())

            // System-level interactions
            addInteraction(
                CapabilityStatement.SystemInteractionComponent().apply {
                    code = CapabilityStatement.SystemRestfulInteraction.TRANSACTION
                }
            )
            addInteraction(
                CapabilityStatement.SystemInteractionComponent().apply {
                    code = CapabilityStatement.SystemRestfulInteraction.BATCH
                }
            )
            addInteraction(
                CapabilityStatement.SystemInteractionComponent().apply {
                    code = CapabilityStatement.SystemRestfulInteraction.SEARCHSYSTEM
                }
            )
        }
    }

    private fun buildPatientCapability(): CapabilityStatement.CapabilityStatementRestResourceComponent {
        return CapabilityStatement.CapabilityStatementRestResourceComponent().apply {
            type = "Patient"
            profile = "http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient"

            // Supported interactions
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.READ))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.SEARCHTYPE))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.CREATE))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.UPDATE))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.DELETE))

            // Versioning support
            versioning = CapabilityStatement.ResourceVersionPolicy.VERSIONED
            readHistory = true
            updateCreate = false

            // Conditional operations
            conditionalCreate = true
            conditionalUpdate = true
            conditionalDelete = CapabilityStatement.ConditionalDeleteStatus.NOTSUPPORTED

            // Search parameters
            addSearchParam(searchParam("family", "string", "A portion of the family name"))
            addSearchParam(searchParam("given", "string", "A portion of the given name"))
            addSearchParam(searchParam("identifier", "token", "A patient identifier"))
            addSearchParam(searchParam("birthdate", "date", "The patient's date of birth"))
            addSearchParam(searchParam("gender", "token", "Gender of the patient"))
            addSearchParam(searchParam("name", "string", "A portion of either family or given name"))
            addSearchParam(searchParam("email", "token", "Email address"))
            addSearchParam(searchParam("phone", "token", "Phone number"))
        }
    }

    private fun buildObservationCapability(): CapabilityStatement.CapabilityStatementRestResourceComponent {
        return CapabilityStatement.CapabilityStatementRestResourceComponent().apply {
            type = "Observation"
            profile = "http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-lab"

            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.READ))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.SEARCHTYPE))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.CREATE))

            versioning = CapabilityStatement.ResourceVersionPolicy.VERSIONED
            readHistory = true

            addSearchParam(searchParam("patient", "reference", "The patient this observation is about"))
            addSearchParam(searchParam("category", "token", "The classification of the type of observation"))
            addSearchParam(searchParam("code", "token", "The code of the observation type"))
            addSearchParam(searchParam("date", "date", "Obtained date/time"))
            addSearchParam(searchParam("value-quantity", "quantity", "The value of the observation"))

            // Search includes
            addSearchInclude("Observation:patient")
        }
    }

    private fun buildMedicationRequestCapability(): CapabilityStatement.CapabilityStatementRestResourceComponent {
        return CapabilityStatement.CapabilityStatementRestResourceComponent().apply {
            type = "MedicationRequest"
            profile = "http://hl7.org/fhir/us/core/StructureDefinition/us-core-medicationrequest"

            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.READ))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.SEARCHTYPE))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.CREATE))
            addInteraction(resourceInteraction(CapabilityStatement.TypeRestfulInteraction.UPDATE))

            versioning = CapabilityStatement.ResourceVersionPolicy.VERSIONED

            addSearchParam(searchParam("patient", "reference", "The patient for the medication request"))
            addSearchParam(searchParam("status", "token", "Status of the prescription"))
            addSearchParam(searchParam("intent", "token", "Intent of the prescription"))
            addSearchParam(searchParam("authoredon", "date", "When the prescription was written"))

            addSearchInclude("MedicationRequest:medication")
            addSearchInclude("MedicationRequest:patient")
        }
    }

    private fun resourceInteraction(
        code: CapabilityStatement.TypeRestfulInteraction
    ): CapabilityStatement.ResourceInteractionComponent {
        return CapabilityStatement.ResourceInteractionComponent().apply {
            this.code = code
        }
    }

    private fun searchParam(
        name: String,
        type: String,
        documentation: String
    ): CapabilityStatement.CapabilityStatementRestResourceSearchParamComponent {
        return CapabilityStatement.CapabilityStatementRestResourceSearchParamComponent().apply {
            this.name = name
            this.type = Enumerations.SearchParamType.fromCode(type)
            this.documentation = documentation
        }
    }
}
```

## Querying Capability Statement

### Kotlin Client Implementation

```kotlin
import ca.uhn.fhir.rest.client.api.IGenericClient
import org.hl7.fhir.r4.model.CapabilityStatement

class CapabilityStatementService(private val client: IGenericClient) {

    fun getServerCapabilities(): CapabilityStatement {
        return client.capabilities().ofType(CapabilityStatement::class.java).execute()
    }

    fun supportsResource(resourceType: String): Boolean {
        val capabilities = getServerCapabilities()
        return capabilities.rest
            .flatMap { it.resource }
            .any { it.type == resourceType }
    }

    fun supportsInteraction(
        resourceType: String,
        interaction: CapabilityStatement.TypeRestfulInteraction
    ): Boolean {
        val capabilities = getServerCapabilities()
        return capabilities.rest
            .flatMap { it.resource }
            .filter { it.type == resourceType }
            .flatMap { it.interaction }
            .any { it.code == interaction }
    }

    fun supportsSearchParameter(
        resourceType: String,
        parameterName: String
    ): Boolean {
        val capabilities = getServerCapabilities()
        return capabilities.rest
            .flatMap { it.resource }
            .filter { it.type == resourceType }
            .flatMap { it.searchParam }
            .any { it.name == parameterName }
    }

    fun getResourceProfile(resourceType: String): String? {
        val capabilities = getServerCapabilities()
        return capabilities.rest
            .flatMap { it.resource }
            .firstOrNull { it.type == resourceType }
            ?.profile
    }

    fun getSupportedFormats(): List<String> {
        val capabilities = getServerCapabilities()
        return capabilities.format.map { it.value }
    }

    fun supportsSmartOnFhir(): Boolean {
        val capabilities = getServerCapabilities()
        return capabilities.rest
            .any { rest ->
                rest.security?.service?.any { service ->
                    service.coding.any { coding ->
                        coding.code == "SMART-on-FHIR"
                    }
                } ?: false
            }
    }
}

// Usage
fun example() {
    val capabilityService = CapabilityStatementService(client)

    // Check if server supports Patient resource
    if (capabilityService.supportsResource("Patient")) {
        println("Server supports Patient resource")
    }

    // Check if server supports creating patients
    if (capabilityService.supportsInteraction(
            "Patient",
            CapabilityStatement.TypeRestfulInteraction.CREATE
        )) {
        println("Server supports creating patients")
    }

    // Check if server supports searching by family name
    if (capabilityService.supportsSearchParameter("Patient", "family")) {
        println("Server supports searching patients by family name")
    }

    // Get supported formats
    val formats = capabilityService.getSupportedFormats()
    println("Supported formats: ${formats.joinToString(", ")}")

    // Check SMART on FHIR support
    if (capabilityService.supportsSmartOnFhir()) {
        println("Server supports SMART on FHIR authorization")
    }
}
```

## Conformance Testing

### Automated Conformance Validation

```kotlin
class ConformanceValidator(private val client: IGenericClient) {

    data class ConformanceResult(
        val passed: Boolean,
        val errors: List<String>,
        val warnings: List<String>
    )

    fun validateServerConformance(
        requiredResources: List<String>,
        requiredInteractions: Map<String, List<CapabilityStatement.TypeRestfulInteraction>>,
        requiredSearchParams: Map<String, List<String>>
    ): ConformanceResult {
        val errors = mutableListOf<String>()
        val warnings = mutableListOf<String>()

        val capabilities = client.capabilities()
            .ofType(CapabilityStatement::class.java)
            .execute()

        // Check required resources
        requiredResources.forEach { resourceType ->
            if (!supportsResource(capabilities, resourceType)) {
                errors.add("Server does not support required resource: $resourceType")
            }
        }

        // Check required interactions
        requiredInteractions.forEach { (resourceType, interactions) ->
            interactions.forEach { interaction ->
                if (!supportsInteraction(capabilities, resourceType, interaction)) {
                    errors.add(
                        "Server does not support required interaction $interaction for $resourceType"
                    )
                }
            }
        }

        // Check required search parameters
        requiredSearchParams.forEach { (resourceType, params) ->
            params.forEach { param ->
                if (!supportsSearchParameter(capabilities, resourceType, param)) {
                    warnings.add(
                        "Server does not support search parameter $param for $resourceType"
                    )
                }
            }
        }

        return ConformanceResult(
            passed = errors.isEmpty(),
            errors = errors,
            warnings = warnings
        )
    }

    private fun supportsResource(
        capabilities: CapabilityStatement,
        resourceType: String
    ): Boolean {
        return capabilities.rest
            .flatMap { it.resource }
            .any { it.type == resourceType }
    }

    private fun supportsInteraction(
        capabilities: CapabilityStatement,
        resourceType: String,
        interaction: CapabilityStatement.TypeRestfulInteraction
    ): Boolean {
        return capabilities.rest
            .flatMap { it.resource }
            .filter { it.type == resourceType }
            .flatMap { it.interaction }
            .any { it.code == interaction }
    }

    private fun supportsSearchParameter(
        capabilities: CapabilityStatement,
        resourceType: String,
        parameterName: String
    ): Boolean {
        return capabilities.rest
            .flatMap { it.resource }
            .filter { it.type == resourceType }
            .flatMap { it.searchParam }
            .any { it.name == parameterName }
    }
}

// Usage
fun validateUsCore() {
    val validator = ConformanceValidator(client)

    val result = validator.validateServerConformance(
        requiredResources = listOf("Patient", "Observation", "MedicationRequest"),
        requiredInteractions = mapOf(
            "Patient" to listOf(
                CapabilityStatement.TypeRestfulInteraction.READ,
                CapabilityStatement.TypeRestfulInteraction.SEARCHTYPE
            ),
            "Observation" to listOf(
                CapabilityStatement.TypeRestfulInteraction.READ,
                CapabilityStatement.TypeRestfulInteraction.SEARCHTYPE
            )
        ),
        requiredSearchParams = mapOf(
            "Patient" to listOf("family", "given", "identifier", "birthdate"),
            "Observation" to listOf("patient", "category", "code", "date")
        )
    )

    if (result.passed) {
        println("Server conforms to requirements")
    } else {
        println("Conformance errors:")
        result.errors.forEach { println("  - $it") }
    }

    if (result.warnings.isNotEmpty()) {
        println("Warnings:")
        result.warnings.forEach { println("  - $it") }
    }
}
```

## Implementation Guide Conformance

### Declaring Conformance to US Core

```kotlin
fun buildUsCoreCap abilityStatement(): CapabilityStatement {
    return CapabilityStatementBuilder.buildServerCapabilityStatement(
        serverName = "US Core FHIR Server",
        serverVersion = "1.0.0",
        serverUrl = "https://fhir.example.org/r4"
    ).apply {
        // Add US Core conformance
        addInstantiates("http://hl7.org/fhir/us/core/CapabilityStatement/us-core-server")

        // Add implementation guide reference
        addImplementationGuide("http://hl7.org/fhir/us/core/ImplementationGuide/hl7.fhir.us.core")
    }
}
```

## Best Practices

### 1. Keep Capability Statements Updated

Update your CapabilityStatement whenever you add or remove functionality.

### 2. Be Specific About Profiles

Declare which profiles your resources conform to:

```kotlin
resource.profile = "http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient"
```

### 3. Document Search Parameters

Provide clear documentation for each search parameter:

```kotlin
searchParam("family", "string", "A portion of the family name of the patient")
```

### 4. Declare Security Mechanisms

Clearly state authentication and authorization requirements:

```kotlin
security.addService(
    CodeableConcept().apply {
        addCoding(Coding().apply {
            system = "http://terminology.hl7.org/CodeSystem/restful-security-service"
            code = "SMART-on-FHIR"
        })
    }
)
```

### 5. Use Conformance Testing Tools

- **Inferno**: FHIR conformance testing tool
- **Touchstone**: AEGIS testing service
- **Crucible**: Mitre test service

## References

- [FHIR CapabilityStatement](https://hl7.org/fhir/R4/capabilitystatement.html)
- [FHIR Conformance Testing](https://fhir.org/conformance-testing/)
- [US Core Implementation Guide](http://hl7.org/fhir/us/core/)
- [Inferno Testing Tool](https://inferno.healthit.gov/)
