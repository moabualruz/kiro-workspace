# FHIR Bulk Data Export

## Overview

FHIR Bulk Data Access (also known as Flat FHIR) enables efficient export of large datasets from FHIR servers. This is essential for analytics, reporting, population health, and data migration.

## Bulk Data Operations

### Export Operations

- **System Export**: `GET [base]/$export` - Export all data
- **Patient Export**: `GET [base]/Patient/$export` - Export all patient compartment data
- **Group Export**: `GET [base]/Group/[id]/$export` - Export data for a specific group

### Export Parameters

- `_outputFormat`: Output format (default: `application/fhir+ndjson`)
- `_since`: Only include resources modified after this date
- `_type`: Comma-separated list of resource types to include
- `_typeFilter`: FHIR search parameters to filter resources

## Bulk Export Workflow

### 1. Initiate Export

```http
GET /fhir/$export?_type=Patient,Observation&_since=2024-01-01T00:00:00Z
Prefer: respond-async
Accept: application/fhir+json
Authorization: Bearer {access_token}
```

Response:

```http
HTTP/1.1 202 Accepted
Content-Location: https://fhir.example.org/bulkstatus/job123
```

### 2. Poll Status

```http
GET /fhir/bulkstatus/job123
Authorization: Bearer {access_token}
```

In-progress response:

```http
HTTP/1.1 202 Accepted
X-Progress: 50% complete
Retry-After: 120
```

Completed response:

```http
HTTP/1.1 200 OK
Content-Type: application/json

{
  "transactionTime": "2024-11-16T10:30:00Z",
  "request": "https://fhir.example.org/fhir/$export?_type=Patient,Observation",
  "requiresAccessToken": true,
  "output": [
    {
      "type": "Patient",
      "url": "https://fhir.example.org/bulkdata/patient_001.ndjson",
      "count": 10000
    },
    {
      "type": "Observation",
      "url": "https://fhir.example.org/bulkdata/observation_001.ndjson",
      "count": 50000
    }
  ],
  "error": []
}
```

### 3. Download Files

```http
GET /bulkdata/patient_001.ndjson
Authorization: Bearer {access_token}
```

Response (NDJSON format):

```
{"resourceType":"Patient","id":"1","name":[{"family":"Smith","given":["John"]}]}
{"resourceType":"Patient","id":"2","name":[{"family":"Jones","given":["Jane"]}]}
```

## Kotlin Implementation

### Bulk Export Client

