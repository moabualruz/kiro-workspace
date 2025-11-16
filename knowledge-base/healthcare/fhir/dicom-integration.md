# DICOM Integration with FHIR

## Overview

Digital Imaging and Communications in Medicine (DICOM) is the standard for medical imaging. This guide covers integrating DICOM imaging systems with FHIR for comprehensive healthcare data exchange.

## DICOM Basics

### DICOM Objects

- **Study**: Collection of images from a single imaging session
- **Series**: Set of images acquired with the same technique
- **Instance**: Individual image or frame
- **Modality**: Imaging equipment type (CT, MRI, X-Ray, etc.)

### DICOM Identifiers

- **Study Instance UID**: Unique identifier for a study
- **Series Instance UID**: Unique identifier for a series
- **SOP Instance UID**: Unique identifier for an image instance
- **Accession Number**: Order identifier linking to RIS/HIS

## FHIR Resources for Imaging

### ImagingStudy Resource

Represents a DICOM study:

```kotlin
import org.hl7.fhir.r4.model.*

fun createImagingStudy(
    patient: Reference,
    studyInstanceUid: String,
    accessionNumber: String,
    modality: String,
    started: Date,
    endpoint: Reference
): ImagingStudy {
    return ImagingStudy().apply {
        status = ImagingStudy.ImagingStudyStatus.AVAILABLE
        subject = patient

        // Add study identifiers
        addIdentifier(
            Identifier().apply {
                use = Identifier.IdentifierUse.OFFICIAL
                system = "urn:dicom:uid"
                value = "urn:oid:$studyInstanceUid"
            }
        )

        addIdentifier(
            Identifier().apply {
                type = CodeableConcept().apply {
                    addCoding(
                        Coding().apply {
                            system = "http://terminology.hl7.org/CodeSystem/v2-0203"
                            code = "ACSN"
                            display = "Accession ID"
                        }
                    )
                }
                value = accessionNumber
            }
        )

        // Set study date/time
        this.started = started

        // Set number of series and instances
        numberOfSeries = 1
        numberOfInstances = 10

        // Add modality
        addModality(
            Coding().apply {
                system = "http://dicom.nema.org/resources/ontology/DCM"
                code = modality
                display = getModalityDisplay(modality)
            }
        )

        // Add endpoint (WADO-RS, DICOMweb)
        addEndpoint(endpoint)
    }
}

private fun getModalityDisplay(code: String): String {
    return when (code) {
        "CT" -> "Computed Tomography"
        "MR" -> "Magnetic Resonance"
        "US" -> "Ultrasound"
        "XR" -> "X-Ray"
        "DX" -> "Digital Radiography"
        "CR" -> "Computed Radiography"
        "MG" -> "Mammography"
        "PT" -> "Positron Emission Tomography"
        "NM" -> "Nuclear Medicine"
        else -> code
    }
}
```

### Adding Series Information

```kotlin
fun addSeriesToImagingStudy(
    imagingStudy: ImagingStudy,
    seriesInstanceUid: String,
    modality: String,
    numberOfInstances: Int,
    bodyPart: String
): ImagingStudy {
    imagingStudy.addSeries(
        ImagingStudy.ImagingStudySeriesComponent().apply {
            uid = seriesInstanceUid
            number = imagingStudy.series.size + 1

            this.modality = Coding().apply {
                system = "http://dicom.nema.org/resources/ontology/DCM"
                code = modality
            }

            this.numberOfInstances = numberOfInstances

            bodySite = Coding().apply {
                system = "http://snomed.info/sct"
                display = bodyPart
            }

            // Add instances
            for (i in 1..numberOfInstances) {
                addInstance(
                    ImagingStudy.ImagingStudySeriesInstanceComponent().apply {
                        uid = "$seriesInstanceUid.$i"
                        sopClass = Coding().apply {
                            system = "urn:ietf:rfc:3986"
                            code = "urn:oid:1.2.840.10008.5.1.4.1.1.2"  // CT Image Storage
                        }
                        number = i
                    }
                )
            }
        }
    )

    return imagingStudy
}
```

### ServiceRequest for Imaging Orders

```kotlin
fun createImagingServiceRequest(
    patient: Reference,
    practitioner: Reference,
    code: String,
    codeDisplay: String,
    accessionNumber: String
): ServiceRequest {
    return ServiceRequest().apply {
        status = ServiceRequest.ServiceRequestStatus.ACTIVE
        intent = ServiceRequest.ServiceRequestIntent.ORDER

        subject = patient
        requester = practitioner

        // Set imaging procedure code
        this.code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    this.code = code
                    display = codeDisplay
                }
            )
        }

        // Add accession number
        addIdentifier(
            Identifier().apply {
                type = CodeableConcept().apply {
                    addCoding(
                        Coding().apply {
                            system = "http://terminology.hl7.org/CodeSystem/v2-0203"
                            this.code = "ACSN"
                            display = "Accession ID"
                        }
                    )
                }
                value = accessionNumber
            }
        )

        authoredOn = Date()
    }
}
```

