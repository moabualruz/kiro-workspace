# FHIR Fundamentals

## Overview

Fast Healthcare Interoperability Resources (FHIR) is a modern healthcare data exchange standard developed by HL7. FHIR leverages RESTful APIs, JSON, and XML to enable seamless communication between healthcare systems. This guide covers both FHIR R4 (current stable version) and R5 (latest version with enhanced features).

## FHIR Versions

### FHIR R4 (Current Stable)

- **Status**: Normative (stable, production-ready)
- **Release Date**: December 2019
- **Use Cases**: Most production implementations
- **Key Features**:
  - Mature resource definitions
  - Extensive implementation guides
  - Wide vendor support
  - Proven in production environments

### FHIR R5 (Latest Version)

- **Status**: Released September 2023, gaining adoption
- **Key Improvements**:
  - Enhanced resource definitions
  - Better support for subscriptions (topic-based)
  - Improved terminology services
  - Enhanced search capabilities
  - Better support for bulk data operations
  - Refined security and consent models

### Migration Path R4 → R5

- Most R4 resources are compatible with R5
- Key breaking changes documented in migration guide
- Gradual adoption recommended
- Use FHIR Converter tools for transformation

## Core Concepts

### Resources

Resources are the fundamental building blocks of FHIR. Each resource represents a discrete healthcare concept:

- **Clinical**: Patient, Observation, Condition, Procedure, Medication
- **Administrative**: Organization, Practitioner, Location, Encounter
- **Financial**: Claim, Coverage, ExplanationOfBenefit
- **Infrastructure**: Bundle, OperationOutcome, CapabilityStatement

### Resource Structure

Every FHIR resource follows a consistent structure:

```json
{
  "resourceType": "Patient",
  "id": "example-123",
  "meta": {
    "versionId": "1",
    "lastUpdated": "2024-11-16T10:30:00Z",
    "profile": ["http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient"]
  },
  "identifier": [
    {
      "system": "http://hospital.example.org/patients",
      "value": "MRN-12345"
    }
  ],
  "name": [
    {
      "use": "official",
      "family": "Smith",
      "given": ["John", "Robert"]
    }
  ],
  "gender": "male",
  "birthDate": "1980-05-15"
}
```

### Data Types

FHIR defines primitive and complex data types:

**Primitive Types**:

- `string`, `boolean`, `integer`, `decimal`
- `date`, `dateTime`, `instant`, `time`
- `uri`, `url`, `canonical`, `oid`, `uuid`
- `code`, `id`, `markdown`

**Complex Types**:

- `Identifier`: Unique identifier for resources
- `HumanName`: Person's name with use and period
- `Address`: Physical/postal address
- `ContactPoint`: Phone, email, fax, etc.
- `CodeableConcept`: Coded value with text
- `Coding`: Code from a terminology system
- `Quantity`: Measured amount with unit
- `Period`: Time range with start and end
- `Reference`: Link to another resource

## RESTful API Patterns

FHIR uses standard HTTP methods for CRUD operations:

### Create (POST)

Create a new resource:

```http
POST /fhir/Patient
Content-Type: application/fhir+json

{
  "resourceType": "Patient",
  "name": [{"family": "Smith", "given": ["John"]}],
  "gender": "male",
  "birthDate": "1980-05-15"
}
```

Response:

```http
HTTP/1.1 201 Created
Location: /fhir/Patient/123
ETag: W/"1"
```

### Read (GET)

Retrieve a specific resource:

```http
GET /fhir/Patient/123
Accept: application/fhir+json
```

Response:

```json
{
  "resourceType": "Patient",
  "id": "123",
  "meta": {
    "versionId": "1",
    "lastUpdated": "2024-11-16T10:30:00Z"
  },
  "name": [{"family": "Smith", "given": ["John"]}],
  "gender": "male",
  "birthDate": "1980-05-15"
}
```

### Update (PUT)

Update an entire resource:

```http
PUT /fhir/Patient/123
Content-Type: application/fhir+json
If-Match: W/"1"

{
  "resourceType": "Patient",
  "id": "123",
  "name": [{"family": "Smith", "given": ["John", "Robert"]}],
  "gender": "male",
  "birthDate": "1980-05-15"
}
```

### Patch (PATCH)

Partial update using JSON Patch or FHIRPath Patch:

```http
PATCH /fhir/Patient/123
Content-Type: application/json-patch+json
If-Match: W/"1"

[
  {
    "op": "add",
    "path": "/telecom",
    "value": [
      {
        "system": "phone",
        "value": "555-1234",
        "use": "mobile"
      }
    ]
  }
]
```

### Delete (DELETE)

Remove a resource:

