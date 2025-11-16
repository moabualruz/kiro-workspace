# FHIR Common Resources

## Overview

This guide covers the most commonly used FHIR resources in healthcare applications. Each resource represents a specific healthcare concept and follows consistent patterns for creation, validation, and usage.

## Patient Resource

The Patient resource represents demographics and administrative information about an individual receiving care.

### Key Elements

- **identifier**: Medical Record Number (MRN), SSN, etc.
- **name**: Official, usual, nickname, maiden names
- **telecom**: Phone, email, fax contact points
- **gender**: male | female | other | unknown
- **birthDate**: Date of birth
- **address**: Physical and postal addresses
- **maritalStatus**: Marital status
- **contact**: Emergency contacts, next of kin
- **communication**: Preferred languages
- **generalPractitioner**: Primary care provider

### JSON Example

```json
{
  "resourceType": "Patient",
  "id": "example-patient",
  "meta": {
    "profile": ["http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient"]
  },
  "identifier": [
    {
      "use": "official",
      "type": {
        "coding": [{
          "system": "http://terminology.hl7.org/CodeSystem/v2-0203",
          "code": "MR",
          "display": "Medical Record Number"
        }]
      },
      "system": "http://hospital.example.org/patients",
      "value": "MRN-123456"
    }
  ],
  "active": true,
  "name": [
    {
      "use": "official",
      "family": "Smith",
      "given": ["John", "Robert"],
      "prefix": ["Mr."]
    }
  ],
  "telecom": [
    {
      "system": "phone",
      "value": "555-1234",
      "use": "mobile"
    },
    {
      "system": "email",
      "value": "john.smith@example.com",
      "use": "home"
    }
  ],
  "gender": "male",
  "birthDate": "1980-05-15",
  "address": [
    {
      "use": "home",
      "type": "both",
      "line": ["123 Main Street", "Apt 4B"],
      "city": "Springfield",
      "state": "IL",
      "postalCode": "62701",
      "country": "USA"
    }
  ],
  "maritalStatus": {
    "coding": [{
      "system": "http://terminology.hl7.org/CodeSystem/v3-MaritalStatus",
      "code": "M",
      "display": "Married"
    }]
  },
  "contact": [
    {
      "relationship": [{
        "coding": [{
          "system": "http://terminology.hl7.org/CodeSystem/v2-0131",
          "code": "C",
          "display": "Emergency Contact"
        }]
      }],
      "name": {
        "family": "Smith",
        "given": ["Jane"]
      },
      "telecom": [{
        "system": "phone",
        "value": "555-5678",
        "use": "mobile"
      }]
    }
  ]
}
```

### Kotlin Implementation

```kotlin
import org.hl7.fhir.r4.model.*
import java.util.*

fun createPatient(
    mrn: String,
    familyName: String,
    givenNames: List<String>,
    gender: Enumerations.AdministrativeGender,
    birthDate: Date,
    phone: String? = null,
    email: String? = null
): Patient {
    return Patient().apply {
        // Add MRN identifier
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

        // Set active status
        active = true

        // Add name
        addName(
            HumanName().apply {
                use = HumanName.NameUse.OFFICIAL
                family = familyName
                givenNames.forEach { addGiven(it) }
            }
        )

        // Add contact information
        phone?.let {
            addTelecom(
                ContactPoint().apply {
                    system = ContactPoint.ContactPointSystem.PHONE
                    value = it
                    use = ContactPoint.ContactPointUse.MOBILE
                }
            )
        }

        email?.let {
            addTelecom(
                ContactPoint().apply {
                    system = ContactPoint.ContactPointSystem.EMAIL
                    value = it
                    use = ContactPoint.ContactPointUse.HOME
                }
            )
        }

        // Set demographics
        this.gender = gender
        this.birthDate = birthDate
    }
}
```

## Practitioner Resource

Represents a person formally involved in the care process.

### Key Elements

- **identifier**: NPI, license numbers
- **name**: Professional name
- **telecom**: Contact information
- **address**: Practice addresses
- **gender**: Gender
- **birthDate**: Date of birth
- **qualification**: Medical degrees, certifications

### Kotlin Implementation

