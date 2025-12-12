# FHIR Resource Validation Contract Testing

This directory contains templates for implementing FHIR resource validation contract testing for healthcare applications.

## Overview

FHIR resource validation ensures:

- **Resource Conformance**: Resources conform to FHIR specifications
- **Profile Compliance**: Resources match defined profiles
- **Data Integrity**: Required fields are present and correct
- **Interoperability**: Resources can be exchanged between systems

## Key Concepts

### FHIR Resources

FHIR (Fast Healthcare Interoperability Resources) defines standard healthcare data structures:

- **Patient**: Individual receiving healthcare
- **Practitioner**: Healthcare provider
- **Organization**: Healthcare organization
- **Observation**: Clinical measurement or assessment
- **Medication**: Substance used for treatment
- **Encounter**: Interaction between patient and provider

### Resource Validation

Validation ensures:

- **Required fields**: All required fields are present
- **Data types**: Fields have correct data types
- **Cardinality**: Fields have correct number of values
- **Terminology**: Coded values use correct code systems
- **References**: References point to valid resources

## Files

- `fhir-resource-validation.kt` - FHIR resource validation tests
- `fhir-profile-contract.kt` - FHIR profile contract tests
- `fhir-capability-statement-test.kt` - CapabilityStatement validation

## Getting Started

### 1. Add Dependencies

```gradle
dependencies {
    testImplementation 'ca.uhn.hapi.fhir:hapi-fhir-structures-r4:6.8.0'
    testImplementation 'ca.uhn.hapi.fhir:hapi-fhir-validation-resources-r4:6.8.0'
}
```

### 2. Write Resource Validation Tests

```kotlin
class FHIRResourceValidationTest {
    @Test
    fun testPatientResourceValidation() {
        val patient = Patient().apply {
            id = "patient-123"
            addName(HumanName().apply {
                given(listOf(StringType("John")))
                family = "Doe"
            })
            birthDateElement = DateType("1980-01-15")
        }

        val result = validator.validateWithResult(patient)
        assert(result.isSuccessful)
    }
}
```

### 3. Run Tests

```bash
./gradlew test -k FHIRResourceValidation
```

## FHIR Resources

### Patient

```kotlin
val patient = Patient().apply {
    id = "patient-123"
    addName(HumanName().apply {
        given(listOf(StringType("John")))
        family = "Doe"
    })
    birthDateElement = DateType("1980-01-15")
    gender = Enumerations.AdministrativeGender.MALE
    active = true
}
```

### Observation

```kotlin
val observation = Observation().apply {
    id = "obs-456"
    status = Observation.ObservationStatus.FINAL
    code = CodeableConcept(Coding(
        "http://loinc.org",
        "8480-6",
        "Systolic blood pressure"
    ))
    subject = Reference("Patient/patient-123")
    valueQuantity = Quantity().apply {
        value = 120.0
        unit = "mmHg"
    }
}
```

### Medication

```kotlin
val medication = Medication().apply {
    id = "med-789"
    code = CodeableConcept(Coding(
        "http://www.nlm.nih.gov/research/umls/rxnorm",
        "1049502",
        "Metformin 500 MG Oral Tablet"
    ))
    status = Medication.MedicationStatus.ACTIVE
}
```

### Encounter

```kotlin
val encounter = Encounter().apply {
    id = "enc-101"
    status = Encounter.EncounterStatus.FINISHED
    classElement = Coding(
        "http://terminology.hl7.org/CodeSystem/v3-ActCode",
        "AMB",
        "Ambulatory"
    )
    subject = Reference("Patient/patient-123")
}
```

### Practitioner

```kotlin
val practitioner = Practitioner().apply {
    id = "prac-202"
    addName(HumanName().apply {
        given(listOf(StringType("Jane")))
        family = "Smith"
    })
    active = true
}
```

### Organization

```kotlin
val organization = Organization().apply {
    id = "org-303"
    name = "Example Healthcare System"
    active = true
}
```

## FHIR Profiles

Define custom profiles for your use cases:

