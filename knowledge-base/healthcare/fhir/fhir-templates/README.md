# FHIR Resource Templates

This directory contains example FHIR resource templates in JSON format. These templates demonstrate proper structure and common patterns for FHIR resources.

## Available Templates

### Patient.json

Example patient resource conforming to US Core Patient profile.

**Key Elements:**

- Medical Record Number (MRN) identifier
- Official name with prefix
- Contact information (phone, email)
- Demographics (gender, birth date)
- Address
- Emergency contact
- Preferred language

### Practitioner.json

Example practitioner resource conforming to US Core Practitioner profile.

**Key Elements:**

- National Provider Identifier (NPI)
- Professional name with prefix
- Work contact information
- Medical qualifications and certifications
- Specialty (Internal Medicine)

### Observation.json

Example laboratory observation conforming to US Core Laboratory Result Observation profile.

**Key Elements:**

- LOINC code for observation type
- Numeric value with units (UCUM)
- Reference range
- Interpretation (Normal/High/Low)
- Performer reference

### Medication.json

Example medication resource with RxNorm coding.

**Key Elements:**

- RxNorm code for medication
- Dosage form (tablet)
- Active ingredients with strength
- Status (active)

## Usage

### In Kotlin

```kotlin
import ca.uhn.fhir.context.FhirContext
import org.hl7.fhir.r4.model.Patient
import java.io.File

fun loadPatientTemplate(): Patient {
    val fhirContext = FhirContext.forR4()
    val parser = fhirContext.newJsonParser()

    val templateJson = File("knowledge-base/healthcare/fhir/fhir-templates/Patient.json")
        .readText()

    return parser.parseResource(Patient::class.java, templateJson)
}

// Customize the template
fun createPatientFromTemplate(
    mrn: String,
    familyName: String,
    givenName: String
): Patient {
    val patient = loadPatientTemplate()

    // Update identifier
    patient.identifierFirstRep.value = mrn

    // Update name
    patient.nameFirstRep.apply {
        family = familyName
        given = listOf(StringType(givenName))
    }

    return patient
}
```

### Validation

All templates should validate against their respective profiles:

```kotlin
import ca.uhn.fhir.validation.FhirValidator

fun validateTemplate(resourceJson: String): Boolean {
    val fhirContext = FhirContext.forR4()
    val validator = fhirContext.newValidator()

    val resource = fhirContext.newJsonParser().parseResource(resourceJson)
    val result = validator.validateWithResult(resource)

    return result.isSuccessful
}
```

## Customization

When using these templates:

1. **Update Identifiers**: Replace example identifiers with real values
2. **Set References**: Update resource references to match your system
3. **Add Extensions**: Add any custom extensions needed
4. **Validate**: Always validate resources before sending to FHIR server
5. **Profile Conformance**: Ensure resources conform to required profiles

## Profile Conformance

All templates conform to US Core profiles:

- Patient: `http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient`
- Practitioner: `http://hl7.org/fhir/us/core/StructureDefinition/us-core-practitioner`
- Observation: `http://hl7.org/fhir/us/core/StructureDefinition/us-core-observation-lab`

## Code Systems

Templates use standard code systems:

- **LOINC**: Laboratory and clinical observations
- **SNOMED CT**: Clinical terms
- **RxNorm**: Medications
- **UCUM**: Units of measure
- **HL7 v2/v3**: Administrative codes

## References

- [FHIR R4 Specification](https://hl7.org/fhir/R4/)
- [US Core Implementation Guide](http://hl7.org/fhir/us/core/)
- [LOINC](https://loinc.org/)
- [SNOMED CT](https://www.snomed.org/)
- [RxNorm](https://www.nlm.nih.gov/research/umls/rxnorm/)
