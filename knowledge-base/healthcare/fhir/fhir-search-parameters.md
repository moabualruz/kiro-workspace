# FHIR Search Parameters

## Overview

FHIR provides a powerful search mechanism that allows clients to query resources using various parameters. Search operations use HTTP GET requests with query parameters to filter and retrieve resources.

## Basic Search Syntax

```http
GET [base]/[resourceType]?[parameter]=[value]
```

Example:

```http
GET /fhir/Patient?family=Smith&birthdate=ge1980-01-01
```

## Common Search Parameters

### Universal Search Parameters

These parameters work across all resource types:

#### _id

Search by resource ID:

```http
GET /fhir/Patient?_id=123
GET /fhir/Patient?_id=123,456,789
```

#### _lastUpdated

Search by last modification date:

```http
GET /fhir/Patient?_lastUpdated=gt2024-01-01
GET /fhir/Patient?_lastUpdated=ge2024-01-01&_lastUpdated=le2024-12-31
```

#### _tag

Search by resource tags:

```http
GET /fhir/Patient?_tag=http://example.org/tags|vip
```

#### _profile

Search by profile conformance:

```http
GET /fhir/Patient?_profile=http://hl7.org/fhir/us/core/StructureDefinition/us-core-patient
```

#### _security

Search by security labels:

```http
GET /fhir/Patient?_security=http://terminology.hl7.org/CodeSystem/v3-Confidentiality|R
```

### Result Control Parameters

#### _count

Limit number of results per page:

```http
GET /fhir/Patient?_count=50
```

#### _sort

Sort results by parameter:

```http
GET /fhir/Patient?_sort=family
GET /fhir/Patient?_sort=-birthdate  # Descending
GET /fhir/Patient?_sort=family,-birthdate  # Multiple
```

#### _include

Include referenced resources:

```http
GET /fhir/Observation?_include=Observation:patient
GET /fhir/MedicationRequest?_include=MedicationRequest:medication
```

#### _revinclude

Include resources that reference the searched resource:

```http
GET /fhir/Patient?_revinclude=Observation:patient
```

#### _elements

Return only specific elements:

```http
GET /fhir/Patient?_elements=identifier,name,birthDate
```

#### _summary

Return summary view:

```http
GET /fhir/Patient?_summary=true
GET /fhir/Patient?_summary=text  # Narrative only
GET /fhir/Patient?_summary=data  # No narrative
```

## Search Parameter Types

### String Parameters

Case-insensitive substring matching:

```http
GET /fhir/Patient?name=john
GET /fhir/Patient?address=main street
```

Modifiers:

- `:exact` - Exact match (case-sensitive)
- `:contains` - Contains substring

```http
GET /fhir/Patient?name:exact=John
GET /fhir/Patient?address:contains=Main
```

### Token Parameters

For coded values, identifiers, and booleans:

```http
# By code only
GET /fhir/Patient?gender=male

# By system and code
GET /fhir/Patient?identifier=http://hospital.org/patients|MRN-123

# By system only
GET /fhir/Patient?identifier=http://hospital.org/patients|
```

Modifiers:

- `:text` - Search in display text
- `:not` - Negation
- `:above` - Hierarchical search (includes descendants)
- `:below` - Hierarchical search (includes ancestors)

```http
GET /fhir/Condition?code:text=diabetes
GET /fhir/Patient?gender:not=male
```

### Number Parameters

For numeric values:

```http
GET /fhir/Observation?value-quantity=5.4
```

Prefixes:

- `eq` - Equal (default)
- `ne` - Not equal
- `gt` - Greater than
- `lt` - Less than
- `ge` - Greater than or equal
- `le` - Less than or equal
- `sa` - Starts after
- `eb` - Ends before
- `ap` - Approximately

```http
GET /fhir/Observation?value-quantity=gt100
GET /fhir/Observation?value-quantity=ap5.4|http://unitsofmeasure.org|mg
```

### Date Parameters

For date and dateTime values:

```http
GET /fhir/Patient?birthdate=1980-05-15
GET /fhir/Observation?date=2024-01-01
```

Prefixes (same as number):

```http
GET /fhir/Patient?birthdate=ge1980-01-01
GET /fhir/Patient?birthdate=ge1980-01-01&birthdate=le1989-12-31
GET /fhir/Observation?date=gt2024-01-01T00:00:00Z
```