### DiagnosticReport for Imaging Results

```kotlin
fun createImagingDiagnosticReport(
    patient: Reference,
    imagingStudy: Reference,
    performer: Reference,
    conclusion: String
): DiagnosticReport {
    return DiagnosticReport().apply {
        status = DiagnosticReport.DiagnosticReportStatus.FINAL

        subject = patient
        addPerformer(performer)

        // Link to imaging study
        addImagingStudy(imagingStudy)

        // Set report category
        addCategory(
            CodeableConcept().apply {
                addCoding(
                    Coding().apply {
                        system = "http://terminology.hl7.org/CodeSystem/v2-0074"
                        code = "RAD"
                        display = "Radiology"
                    }
                )
            }
        )

        // Set report code
        code = CodeableConcept().apply {
            addCoding(
                Coding().apply {
                    system = "http://loinc.org"
                    code = "18748-4"
                    display = "Diagnostic imaging study"
                }
            )
        }

        // Add conclusion
        this.conclusion = conclusion

        effectiveDateTime = DateTimeType(Date())
        issued = Date().toInstant()
    }
}
```

## DICOMweb Integration

### WADO-RS (Web Access to DICOM Objects - RESTful Services)

```kotlin
import java.net.http.HttpClient
import java.net.http.HttpRequest
import java.net.http.HttpResponse
import java.net.URI

class DICOMwebClient(private val baseUrl: String) {
    private val client = HttpClient.newHttpClient()

    // Retrieve study metadata
    fun getStudyMetadata(studyInstanceUid: String): String {
        val request = HttpRequest.newBuilder()
            .uri(URI.create("$baseUrl/studies/$studyInstanceUid/metadata"))
            .header("Accept", "application/dicom+json")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())
        return response.body()
    }

    // Retrieve instance
    fun getInstance(
        studyInstanceUid: String,
        seriesInstanceUid: String,
        sopInstanceUid: String
    ): ByteArray {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(
                "$baseUrl/studies/$studyInstanceUid/series/$seriesInstanceUid/instances/$sopInstanceUid"
            ))
            .header("Accept", "application/dicom")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofByteArray())
        return response.body()
    }

    // Retrieve rendered image (JPEG)
    fun getRenderedImage(
        studyInstanceUid: String,
        seriesInstanceUid: String,
        sopInstanceUid: String
    ): ByteArray {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(
                "$baseUrl/studies/$studyInstanceUid/series/$seriesInstanceUid/instances/$sopInstanceUid/rendered"
            ))
            .header("Accept", "image/jpeg")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofByteArray())
        return response.body()
    }

    // Retrieve thumbnail
    fun getThumbnail(
        studyInstanceUid: String,
        seriesInstanceUid: String,
        sopInstanceUid: String
    ): ByteArray {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(
                "$baseUrl/studies/$studyInstanceUid/series/$seriesInstanceUid/instances/$sopInstanceUid/thumbnail"
            ))
            .header("Accept", "image/jpeg")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofByteArray())
        return response.body()
    }
}
```

### QIDO-RS (Query based on ID for DICOM Objects)

```kotlin
class DICOMQueryService(private val baseUrl: String) {
    private val client = HttpClient.newHttpClient()

    fun searchStudies(
        patientId: String? = null,
        studyDate: String? = null,
        modality: String? = null
    ): String {
        val queryParams = mutableListOf<String>()

        patientId?.let { queryParams.add("PatientID=$it") }
        studyDate?.let { queryParams.add("StudyDate=$it") }
        modality?.let { queryParams.add("ModalitiesInStudy=$it") }

        val queryString = if (queryParams.isNotEmpty()) {
            "?" + queryParams.joinToString("&")
        } else {
            ""
        }

        val request = HttpRequest.newBuilder()
            .uri(URI.create("$baseUrl/studies$queryString"))
            .header("Accept", "application/dicom+json")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())
        return response.body()
    }

    fun searchSeries(studyInstanceUid: String, modality: String? = null): String {
        val queryString = modality?.let { "?Modality=$it" } ?: ""

        val request = HttpRequest.newBuilder()
            .uri(URI.create("$baseUrl/studies/$studyInstanceUid/series$queryString"))
            .header("Accept", "application/dicom+json")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())
        return response.body()
    }
}
```

## DICOM to FHIR Conversion

### Converting DICOM Study to ImagingStudy