```kotlin
fun createPractitioner(
    npi: String,
    familyName: String,
    givenNames: List<String>,
    specialty: String,
    specialtyCode: String
): Practitioner {
    return Practitioner().apply {
        // Add NPI identifier
        addIdentifier(
            Identifier().apply {
                use = Identifier.IdentifierUse.OFFICIAL
                type = CodeableConcept().apply {
                    addCoding(
                        Coding().apply {
                            system = "http://terminology.hl7.org/CodeSystem/v2-0203"
                            code = "NPI"
                            display = "National Provider Identifier"
                        }
                    )
                }
                system = "http://hl7.org/fhir/sid/us-npi"
                value = npi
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

        // Add qualification (specialty)
        addQualification(
            Practitioner.PractitionerQualificationComponent().apply {
                code = CodeableConcept().apply {
                    addCoding(
                        Coding().apply {
                            system = "http://nucc.org/provider-taxonomy"
                            code = specialtyCode
                            display = specialty
                        }
                    )
                    text = specialty
                }
            }
        )

        active = true
    }
}
```

## Organization Resource

Represents a formally or informally recognized grouping of people or organizations.

### Key Elements

- **identifier**: NPI, Tax ID
- **active**: Whether organization is active
- **type**: Hospital, clinic, insurance company, etc.
- **name**: Organization name
- **telecom**: Contact information
- **address**: Physical addresses

### Kotlin Implementation

```kotlin
fun createOrganization(
    npi: String,
    name: String,
    type: String,
    typeCode: String,
    phone: String,
    address: Address
): Organization {
    return Organization().apply {
        // Add NPI identifier
        addIdentifier(
            Identifier().apply {
                use = Identifier.IdentifierUse.OFFICIAL
                system = "http://hl7.org/fhir/sid/us-npi"
                value = npi
            }
        )

        active = true
        this.name = name

        // Set organization type
        addType(
            CodeableConcept().apply {
                addCoding(
                    Coding().apply {
                        system = "http://terminology.hl7.org/CodeSystem/organization-type"
                        code = typeCode
                        display = type
                    }
                )
            }
        )

        // Add contact information
        addTelecom(
            ContactPoint().apply {
                system = ContactPoint.ContactPointSystem.PHONE
                value = phone
                use = ContactPoint.ContactPointUse.WORK
            }
        )

        addAddress(address)
    }
}
```

## Observation Resource

Measurements and simple assertions made about a patient.

### Key Elements

- **status**: registered | preliminary | final | amended
- **category**: vital-signs, laboratory, imaging, etc.
- **code**: LOINC code for observation type
- **subject**: Reference to Patient
- **effective[x]**: When observation was made
- **value[x]**: Actual result value
- **interpretation**: High, low, normal
- **referenceRange**: Normal ranges

### Common Observation Types

#### Vital Signs

```kotlin
fun createVitalSignObservation(
    patientReference: Reference,
    loincCode: String,
    loincDisplay: String,
    value: Double,
    unit: String,
    ucumCode: String
): Observation {
    return Observation().apply {
        status = Observation.ObservationStatus.FINAL

        // Add vital signs category
        addCategory(
            CodeableConcept().apply {
                addCoding(
                    Coding().apply {
                        system = "http://terminology.hl7.org/CodeSystem/observation-category"
                        code = "vital-signs"
                        display = "Vital Signs"
                    }
                )
            }
        )

        // Set observation code (LOINC)
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = loincCode
                    display = loincDisplay
                }
            )
            text = loincDisplay
        }

        subject = patientReference

        // Set value
        value = Quantity().apply {
            this.value = value.toBigDecimal()
            this.unit = unit
            system = "http://unitsofmeasure.org"
            code = ucumCode
        }

        effective = DateTimeType(Date())
    }
}

// Usage examples
fun createCommonVitalSigns(patientRef: Reference): List<Observation> {
    return listOf(
        // Heart rate
        createVitalSignObservation(
            patientRef, "8867-4", "Heart rate",
            72.0, "beats/minute", "/min"
        ),
        // Blood pressure systolic
        createVitalSignObservation(
            patientRef, "8480-6", "Systolic blood pressure",
            120.0, "mmHg", "mm[Hg]"
        ),
        // Blood pressure diastolic
        createVitalSignObservation(
            patientRef, "8462-4", "Diastolic blood pressure",
            80.0, "mmHg", "mm[Hg]"
        ),
        // Body temperature
        createVitalSignObservation(
            patientRef, "8310-5", "Body temperature",
            98.6, "°F", "[degF]"
        ),
        // Respiratory rate
        createVitalSignObservation(
            patientRef, "9279-1", "Respiratory rate",
            16.0, "breaths/minute", "/min"
        ),
        // Oxygen saturation
        createVitalSignObservation(
            patientRef, "2708-6", "Oxygen saturation",
            98.0, "%", "%"
        )
    )
}
```