```kotlin
import java.net.http.HttpClient
import java.net.http.HttpRequest
import java.net.http.HttpResponse
import java.net.URI
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.time.Duration

@Serializable
data class BulkExportStatus(
    val transactionTime: String,
    val request: String,
    val requiresAccessToken: Boolean,
    val output: List<OutputFile>,
    val error: List<ErrorFile> = emptyList()
)

@Serializable
data class OutputFile(
    val type: String,
    val url: String,
    val count: Int? = null
)

@Serializable
data class ErrorFile(
    val type: String,
    val url: String
)

class BulkDataClient(
    private val baseUrl: String,
    private val accessToken: String
) {
    private val client = HttpClient.newBuilder()
        .connectTimeout(Duration.ofSeconds(30))
        .build()

    private val json = Json { ignoreUnknownKeys = true }

    fun initiateSystemExport(
        resourceTypes: List<String>? = null,
        since: String? = null,
        typeFilter: Map<String, String>? = null
    ): String {
        val queryParams = mutableListOf<String>()

        resourceTypes?.let {
            queryParams.add("_type=${it.joinToString(",")}")
        }

        since?.let {
            queryParams.add("_since=$it")
        }

        typeFilter?.forEach { (resourceType, filter) ->
            queryParams.add("_typeFilter=$resourceType?$filter")
        }

        val queryString = if (queryParams.isNotEmpty()) {
            "?" + queryParams.joinToString("&")
        } else {
            ""
        }

        val request = HttpRequest.newBuilder()
            .uri(URI.create("$baseUrl/\$export$queryString"))
            .header("Accept", "application/fhir+json")
            .header("Prefer", "respond-async")
            .header("Authorization", "Bearer $accessToken")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 202) {
            throw RuntimeException("Export initiation failed: ${response.statusCode()}")
        }

        return response.headers().firstValue("Content-Location")
            .orElseThrow { RuntimeException("No Content-Location header in response") }
    }

    fun initiatePatientExport(
        resourceTypes: List<String>? = null,
        since: String? = null
    ): String {
        val queryParams = mutableListOf<String>()

        resourceTypes?.let {
            queryParams.add("_type=${it.joinToString(",")}")
        }

        since?.let {
            queryParams.add("_since=$it")
        }

        val queryString = if (queryParams.isNotEmpty()) {
            "?" + queryParams.joinToString("&")
        } else {
            ""
        }

        val request = HttpRequest.newBuilder()
            .uri(URI.create("$baseUrl/Patient/\$export$queryString"))
            .header("Accept", "application/fhir+json")
            .header("Prefer", "respond-async")
            .header("Authorization", "Bearer $accessToken")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 202) {
            throw RuntimeException("Export initiation failed: ${response.statusCode()}")
        }

        return response.headers().firstValue("Content-Location")
            .orElseThrow { RuntimeException("No Content-Location header in response") }
    }

    fun initiateGroupExport(
        groupId: String,
        resourceTypes: List<String>? = null,
        since: String? = null
    ): String {
        val queryParams = mutableListOf<String>()

        resourceTypes?.let {
            queryParams.add("_type=${it.joinToString(",")}")
        }

        since?.let {
            queryParams.add("_since=$it")
        }

        val queryString = if (queryParams.isNotEmpty()) {
            "?" + queryParams.joinToString("&")
        } else {
            ""
        }

        val request = HttpRequest.newBuilder()
            .uri(URI.create("$baseUrl/Group/$groupId/\$export$queryString"))
            .header("Accept", "application/fhir+json")
            .header("Prefer", "respond-async")
            .header("Authorization", "Bearer $accessToken")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 202) {
            throw RuntimeException("Export initiation failed: ${response.statusCode()}")
        }

        return response.headers().firstValue("Content-Location")
            .orElseThrow { RuntimeException("No Content-Location header in response") }
    }

    fun checkExportStatus(statusUrl: String): BulkExportStatus? {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(statusUrl))
            .header("Authorization", "Bearer $accessToken")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        return when (response.statusCode()) {
            202 -> {
                // Still in progress
                val progress = response.headers().firstValue("X-Progress").orElse("Unknown")
                println("Export in progress: $progress")
                null
            }
            200 -> {
                // Complete
                json.decodeFromString<BulkExportStatus>(response.body())
            }
            else -> {
                throw RuntimeException("Status check failed: ${response.statusCode()}")
            }
        }
    }

    fun waitForExport(
        statusUrl: String,
        pollIntervalSeconds: Long = 10,
        maxWaitMinutes: Long = 60
    ): BulkExportStatus {
        val startTime = System.currentTimeMillis()
        val maxWaitMillis = maxWaitMinutes * 60 * 1000

        while (true) {
            val status = checkExportStatus(statusUrl)
            if (status != null) {
                return status
            }

            if (System.currentTimeMillis() - startTime > maxWaitMillis) {
                throw RuntimeException("Export timed out after $maxWaitMinutes minutes")
            }

            Thread.sleep(pollIntervalSeconds * 1000)
        }
    }

    fun downloadFile(fileUrl: String): String {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(fileUrl))
            .header("Authorization", "Bearer $accessToken")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 200) {
            throw RuntimeException("File download failed: ${response.statusCode()}")
        }

        return response.body()
    }

    fun downloadFileToPath(fileUrl: String, outputPath: String) {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(fileUrl))
            .header("Authorization", "Bearer $accessToken")
            .GET()
            .build()

        val response = client.send(
            request,
            HttpResponse.BodyHandlers.ofFile(java.nio.file.Paths.get(outputPath))
        )

        if (response.statusCode() != 200) {
            throw RuntimeException("File download failed: ${response.statusCode()}")
        }
    }

    fun cancelExport(statusUrl: String) {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(statusUrl))
            .header("Authorization", "Bearer $accessToken")
            .DELETE()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 202) {
            throw RuntimeException("Export cancellation failed: ${response.statusCode()}")
        }
    }
}
```

### Complete Export Workflow

```kotlin
fun performBulkExport() {
    val bulkClient = BulkDataClient(
        baseUrl = "https://fhir.example.org/r4",
        accessToken = "your-access-token"
    )

    // 1. Initiate export
    println("Initiating bulk export...")
    val statusUrl = bulkClient.initiateSystemExport(
        resourceTypes = listOf("Patient", "Observation", "Condition"),
        since = "2024-01-01T00:00:00Z"
    )

    println("Export initiated. Status URL: $statusUrl")

    // 2. Wait for completion
    println("Waiting for export to complete...")
    val exportStatus = bulkClient.waitForExport(
        statusUrl = statusUrl,
        pollIntervalSeconds = 30,
        maxWaitMinutes = 60
    )

    println("Export completed at: ${exportStatus.transactionTime}")
    println("Total files: ${exportStatus.output.size}")

    // 3. Download files
    exportStatus.output.forEach { outputFile ->
        println("Downloading ${outputFile.type} (${outputFile.count} resources)...")
        val outputPath = "export_${outputFile.type}.ndjson"
        bulkClient.downloadFileToPath(outputFile.url, outputPath)
        println("Saved to: $outputPath")
    }

    // 4. Check for errors
    if (exportStatus.error.isNotEmpty()) {
        println("Errors occurred during export:")
        exportStatus.error.forEach { errorFile ->
            println("  - ${errorFile.type}: ${errorFile.url}")
        }
    }

    println("Bulk export complete!")
}
```