```kotlin
import org.dcm4che3.data.Attributes
import org.dcm4che3.data.Tag
import org.dcm4che3.io.DicomInputStream
import java.io.File

class DicomToFhirConverter {

    fun convertDicomToImagingStudy(dicomFile: File, patientRef: Reference): ImagingStudy {
        val attributes = readDicomAttributes(dicomFile)

        return ImagingStudy().apply {
            status = ImagingStudy.ImagingStudyStatus.AVAILABLE
            subject = patientRef

            // Study Instance UID
            val studyUid = attributes.getString(Tag.StudyInstanceUID)
            addIdentifier(
                Identifier().apply {
                    system = "urn:dicom:uid"
                    value = "urn:oid:$studyUid"
                }
            )

            // Accession Number
            attributes.getString(Tag.AccessionNumber)?.let { accession ->
                addIdentifier(
                    Identifier().apply {
                        type = CodeableConcept().apply {
                            addCoding(
                                Coding().apply {
                                    system = "http://terminology.hl7.org/CodeSystem/v2-0203"
                                    code = "ACSN"
                                }
                            )
                        }
                        value = accession
                    }
                )
            }

            // Study Date/Time
            attributes.getDate(Tag.StudyDateAndTime)?.let {
                started = it
            }

            // Modality
            attributes.getString(Tag.Modality)?.let { modality ->
                addModality(
                    Coding().apply {
                        system = "http://dicom.nema.org/resources/ontology/DCM"
                        code = modality
                    }
                )
            }

            // Description
            attributes.getString(Tag.StudyDescription)?.let {
                description = it
            }
        }
    }

    private fun readDicomAttributes(file: File): Attributes {
        DicomInputStream(file).use { dis ->
            return dis.readDataset()
        }
    }
}
```

## Integration Patterns

### Complete Imaging Workflow

```kotlin
class ImagingWorkflowService(
    private val fhirClient: IGenericClient,
    private val dicomwebClient: DICOMwebClient
) {

    fun processImagingOrder(
        patient: Patient,
        practitioner: Practitioner,
        procedureCode: String,
        procedureDisplay: String
    ): String {
        // 1. Create ServiceRequest (imaging order)
        val accessionNumber = generateAccessionNumber()
        val serviceRequest = createImagingServiceRequest(
            patient = Reference("Patient/${patient.id}"),
            practitioner = Reference("Practitioner/${practitioner.id}"),
            code = procedureCode,
            codeDisplay = procedureDisplay,
            accessionNumber = accessionNumber
        )

        val serviceRequestResult = fhirClient.create()
            .resource(serviceRequest)
            .execute()

        return accessionNumber
    }

    fun processCompletedStudy(
        studyInstanceUid: String,
        accessionNumber: String,
        radiologistId: String,
        findings: String
    ) {
        // 1. Get study metadata from DICOM server
        val metadata = dicomwebClient.getStudyMetadata(studyInstanceUid)

        // 2. Create ImagingStudy resource
        val imagingStudy = createImagingStudyFromMetadata(metadata, accessionNumber)
        val imagingStudyResult = fhirClient.create()
            .resource(imagingStudy)
            .execute()

        // 3. Create DiagnosticReport
        val diagnosticReport = createImagingDiagnosticReport(
            patient = imagingStudy.subject,
            imagingStudy = Reference("ImagingStudy/${imagingStudyResult.id.idPart}"),
            performer = Reference("Practitioner/$radiologistId"),
            conclusion = findings
        )

        fhirClient.create()
            .resource(diagnosticReport)
            .execute()
    }

    private fun generateAccessionNumber(): String {
        return "ACC${System.currentTimeMillis()}"
    }

    private fun createImagingStudyFromMetadata(
        metadata: String,
        accessionNumber: String
    ): ImagingStudy {
        // Parse DICOM JSON metadata and create ImagingStudy
        // Implementation depends on metadata format
        TODO("Parse DICOM metadata and create ImagingStudy")
    }
}
```

## Best Practices

### 1. Use Standard Identifiers

Always include Study Instance UID and Accession Number for linking.

### 2. Implement Proper Security

- Use TLS for DICOMweb connections
- Implement OAuth2 for FHIR API access
- Ensure HIPAA compliance for PHI

### 3. Handle Large Images Efficiently

```kotlin
fun streamLargeImage(studyUid: String, seriesUid: String, instanceUid: String): InputStream {
    // Stream instead of loading entire image into memory
    val request = HttpRequest.newBuilder()
        .uri(URI.create("$baseUrl/studies/$studyUid/series/$seriesUid/instances/$instanceUid"))
        .header("Accept", "application/dicom")
        .GET()
        .build()

    return client.send(request, HttpResponse.BodyHandlers.ofInputStream()).body()
}
```

### 4. Cache Thumbnails

Cache rendered thumbnails to improve performance.

### 5. Link to Viewer

```kotlin
fun addViewerLink(imagingStudy: ImagingStudy, viewerUrl: String) {
    imagingStudy.addEndpoint(
        Reference().apply {
            reference = "Endpoint/dicom-viewer"
            display = "DICOM Viewer"
        }
    )
}
```

## References

- [DICOM Standard](https://www.dicomstandard.org/)
- [DICOMweb](https://www.dicomstandard.org/using/dicomweb)
- [FHIR ImagingStudy](https://hl7.org/fhir/R4/imagingstudy.html)
- [dcm4che DICOM Toolkit](https://www.dcm4che.org/)
- [OHIF Viewer](https://ohif.org/)
