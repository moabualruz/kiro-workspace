# C-CDA Document Generation

## Overview

Consolidated Clinical Document Architecture (C-CDA) is an XML-based document standard for clinical summaries. This guide covers generating C-CDA documents from FHIR resources.

## C-CDA Document Types

### Common C-CDA Templates

- **Continuity of Care Document (CCD)**: Comprehensive patient summary
- **Consultation Note**: Specialist consultation documentation
- **Discharge Summary**: Hospital discharge information
- **History and Physical**: Initial patient evaluation
- **Progress Note**: Ongoing care documentation
- **Referral Note**: Patient referral information
- **Transfer Summary**: Care transition documentation

## FHIR to C-CDA Conversion

### Using C-CDA on FHIR Implementation Guide

The C-CDA on FHIR IG defines mappings between FHIR and C-CDA.

#### Composition Resource

FHIR uses the Composition resource to represent clinical documents:

```kotlin
import org.hl7.fhir.r4.model.*

fun createCcdComposition(
    patient: Reference,
    author: Reference,
    encounter: Reference?
): Composition {
    return Composition().apply {
        // Set profile
        meta.addProfile("http://hl7.org/fhir/us/ccda/StructureDefinition/CCDA-on-FHIR-Continuity-of-Care-Document")

        status = Composition.CompositionStatus.FINAL
        type = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "34133-9"
                    display = "Summarization of Episode Note"
                }
            )
        }

        subject = patient
        date = Date()
        addAuthor(author)
        title = "Continuity of Care Document"
        encounter?.let { this.encounter = it }

        // Add sections
        addSection(createAllergiesSection())
        addSection(createMedicationsSection())
        addSection(createProblemsSection())
        addSection(createProceduresSection())
        addSection(createResultsSection())
        addSection(createVitalSignsSection())
    }
}

private fun createAllergiesSection(): Composition.SectionComponent {
    return Composition.SectionComponent().apply {
        title = "Allergies and Intolerances"
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "48765-2"
                    display = "Allergies and adverse reactions Document"
                }
            )
        }
        // Add entries (references to AllergyIntolerance resources)
    }
}

private fun createMedicationsSection(): Composition.SectionComponent {
    return Composition.SectionComponent().apply {
        title = "Medications"
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "10160-0"
                    display = "History of Medication use Narrative"
                }
            )
        }
        // Add entries (references to MedicationRequest resources)
    }
}

private fun createProblemsSection(): Composition.SectionComponent {
    return Composition.SectionComponent().apply {
        title = "Problem List"
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "11450-4"
                    display = "Problem list - Reported"
                }
            )
        }
        // Add entries (references to Condition resources)
    }
}

private fun createProceduresSection(): Composition.SectionComponent {
    return Composition.SectionComponent().apply {
        title = "Procedures"
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "47519-4"
                    display = "History of Procedures Document"
                }
            )
        }
        // Add entries (references to Procedure resources)
    }
}

private fun createResultsSection(): Composition.SectionComponent {
    return Composition.SectionComponent().apply {
        title = "Results"
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "30954-2"
                    display = "Relevant diagnostic tests/laboratory data Narrative"
                }
            )
        }
        // Add entries (references to Observation resources)
    }
}

private fun createVitalSignsSection(): Composition.SectionComponent {
    return Composition.SectionComponent().apply {
        title = "Vital Signs"
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "8716-3"
                    display = "Vital signs"
                }
            )
        }
        // Add entries (references to Observation resources with vital-signs category)
    }
}
```

### Creating a Document Bundle

```kotlin
fun createCcdBundle(
    patient: Patient,
    practitioner: Practitioner,
    allergies: List<AllergyIntolerance>,
    medications: List<MedicationRequest>,
    conditions: List<Condition>,
    observations: List<Observation>
): Bundle {
    val bundle = Bundle().apply {
        type = Bundle.BundleType.DOCUMENT
        timestamp = Date()
    }

    // Create composition
    val composition = createCcdComposition(
        patient = Reference("Patient/${patient.id}"),
        author = Reference("Practitioner/${practitioner.id}"),
        encounter = null
    )

    // Add section entries
    composition.section.find { it.title == "Allergies and Intolerances" }?.let { section ->
        allergies.forEach { allergy ->
            section.addEntry(Reference("AllergyIntolerance/${allergy.id}"))
        }
    }

    composition.section.find { it.title == "Medications" }?.let { section ->
        medications.forEach { med ->
            section.addEntry(Reference("MedicationRequest/${med.id}"))
        }
    }

    composition.section.find { it.title == "Problem List" }?.let { section ->
        conditions.forEach { condition ->
            section.addEntry(Reference("Condition/${condition.id}"))
        }
    }

    composition.section.find { it.title == "Results" }?.let { section ->
        observations.filter { it.category.any { cat -> cat.codingFirstRep.code != "vital-signs" } }
            .forEach { obs ->
                section.addEntry(Reference("Observation/${obs.id}"))
            }
    }

    composition.section.find { it.title == "Vital Signs" }?.let { section ->
        observations.filter { it.category.any { cat -> cat.codingFirstRep.code == "vital-signs" } }
            .forEach { obs ->
                section.addEntry(Reference("Observation/${obs.id}"))
            }
    }

    // Add composition as first entry
    bundle.addEntry().apply {
        fullUrl = "urn:uuid:${UUID.randomUUID()}"
        resource = composition
    }

    // Add all referenced resources
    bundle.addEntry().apply {
        fullUrl = "Patient/${patient.id}"
        resource = patient
    }

    bundle.addEntry().apply {
        fullUrl = "Practitioner/${practitioner.id}"
        resource = practitioner
    }

    allergies.forEach { allergy ->
        bundle.addEntry().apply {
            fullUrl = "AllergyIntolerance/${allergy.id}"
            resource = allergy
        }
    }

    medications.forEach { med ->
        bundle.addEntry().apply {
            fullUrl = "MedicationRequest/${med.id}"
            resource = med
        }
    }

    conditions.forEach { condition ->
        bundle.addEntry().apply {
            fullUrl = "Condition/${condition.id}"
            resource = condition
        }
    }

    observations.forEach { obs ->
        bundle.addEntry().apply {
            fullUrl = "Observation/${obs.id}"
            resource = obs
        }
    }

    return bundle
}
```