### Reference Parameters

For references to other resources:

```http
# By ID
GET /fhir/Observation?subject=Patient/123

# By identifier
GET /fhir/Observation?subject.identifier=http://hospital.org/patients|MRN-123

# By type and ID
GET /fhir/Observation?subject=Patient/123

# Chained search
GET /fhir/Observation?subject:Patient.name=Smith
```

### Quantity Parameters

For quantities with units:

```http
GET /fhir/Observation?value-quantity=5.4|http://unitsofmeasure.org|mg
GET /fhir/Observation?value-quantity=gt100|http://unitsofmeasure.org|mg/dL
```

### Composite Parameters

Combine multiple parameters:

```http
GET /fhir/Observation?code-value-quantity=http://loinc.org|2339-0$gt100
```

## Resource-Specific Search Parameters

### Patient Search

```http
# By name
GET /fhir/Patient?family=Smith
GET /fhir/Patient?given=John
GET /fhir/Patient?name=John Smith

# By identifier
GET /fhir/Patient?identifier=MRN-123
GET /fhir/Patient?identifier=http://hospital.org/patients|MRN-123

# By demographics
GET /fhir/Patient?gender=male
GET /fhir/Patient?birthdate=1980-05-15
GET /fhir/Patient?birthdate=ge1980-01-01&birthdate=le1989-12-31

# By contact info
GET /fhir/Patient?email=john@example.com
GET /fhir/Patient?phone=555-1234
GET /fhir/Patient?address=Springfield
GET /fhir/Patient?address-city=Springfield
GET /fhir/Patient?address-state=IL
GET /fhir/Patient?address-postalcode=62701

# Combined
GET /fhir/Patient?family=Smith&birthdate=ge1980-01-01&gender=male
```

### Observation Search

```http
# By patient
GET /fhir/Observation?patient=Patient/123
GET /fhir/Observation?subject=Patient/123

# By code
GET /fhir/Observation?code=http://loinc.org|8867-4
GET /fhir/Observation?code=8867-4

# By category
GET /fhir/Observation?category=vital-signs
GET /fhir/Observation?category=laboratory

# By date
GET /fhir/Observation?date=ge2024-01-01
GET /fhir/Observation?date=ge2024-01-01&date=le2024-12-31

# By value
GET /fhir/Observation?value-quantity=gt100
GET /fhir/Observation?value-quantity=gt100|http://unitsofmeasure.org|mg/dL

# Combined
GET /fhir/Observation?patient=Patient/123&category=vital-signs&date=ge2024-01-01
GET /fhir/Observation?patient=Patient/123&code=8867-4&_sort=-date&_count=10
```

### MedicationRequest Search

```http
# By patient
GET /fhir/MedicationRequest?patient=Patient/123

# By medication
GET /fhir/MedicationRequest?medication=Medication/456
GET /fhir/MedicationRequest?medication.code=http://www.nlm.nih.gov/research/umls/rxnorm|197361

# By status
GET /fhir/MedicationRequest?status=active

# By date
GET /fhir/MedicationRequest?authoredon=ge2024-01-01

# Combined
GET /fhir/MedicationRequest?patient=Patient/123&status=active&_include=MedicationRequest:medication
```

### Encounter Search

```http
# By patient
GET /fhir/Encounter?patient=Patient/123

# By date
GET /fhir/Encounter?date=ge2024-01-01
GET /fhir/Encounter?date=ge2024-01-01&date=le2024-12-31

# By type
GET /fhir/Encounter?type=http://snomed.info/sct|185349003

# By status
GET /fhir/Encounter?status=in-progress

# By class
GET /fhir/Encounter?class=AMB

# Combined
GET /fhir/Encounter?patient=Patient/123&date=ge2024-01-01&status=finished
```

## Advanced Search Patterns

### Chained Search

Search based on properties of referenced resources:

```http
# Find observations for patients named Smith
GET /fhir/Observation?subject:Patient.name=Smith

# Find medication requests for patients in Springfield
GET /fhir/MedicationRequest?patient:Patient.address-city=Springfield

# Multiple levels
GET /fhir/DiagnosticReport?subject:Patient.general-practitioner:Practitioner.name=Jones
```

### Reverse Chaining

Search for resources based on resources that reference them:

```http
# Find patients who have observations
GET /fhir/Patient?_has:Observation:patient:code=http://loinc.org|8867-4

# Find patients with active medication requests
GET /fhir/Patient?_has:MedicationRequest:patient:status=active
```

### Composite Search

Combine multiple parameters with AND logic:

```http
# Glucose > 100 mg/dL
GET /fhir/Observation?code-value-quantity=http://loinc.org|2339-0$gt100|http://unitsofmeasure.org|mg/dL
```

### OR Logic with Multiple Values

```http
# Multiple values for same parameter (OR)
GET /fhir/Patient?_id=123,456,789
GET /fhir/Observation?code=8867-4,8480-6,8462-4
```

### Complex Queries

```http
# Patients named Smith OR Jones, born after 1980, male
GET /fhir/Patient?name=Smith,Jones&birthdate=ge1980-01-01&gender=male

# Recent vital signs for patient with details
GET /fhir/Observation?patient=Patient/123&category=vital-signs&date=ge2024-01-01&_sort=-date&_count=20&_include=Observation:patient
```

## Kotlin Implementation

### Basic Search

```kotlin
import ca.uhn.fhir.rest.client.api.IGenericClient
import ca.uhn.fhir.rest.gclient.StringClientParam
import ca.uhn.fhir.rest.gclient.TokenClientParam
import ca.uhn.fhir.rest.gclient.DateClientParam
import org.hl7.fhir.r4.model.*

class FhirSearchService(private val client: IGenericClient) {

    fun searchPatientsByName(familyName: String): List<Patient> {
        val bundle = client.search<Bundle>()
            .forResource(Patient::class.java)
            .where(Patient.FAMILY.matches().value(familyName))
            .returnBundle(Bundle::class.java)
            .execute()

        return bundle.entry.map { it.resource as Patient }
    }

    fun searchPatientsByIdentifier(system: String, value: String): Patient? {
        val bundle = client.search<Bundle>()
            .forResource(Patient::class.java)
            .where(
                Patient.IDENTIFIER.exactly()
                    .systemAndCode(system, value)
            )
            .returnBundle(Bundle::class.java)
            .execute()

        return bundle.entry.firstOrNull()?.resource as? Patient
    }

    fun searchPatientsByBirthDateRange(
        startDate: String,
        endDate: String
    ): List<Patient> {
        val bundle = client.search<Bundle>()
            .forResource(Patient::class.java)
            .where(Patient.BIRTHDATE.afterOrEquals().day(startDate))
            .and(Patient.BIRTHDATE.beforeOrEquals().day(endDate))
            .returnBundle(Bundle::class.java)
            .execute()

        return bundle.entry.map { it.resource as Patient }
    }
}
```

### Advanced Search with Pagination

```kotlin
fun searchObservationsWithPagination(
    patientId: String,
    category: String,
    startDate: String,
    pageSize: Int = 50
): List<Observation> {
    val observations = mutableListOf<Observation>()
    
    var bundle: Bundle? = client.search<Bundle>()
        .forResource(Observation::class.java)
        .where(Observation.PATIENT.hasId(patientId))
        .and(Observation.CATEGORY.exactly().code(category))
        .and(Observation.DATE.afterOrEquals().day(startDate))
        .sort().descending(Observation.DATE)
        .count(pageSize)
        .returnBundle(Bundle::class.java)
        .execute()

    while (bundle != null) {
        observations.addAll(
            bundle.entry.map { it.resource as Observation }
        )

        // Get next page
        bundle = if (bundle.link.any { it.relation == "next" }) {
            client.loadPage().next(bundle).execute()
        } else {
            null
        }
    }

    return observations
}
```

### Search with Includes

```kotlin
fun searchObservationsWithPatient(
    patientId: String
): Bundle {
    return client.search<Bundle>()
        .forResource(Observation::class.java)
        .where(Observation.PATIENT.hasId(patientId))
        .include(Observation.INCLUDE_PATIENT)
        .returnBundle(Bundle::class.java)
        .execute()
}

fun searchMedicationRequestsWithMedication(
    patientId: String
): Bundle {
    return client.search<Bundle>()
        .forResource(MedicationRequest::class.java)
        .where(MedicationRequest.PATIENT.hasId(patientId))
        .include(MedicationRequest.INCLUDE_MEDICATION)
        .returnBundle(Bundle::class.java)
        .execute()
}
```