### Processing NDJSON Files

```kotlin
import ca.uhn.fhir.context.FhirContext
import org.hl7.fhir.r4.model.Resource
import java.io.File

class NdjsonProcessor(private val fhirContext: FhirContext = FhirContext.forR4()) {

    fun processNdjsonFile(filePath: String, processor: (Resource) -> Unit) {
        val parser = fhirContext.newJsonParser()

        File(filePath).useLines { lines ->
            lines.forEach { line ->
                if (line.isNotBlank()) {
                    val resource = parser.parseResource(line) as Resource
                    processor(resource)
                }
            }
        }
    }

    fun countResourcesByType(filePath: String): Map<String, Int> {
        val counts = mutableMapOf<String, Int>()

        processNdjsonFile(filePath) { resource ->
            val resourceType = resource.resourceType.name
            counts[resourceType] = counts.getOrDefault(resourceType, 0) + 1
        }

        return counts
    }

    fun extractPatientIds(filePath: String): List<String> {
        val patientIds = mutableListOf<String>()

        processNdjsonFile(filePath) { resource ->
            if (resource is org.hl7.fhir.r4.model.Patient) {
                patientIds.add(resource.id)
            }
        }

        return patientIds
    }
}

// Usage
fun analyzeExportedData() {
    val processor = NdjsonProcessor()

    // Count resources
    val counts = processor.countResourcesByType("export_Patient.ndjson")
    println("Resource counts: $counts")

    // Extract patient IDs
    val patientIds = processor.extractPatientIds("export_Patient.ndjson")
    println("Exported ${patientIds.size} patients")

    // Process observations
    processor.processNdjsonFile("export_Observation.ndjson") { resource ->
        val observation = resource as org.hl7.fhir.r4.model.Observation
        println("Observation: ${observation.code.codingFirstRep.display}")
    }
}
```

## Best Practices

### 1. Use Appropriate Export Scope

- **System Export**: For complete data migration or backup
- **Patient Export**: For patient-specific analytics
- **Group Export**: For cohort analysis or population health

### 2. Filter Exports Efficiently

```kotlin
// Only export recent data
val statusUrl = bulkClient.initiateSystemExport(
    resourceTypes = listOf("Observation"),
    since = "2024-01-01T00:00:00Z"
)

// Use type filters for specific criteria
val statusUrl = bulkClient.initiateSystemExport(
    resourceTypes = listOf("Observation"),
    typeFilter = mapOf(
        "Observation" to "category=vital-signs&date=ge2024-01-01"
    )
)
```

### 3. Handle Large Files

Process NDJSON files line-by-line to avoid memory issues:

```kotlin
fun processLargeNdjsonFile(filePath: String) {
    File(filePath).useLines { lines ->
        lines.chunked(1000).forEach { chunk ->
            // Process in batches
            chunk.forEach { line ->
                // Process line
            }
        }
    }
}
```

### 4. Implement Retry Logic

```kotlin
fun downloadWithRetry(fileUrl: String, maxRetries: Int = 3): String {
    var lastException: Exception? = null

    repeat(maxRetries) { attempt ->
        try {
            return bulkClient.downloadFile(fileUrl)
        } catch (e: Exception) {
            lastException = e
            println("Download attempt ${attempt + 1} failed: ${e.message}")
            Thread.sleep((attempt + 1) * 1000L)
        }
    }

    throw lastException ?: RuntimeException("Download failed after $maxRetries attempts")
}
```

### 5. Monitor Export Progress

```kotlin
fun monitorExport(statusUrl: String) {
    while (true) {
        val request = HttpRequest.newBuilder()
            .uri(URI.create(statusUrl))
            .header("Authorization", "Bearer $accessToken")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        when (response.statusCode()) {
            202 -> {
                val progress = response.headers().firstValue("X-Progress").orElse("Unknown")
                val retryAfter = response.headers().firstValue("Retry-After").orElse("60")
                println("Progress: $progress (retry after $retryAfter seconds)")
                Thread.sleep(retryAfter.toLong() * 1000)
            }
            200 -> {
                println("Export complete!")
                return
            }
            else -> {
                throw RuntimeException("Export failed: ${response.statusCode()}")
            }
        }
    }
}
```

## References

- [FHIR Bulk Data Access IG](https://hl7.org/fhir/uv/bulkdata/)
- [Bulk Data Export Specification](https://build.fhir.org/ig/HL7/bulk-data/export.html)
- [NDJSON Format](http://ndjson.org/)
- [SMART Backend Services](https://hl7.org/fhir/uv/bulkdata/authorization/index.html)