### Converting FHIR Bundle to C-CDA XML

```kotlin
import ca.uhn.fhir.context.FhirContext
import java.io.File

class CcdaGenerator(private val fhirContext: FhirContext = FhirContext.forR4()) {

    fun generateCcdaXml(bundle: Bundle): String {
        // Validate bundle is a document
        require(bundle.type == Bundle.BundleType.DOCUMENT) {
            "Bundle must be of type DOCUMENT"
        }

        // Validate first entry is Composition
        require(bundle.entryFirstRep.resource is Composition) {
            "First entry must be a Composition"
        }

        // Convert to XML
        val xmlParser = fhirContext.newXmlParser()
        xmlParser.setPrettyPrint(true)
        return xmlParser.encodeResourceToString(bundle)
    }

    fun saveCcdaToFile(bundle: Bundle, filePath: String) {
        val xml = generateCcdaXml(bundle)
        File(filePath).writeText(xml)
    }
}

// Usage
fun example() {
    val generator = CcdaGenerator()

    val bundle = createCcdBundle(
        patient = patient,
        practitioner = practitioner,
        allergies = listOf(penicillinAllergy),
        medications = listOf(aspirinPrescription),
        conditions = listOf(hypertension),
        observations = listOf(bloodPressure, heartRate)
    )

    generator.saveCcdaToFile(bundle, "ccd-document.xml")
}
```

## C-CDA Conversion Libraries

### Aidbox C-CDA Converter

```kotlin
// Using Aidbox C-CDA converter API
class AidboxCcdaConverter(private val aidboxUrl: String, private val apiKey: String) {

    fun convertFhirToCcda(bundle: Bundle): String {
        val client = HttpClient.newHttpClient()
        val fhirContext = FhirContext.forR4()
        val bundleJson = fhirContext.newJsonParser().encodeResourceToString(bundle)

        val request = HttpRequest.newBuilder()
            .uri(URI.create("$aidboxUrl/\$convert-to-ccda"))
            .header("Content-Type", "application/fhir+json")
            .header("Authorization", "Bearer $apiKey")
            .POST(HttpRequest.BodyPublishers.ofString(bundleJson))
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())
        return response.body()
    }

    fun convertCcdaToFhir(ccdaXml: String): Bundle {
        val client = HttpClient.newHttpClient()

        val request = HttpRequest.newBuilder()
            .uri(URI.create("$aidboxUrl/\$convert-from-ccda"))
            .header("Content-Type", "application/xml")
            .header("Authorization", "Bearer $apiKey")
            .POST(HttpRequest.BodyPublishers.ofString(ccdaXml))
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        val fhirContext = FhirContext.forR4()
        return fhirContext.newJsonParser().parseResource(Bundle::class.java, response.body())
    }
}
```

## Best Practices

### 1. Include All Required Sections

C-CDA documents have required sections. Ensure all are present even if empty.

### 2. Use Standard Code Systems

- LOINC for document types and sections
- SNOMED CT for clinical concepts
- RxNorm for medications
- ICD-10 for diagnoses

### 3. Validate Generated Documents

```kotlin
fun validateCcdaDocument(bundle: Bundle): Boolean {
    val validator = fhirContext.newValidator()
    val result = validator.validateWithResult(bundle)

    if (!result.isSuccessful) {
        result.messages.forEach { message ->
            println("[${message.severity}] ${message.message}")
        }
        return false
    }

    return true
}
```

### 4. Handle Narrative Generation

C-CDA requires human-readable narrative for each section:

```kotlin
fun addNarrativeToSection(section: Composition.SectionComponent, entries: List<Resource>) {
    val narrative = Narrative().apply {
        status = Narrative.NarrativeStatus.GENERATED
        div = XhtmlNode().apply {
            addTag("div")
            addTag("table").apply {
                addTag("thead").apply {
                    addTag("tr").apply {
                        addTag("th").addText("Item")
                        addTag("th").addText("Details")
                    }
                }
                addTag("tbody").apply {
                    entries.forEach { entry ->
                        addTag("tr").apply {
                            addTag("td").addText(getResourceDisplay(entry))
                            addTag("td").addText(getResourceDetails(entry))
                        }
                    }
                }
            }
        }
    }
    section.text = narrative
}
```

### 5. Support Multiple C-CDA Versions

Be aware of C-CDA versions (R1.1, R2.0, R2.1) and their differences.

## References

- [C-CDA on FHIR Implementation Guide](https://build.fhir.org/ig/HL7/ccda-on-fhir/)
- [C-CDA Specification](https://www.hl7.org/implement/standards/product_brief.cfm?product_id=492)
- [Aidbox C-CDA Converter](https://www.health-samurai.io/docs/aidbox/modules/integration-toolkit/ccda-converter)
- [FHIR Composition Resource](https://hl7.org/fhir/R4/composition.html)