#### Laboratory Results

```kotlin
fun createLabObservation(
    patientReference: Reference,
    loincCode: String,
    loincDisplay: String,
    value: Double,
    unit: String,
    interpretation: String? = null,
    referenceRangeLow: Double? = null,
    referenceRangeHigh: Double? = null
): Observation {
    return Observation().apply {
        status = Observation.ObservationStatus.FINAL

        // Add laboratory category
        addCategory(
            CodeableConcept().apply {
                addCoding(
                    Coding().apply {
                        system = "http://terminology.hl7.org/CodeSystem/observation-category"
                        code = "laboratory"
                        display = "Laboratory"
                    }
                )
            }
        )

        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = loincCode
                    display = loincDisplay
                }
            )
        }

        subject = patientReference

        value = Quantity().apply {
            this.value = value.toBigDecimal()
            this.unit = unit
        }

        // Add interpretation if provided
        interpretation?.let {
            addInterpretation(
                CodeableConcept().apply {
                    addCoding(
                        Coding().apply {
                            system = "http://terminology.hl7.org/CodeSystem/v3-ObservationInterpretation"
                            code = it
                        }
                    )
                }
            )
        }

        // Add reference range if provided
        if (referenceRangeLow != null || referenceRangeHigh != null) {
            addReferenceRange(
                Observation.ObservationReferenceRangeComponent().apply {
                    referenceRangeLow?.let {
                        low = SimpleQuantity().apply {
                            value = it.toBigDecimal()
                            this.unit = unit
                        }
                    }
                    referenceRangeHigh?.let {
                        high = SimpleQuantity().apply {
                            value = it.toBigDecimal()
                            this.unit = unit
                        }
                    }
                }
            )
        }

        effective = DateTimeType(Date())
    }
}

// Common lab tests
fun createGlucoseObservation(patientRef: Reference, value: Double): Observation {
    return createLabObservation(
        patientReference = patientRef,
        loincCode = "2339-0",
        loincDisplay = "Glucose",
        value = value,
        unit = "mg/dL",
        interpretation = if (value > 125) "H" else if (value < 70) "L" else "N",
        referenceRangeLow = 70.0,
        referenceRangeHigh = 125.0
    )
}
```

## Medication Resource

Represents a medication for administration.

### Kotlin Implementation

```kotlin
fun createMedication(
    rxNormCode: String,
    rxNormDisplay: String,
    form: String,
    formCode: String
): Medication {
    return Medication().apply {
        // Set medication code (RxNorm)
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://www.nlm.nih.gov/research/umls/rxnorm"
                    code = rxNormCode
                    display = rxNormDisplay
                }
            )
            text = rxNormDisplay
        }

        // Set form (tablet, capsule, liquid, etc.)
        this.form = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://snomed.info/sct"
                    code = formCode
                    display = form
                }
            )
        }

        status = Medication.MedicationStatus.ACTIVE
    }
}
```

## MedicationRequest Resource

An order or request for medication.

### Kotlin Implementation