```json
{
  "resourceType": "StructureDefinition",
  "id": "patient-profile",
  "name": "PatientProfile",
  "baseDefinition": "http://hl7.org/fhir/StructureDefinition/Patient",
  "type": "Patient",
  "differential": {
    "element": [
      {
        "id": "Patient.name",
        "path": "Patient.name",
        "min": 1,
        "max": "*"
      },
      {
        "id": "Patient.birthDate",
        "path": "Patient.birthDate",
        "min": 1,
        "max": "1"
      }
    ]
  }
}
```

## Best Practices

### 1. Resource Design

- **Use standard resources**: Use FHIR standard resources
- **Define profiles**: Create profiles for your use cases
- **Document requirements**: Explain profile requirements
- **Version profiles**: Version profiles semantically

### 2. Validation

- **Validate early**: Validate resources before storage
- **Test error cases**: Test invalid resources
- **Verify references**: Ensure references are valid
- **Check terminology**: Verify coded values

### 3. Multi-Tenancy

- **Tenant context**: Include tenant ID in resources
- **Tenant isolation**: Verify tenant data is isolated
- **Tenant-specific profiles**: Support per-tenant variations
- **Tenant permissions**: Verify access control

Example:

```kotlin
val patient = Patient().apply {
    id = "patient-123"
    addExtension(Extension(
        "http://example.com/fhir/StructureDefinition/tenant-id",
        StringType("tenant-123")
    ))
}
```

## FHIR Terminology

### Code Systems

Common FHIR code systems:

- **LOINC**: Laboratory and clinical observations
- **SNOMED CT**: Clinical terminology
- **ICD-10**: Diagnosis codes
- **RxNorm**: Medication codes
- **CPT**: Procedure codes

Example:

```kotlin
val observation = Observation().apply {
    code = CodeableConcept(Coding(
        "http://loinc.org",
        "8480-6",
        "Systolic blood pressure"
    ))
}
```

## FHIR Serialization

### JSON Serialization

```kotlin
val parser = fhirContext.newJsonParser()
val json = parser.encodeResourceToString(patient)
```

### XML Serialization

```kotlin
val parser = fhirContext.newXmlParser()
val xml = parser.encodeResourceToString(patient)
```

### Deserialization

```kotlin
val parser = fhirContext.newJsonParser()
val patient = parser.parseResource(Patient::class.java, json)
```

## FHIR Validation

### Validate Against Profile

```kotlin
val validator = fhirContext.newValidator()
val result = validator.validateWithResult(patient)

if (result.isSuccessful) {
    println("Resource is valid")
} else {
    result.messages.forEach { message ->
        println("${message.severity}: ${message.message}")
    }
}
```

## CapabilityStatement

Define server capabilities:

```kotlin
val capabilityStatement = CapabilityStatement().apply {
    status = Enumerations.PublicationStatus.ACTIVE
    kind = CapabilityStatement.CapabilityStatementKind.INSTANCE
    
    addRest(CapabilityStatement.CapabilityStatementRestComponent().apply {
        mode = CapabilityStatement.RestfulCapabilityMode.SERVER
        
        addResource(CapabilityStatement.CapabilityStatementRestResourceComponent().apply {
            type = "Patient"
            addInteraction(CapabilityStatement.ResourceInteractionComponent().apply {
                code = CapabilityStatement.TypeRestfulInteraction.READ
            })
        })
    })
}
```

## CI/CD Integration

### GitHub Actions

```yaml
name: FHIR Resource Validation
on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Run FHIR resource validation tests
        run: ./gradlew test -k FHIRResourceValidation
```

## Troubleshooting

### Validation Fails

1. Check resource structure matches FHIR spec
2. Verify required fields are present
3. Check data types are correct
4. Review validation error messages

### Serialization Fails

1. Verify resource is valid
2. Check parser configuration
3. Verify encoding (JSON/XML)
4. Check for unsupported fields

### Reference Validation Fails

1. Verify reference format is correct
2. Check referenced resource exists
3. Verify resource type matches
4. Check for circular references

## Related Documentation

- [FHIR Specification](https://www.hl7.org/fhir/)
- [FHIR R4](https://www.hl7.org/fhir/r4/)
- [HAPI FHIR](https://hapifhir.io/)
- [US Core Profiles](https://www.hl7.org/fhir/us/core/)
- [SMART on FHIR](https://docs.smarthealthit.org/)