```http
DELETE /fhir/Patient/123
```

### Search (GET)

Search for resources using query parameters:

```http
GET /fhir/Patient?family=Smith&birthdate=ge1980-01-01
```

## Bundles

Bundles are containers for multiple resources, used for:

- **Transaction**: Atomic operations (all succeed or all fail)
- **Batch**: Multiple independent operations
- **Search Results**: Collection of search results
- **History**: Version history of resources
- **Document**: Clinical document composition
- **Message**: Messaging between systems

### Transaction Bundle Example

```json
{
  "resourceType": "Bundle",
  "type": "transaction",
  "entry": [
    {
      "fullUrl": "urn:uuid:patient-123",
      "resource": {
        "resourceType": "Patient",
        "name": [{"family": "Smith", "given": ["John"]}]
      },
      "request": {
        "method": "POST",
        "url": "Patient"
      }
    },
    {
      "resource": {
        "resourceType": "Observation",
        "status": "final",
        "code": {
          "coding": [{
            "system": "http://loinc.org",
            "code": "8867-4",
            "display": "Heart rate"
          }]
        },
        "subject": {
          "reference": "urn:uuid:patient-123"
        },
        "valueQuantity": {
          "value": 72,
          "unit": "beats/minute",
          "system": "http://unitsofmeasure.org",
          "code": "/min"
        }
      },
      "request": {
        "method": "POST",
        "url": "Observation"
      }
    }
  ]
}
```

## Content Formats

FHIR supports multiple serialization formats:

### JSON (Recommended)

- Most widely used
- Lightweight and web-friendly
- Easy to parse in modern languages
- Content-Type: `application/fhir+json`

### XML

- Traditional healthcare format
- More verbose than JSON
- Better schema validation
- Content-Type: `application/fhir+xml`

### RDF/Turtle

- Semantic web integration
- Linked data support
- Less common in practice
- Content-Type: `text/turtle`

## Kotlin Implementation Example

### FHIR Client Setup

```kotlin
import ca.uhn.fhir.context.FhirContext
import ca.uhn.fhir.rest.client.api.IGenericClient
import ca.uhn.fhir.rest.client.interceptor.BearerTokenAuthInterceptor
import org.hl7.fhir.r4.model.*

class FhirClientService(
    private val fhirServerUrl: String,
    private val accessToken: String
) {
    private val fhirContext: FhirContext = FhirContext.forR4()
    private val client: IGenericClient = createClient()

    private fun createClient(): IGenericClient {
        return fhirContext.newRestfulGenericClient(fhirServerUrl).apply {
            registerInterceptor(BearerTokenAuthInterceptor(accessToken))
        }
    }

    // Create a patient
    fun createPatient(patient: Patient): Patient {
        val outcome = client.create()
            .resource(patient)
            .execute()

        return outcome.resource as Patient
    }

    // Read a patient
    fun getPatient(patientId: String): Patient {
        return client.read()
            .resource(Patient::class.java)
            .withId(patientId)
            .execute()
    }

    // Update a patient
    fun updatePatient(patient: Patient): Patient {
        val outcome = client.update()
            .resource(patient)
            .execute()

        return outcome.resource as Patient
    }

    // Search for patients
    fun searchPatients(familyName: String): List<Patient> {
        val bundle = client.search<Bundle>()
            .forResource(Patient::class.java)
            .where(Patient.FAMILY.matches().value(familyName))
            .returnBundle(Bundle::class.java)
            .execute()

        return bundle.entry.map { it.resource as Patient }
    }

    // Delete a patient
    fun deletePatient(patientId: String) {
        client.delete()
            .resourceById(Patient::class.java, patientId)
            .execute()
    }
}
```

### Creating FHIR Resources

```kotlin
import org.hl7.fhir.r4.model.*
import java.util.*

object FhirResourceBuilder {

    fun buildPatient(
        familyName: String,
        givenNames: List<String>,
        gender: Enumerations.AdministrativeGender,
        birthDate: Date,
        mrn: String,
        system: String = "http://hospital.example.org/patients"
    ): Patient {
        return Patient().apply {
            // Add identifier (MRN)
            addIdentifier(
                Identifier().apply {
                    this.system = system
                    value = mrn
                    use = Identifier.IdentifierUse.OFFICIAL
                }
            )

            // Add name
            addName(
                HumanName().apply {
                    use = HumanName.NameUse.OFFICIAL
                    family = familyName
                    givenNames.forEach { addGiven(it) }
                }
            )

            // Set gender and birth date
            this.gender = gender
            this.birthDate = birthDate

            // Set active status
            active = true
        }
    }

    fun buildObservation(
        patientReference: Reference,
        loincCode: String,
        loincDisplay: String,
        value: Double,
        unit: String,
        ucumCode: String
    ): Observation {
        return Observation().apply {
            status = Observation.ObservationStatus.FINAL
            subject = patientReference

            // Set observation code (LOINC)
            code = CodeableConcept().apply {
                addCoding(
                    Coding().apply {
                        system = "http://loinc.org"
                        code = loincCode
                        display = loincDisplay
                    }
                )
            }

            // Set value
            value = Quantity().apply {
                this.value = value.toBigDecimal()
                this.unit = unit
                system = "http://unitsofmeasure.org"
                code = ucumCode
            }

            // Set effective date/time
            effective = DateTimeType(Date())
        }
    }
}
```