### Chained Search

```kotlin
fun searchObservationsForPatientsNamed(familyName: String): List<Observation> {
    val bundle = client.search<Bundle>()
        .forResource(Observation::class.java)
        .where(
            Observation.PATIENT.hasChainedProperty(
                Patient.FAMILY.matches().value(familyName)
            )
        )
        .returnBundle(Bundle::class.java)
        .execute()

    return bundle.entry.map { it.resource as Observation }
}
```

### Complex Search Builder

```kotlin
class ObservationSearchBuilder(private val client: IGenericClient) {
    private var patientId: String? = null
    private var category: String? = null
    private var code: String? = null
    private var startDate: String? = null
    private var endDate: String? = null
    private var sortDescending: Boolean = true
    private var pageSize: Int = 50
    private var includePatient: Boolean = false

    fun forPatient(patientId: String) = apply {
        this.patientId = patientId
    }

    fun withCategory(category: String) = apply {
        this.category = category
    }

    fun withCode(code: String) = apply {
        this.code = code
    }

    fun fromDate(startDate: String) = apply {
        this.startDate = startDate
    }

    fun toDate(endDate: String) = apply {
        this.endDate = endDate
    }

    fun sortAscending() = apply {
        this.sortDescending = false
    }

    fun withPageSize(size: Int) = apply {
        this.pageSize = size
    }

    fun includePatient() = apply {
        this.includePatient = true
    }

    fun execute(): Bundle {
        var search = client.search<Bundle>()
            .forResource(Observation::class.java)

        patientId?.let {
            search = search.where(Observation.PATIENT.hasId(it))
        }

        category?.let {
            search = search.and(Observation.CATEGORY.exactly().code(it))
        }

        code?.let {
            search = search.and(Observation.CODE.exactly().code(it))
        }

        startDate?.let {
            search = search.and(Observation.DATE.afterOrEquals().day(it))
        }

        endDate?.let {
            search = search.and(Observation.DATE.beforeOrEquals().day(it))
        }

        search = if (sortDescending) {
            search.sort().descending(Observation.DATE)
        } else {
            search.sort().ascending(Observation.DATE)
        }

        search = search.count(pageSize)

        if (includePatient) {
            search = search.include(Observation.INCLUDE_PATIENT)
        }

        return search.returnBundle(Bundle::class.java).execute()
    }
}

// Usage
fun example() {
    val results = ObservationSearchBuilder(client)
        .forPatient("Patient/123")
        .withCategory("vital-signs")
        .fromDate("2024-01-01")
        .sortAscending()
        .withPageSize(100)
        .includePatient()
        .execute()
}
```

## Best Practices

### 1. Use Specific Parameters

Prefer specific parameters over generic ones:

```kotlin
// Good
GET /fhir/Patient?family=Smith

// Less efficient
GET /fhir/Patient?name=Smith
```

### 2. Limit Result Sets

Always use `_count` to limit results:

```kotlin
GET /fhir/Observation?patient=Patient/123&_count=50
```

### 3. Use Includes Wisely

Only include what you need:

```kotlin
// Good - specific include
GET /fhir/Observation?_include=Observation:patient

// Avoid - too broad
GET /fhir/Observation?_include=*
```

### 4. Implement Pagination

Always handle pagination for large result sets:

```kotlin
fun getAllResults(initialBundle: Bundle): List<Resource> {
    val results = mutableListOf<Resource>()
    var bundle: Bundle? = initialBundle

    while (bundle != null) {
        results.addAll(bundle.entry.map { it.resource })
        bundle = getNextPage(bundle)
    }

    return results
}
```

### 5. Cache Search Results

Cache frequently used searches:

```kotlin
@Cacheable("patient-searches")
fun searchPatientByMRN(mrn: String): Patient? {
    return searchPatientsByIdentifier(
        "http://hospital.org/patients",
        mrn
    )
}
```

## References

- [FHIR Search Specification](https://hl7.org/fhir/R4/search.html)
- [FHIR Search Parameter Registry](https://hl7.org/fhir/R4/searchparameter-registry.html)
- [HAPI FHIR Client Search](https://hapifhir.io/hapi-fhir/docs/client/generic_client.html#search)