```kotlin
fun createMedicationRequest(
    patientReference: Reference,
    medicationReference: Reference,
    practitionerReference: Reference,
    dosageInstruction: String,
    frequency: String,
    duration: Int,
    durationUnit: String
): MedicationRequest {
    return MedicationRequest().apply {
        status = MedicationRequest.MedicationRequestStatus.ACTIVE
        intent = MedicationRequest.MedicationRequestIntent.ORDER

        subject = patientReference
        medication = medicationReference
        requester = practitionerReference

        // Add dosage instruction
        addDosageInstruction(
            Dosage().apply {
                text = dosageInstruction
                timing = Timing().apply {
                    repeat = Timing.TimingRepeatComponent().apply {
                        // Parse frequency (e.g., "BID" = twice daily)
                        when (frequency) {
                            "QD" -> {
                                frequency = 1
                                period = 1.toBigDecimal()
                                periodUnit = Timing.UnitsOfTime.D
                            }
                            "BID" -> {
                                frequency = 2
                                period = 1.toBigDecimal()
                                periodUnit = Timing.UnitsOfTime.D
                            }
                            "TID" -> {
                                frequency = 3
                                period = 1.toBigDecimal()
                                periodUnit = Timing.UnitsOfTime.D
                            }
                            "QID" -> {
                                frequency = 4
                                period = 1.toBigDecimal()
                                periodUnit = Timing.UnitsOfTime.D
                            }
                        }

                        // Set duration
                        this.duration = duration.toBigDecimal()
                        this.durationUnit = when (durationUnit) {
                            "days" -> Timing.UnitsOfTime.D
                            "weeks" -> Timing.UnitsOfTime.WK
                            "months" -> Timing.UnitsOfTime.MO
                            else -> Timing.UnitsOfTime.D
                        }
                    }
                }
            }
        )

        authoredOn = Date()
    }
}
```

## Encounter Resource

An interaction between a patient and healthcare provider(s).

### Kotlin Implementation

```kotlin
fun createEncounter(
    patientReference: Reference,
    practitionerReference: Reference,
    organizationReference: Reference,
    encounterClass: String,
    encounterType: String,
    encounterTypeCode: String,
    startTime: Date,
    endTime: Date? = null
): Encounter {
    return Encounter().apply {
        status = if (endTime == null) {
            Encounter.EncounterStatus.INPROGRESS
        } else {
            Encounter.EncounterStatus.FINISHED
        }

        // Set encounter class (ambulatory, emergency, inpatient, etc.)
        `class` = Coding().apply {
            system = "http://terminology.hl7.org/CodeSystem/v3-ActCode"
            code = encounterClass
        }

        // Set encounter type
        addType(
            CodeableConcept().apply {
                addCoding(
                    Coding().apply {
                        system = "http://snomed.info/sct"
                        code = encounterTypeCode
                        display = encounterType
                    }
                )
            }
        )

        subject = patientReference

        // Add participant (practitioner)
        addParticipant(
            Encounter.EncounterParticipantComponent().apply {
                individual = practitionerReference
            }
        )

        // Set service provider (organization)
        serviceProvider = organizationReference

        // Set period
        period = Period().apply {
            start = startTime
            endTime?.let { end = it }
        }
    }
}

// Common encounter types
fun createOfficeVisit(
    patientRef: Reference,
    practitionerRef: Reference,
    organizationRef: Reference,
    startTime: Date
): Encounter {
    return createEncounter(
        patientReference = patientRef,
        practitionerReference = practitionerRef,
        organizationReference = organizationRef,
        encounterClass = "AMB",
        encounterType = "Office visit",
        encounterTypeCode = "185349003",
        startTime = startTime
    )
}
```

## Best Practices

### 1. Use Standard Code Systems

- **LOINC**: Laboratory and clinical observations
- **SNOMED CT**: Clinical terms and concepts
- **RxNorm**: Medications
- **ICD-10**: Diagnoses
- **CPT**: Procedures

### 2. Always Include Required Elements

Each resource has mandatory elements that must be present for validation.

### 3. Use References Correctly

```kotlin
// Correct: Use logical reference
val patientRef = Reference("Patient/123")

// Correct: Use contained resource
val observation = Observation().apply {
    contained = listOf(patient)
    subject = Reference("#patient-1")
}
```

### 4. Validate Resources

```kotlin
import ca.uhn.fhir.validation.FhirValidator

fun validateResource(resource: Resource, validator: FhirValidator): Boolean {
    val result = validator.validateWithResult(resource)
    
    if (!result.isSuccessful) {
        result.messages.forEach { message ->
            println("${message.severity}: ${message.message}")
        }
        return false
    }
    
    return true
}
```

## References

- [FHIR Resource Index](https://hl7.org/fhir/R4/resourcelist.html)
- [US Core Implementation Guide](http://hl7.org/fhir/us/core/)
- [LOINC Code System](https://loinc.org/)
- [SNOMED CT](https://www.snomed.org/)
- [RxNorm](https://www.nlm.nih.gov/research/umls/rxnorm/)