### Transaction Bundle Example

```kotlin
fun createPatientWithObservations(
    patient: Patient,
    observations: List<Observation>
): Bundle {
    val bundle = Bundle().apply {
        type = Bundle.BundleType.TRANSACTION
    }

    // Add patient entry
    val patientUuid = "urn:uuid:${UUID.randomUUID()}"
    bundle.addEntry().apply {
        fullUrl = patientUuid
        resource = patient
        request = Bundle.BundleEntryRequestComponent().apply {
            method = Bundle.HTTPVerb.POST
            url = "Patient"
        }
    }

    // Add observation entries
    observations.forEach { observation ->
        // Update subject reference to use temporary UUID
        observation.subject = Reference(patientUuid)

        bundle.addEntry().apply {
            resource = observation
            request = Bundle.BundleEntryRequestComponent().apply {
                method = Bundle.HTTPVerb.POST
                url = "Observation"
            }
        }
    }

    return bundle
}

// Usage
fun example() {
    val fhirClient = FhirClientService(
        fhirServerUrl = "https://fhir.example.org/r4",
        accessToken = "your-access-token"
    )

    val patient = FhirResourceBuilder.buildPatient(
        familyName = "Smith",
        givenNames = listOf("John", "Robert"),
        gender = Enumerations.AdministrativeGender.MALE,
        birthDate = Date(),
        mrn = "MRN-12345"
    )

    val heartRate = FhirResourceBuilder.buildObservation(
        patientReference = Reference(), // Will be set in bundle
        loincCode = "8867-4",
        loincDisplay = "Heart rate",
        value = 72.0,
        unit = "beats/minute",
        ucumCode = "/min"
    )

    val bundle = createPatientWithObservations(patient, listOf(heartRate))

    // Execute transaction
    val result = fhirClient.client.transaction().withBundle(bundle).execute()
    println("Transaction completed: ${result.entry.size} resources created")
}
```

## Best Practices

### 1. Use Appropriate FHIR Version

- **R4**: For production systems requiring stability
- **R5**: For new projects wanting latest features
- Consider vendor support and ecosystem maturity

### 2. Follow the 80/20 Rule

- FHIR covers 80% of use cases with core resources
- Use extensions for the remaining 20%
- Avoid over-profiling

### 3. Implement Proper Error Handling

```kotlin
fun safeGetPatient(patientId: String): Patient? {
    return try {
        client.read()
            .resource(Patient::class.java)
            .withId(patientId)
            .execute()
    } catch (e: ResourceNotFoundException) {
        logger.warn("Patient not found: $patientId")
        null
    } catch (e: FhirClientConnectionException) {
        logger.error("FHIR server connection error", e)
        throw ServiceUnavailableException("FHIR server unavailable")
    }
}
```

### 4. Use Bundles for Batch Operations

- Reduce network overhead
- Ensure atomicity with transactions
- Improve performance

### 5. Implement Pagination

```kotlin
fun searchAllPatients(familyName: String): List<Patient> {
    val patients = mutableListOf<Patient>()
    var bundle: Bundle? = client.search<Bundle>()
        .forResource(Patient::class.java)
        .where(Patient.FAMILY.matches().value(familyName))
        .count(50) // Page size
        .returnBundle(Bundle::class.java)
        .execute()

    while (bundle != null) {
        patients.addAll(bundle.entry.map { it.resource as Patient })

        // Get next page
        bundle = if (bundle.link.any { it.relation == "next" }) {
            client.loadPage().next(bundle).execute()
        } else {
            null
        }
    }

    return patients
}
```

## References

- [FHIR R4 Specification](https://hl7.org/fhir/R4/)
- [FHIR R5 Specification](https://hl7.org/fhir/R5/)
- [HAPI FHIR Documentation](https://hapifhir.io/)
- [HL7 FHIR Implementation Guide Registry](https://www.fhir.org/guides/registry/)
- [FHIR RESTful API](https://www.hl7.org/fhir/http.html)
