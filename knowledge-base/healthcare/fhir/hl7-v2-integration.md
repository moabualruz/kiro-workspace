# HL7 v2 Integration and Conversion to FHIR

## Overview

HL7 v2 is a legacy messaging standard still widely used in healthcare systems. This guide covers integrating HL7 v2 messages with FHIR systems and converting between the two formats.

## HL7 v2 Basics

### Message Structure

HL7 v2 messages are pipe-delimited text:

```
MSH|^~\&|SENDING_APP|SENDING_FAC|RECEIVING_APP|RECEIVING_FAC|20241116103000||ADT^A01|MSG00001|P|2.5
EVN|A01|20241116103000
PID|1||MRN123456^^^HOSPITAL^MR||SMITH^JOHN^ROBERT||19800515|M|||123 MAIN ST^^SPRINGFIELD^IL^62701^USA|||||||||||||||||||
PV1|1|I|ICU^101^01^HOSPITAL||||123456^JONES^ROBERT^A^^^DR|||SUR||||ADM|A0||||||||||||||||||HOSPITAL|||||20241116100000
```

### Common Message Types

- **ADT (Admit, Discharge, Transfer)**: Patient administration
  - A01: Admit patient
  - A02: Transfer patient
  - A03: Discharge patient
  - A04: Register patient
  - A08: Update patient information

- **ORU (Observation Result)**: Lab results
  - R01: Unsolicited observation message

- **ORM (Order Message)**: Orders
  - O01: Order message

- **SIU (Scheduling Information Unsolicited)**: Appointments
  - S12: Notification of new appointment
  - S13: Notification of appointment rescheduling

## HL7 v2 to FHIR Conversion

### Conversion Tools

#### Microsoft FHIR Converter

Uses Liquid templates for conversion:

```bash
# Install FHIR Converter
dotnet tool install --global Microsoft.Health.Fhir.Liquid.Converter.Tool

# Convert HL7 v2 to FHIR
fhir-converter convert \
  --input-data-file adt-a01.hl7 \
  --input-data-type Hl7v2 \
  --root-template ADT_A01 \
  --output-data-file patient-bundle.json
```

#### HAPI FHIR HL7 v2 Integration

```kotlin
import ca.uhn.hl7v2.DefaultHapiContext
import ca.uhn.hl7v2.HL7Exception
import ca.uhn.hl7v2.model.Message
import ca.uhn.hl7v2.model.v25.message.ADT_A01
import ca.uhn.hl7v2.model.v25.segment.*
import ca.uhn.hl7v2.parser.Parser
import org.hl7.fhir.r4.model.*
import java.text.SimpleDateFormat

class Hl7V2ToFhirConverter {
    private val hapiContext = DefaultHapiContext()
    private val parser: Parser = hapiContext.pipeParser

    fun parseHl7Message(hl7Message: String): Message {
        return parser.parse(hl7Message)
    }

    fun convertAdtA01ToPatient(hl7Message: String): Patient {
        val message = parser.parse(hl7Message) as ADT_A01
        return convertPidToPatient(message.pid)
    }

    fun convertPidToPatient(pid: PID): Patient {
        return Patient().apply {
            // Extract identifiers
            for (i in 0 until pid.patientIdentifierListReps) {
                val cx = pid.getPatientIdentifierList(i)
                addIdentifier(
                    Identifier().apply {
                        value = cx.idNumber.value
                        system = cx.assigningAuthority.namespaceID.value
                        type = CodeableConcept().apply {
                            addCoding(
                                Coding().apply {
                                    system = "http://terminology.hl7.org/CodeSystem/v2-0203"
                                    code = cx.identifierTypeCode.value
                                }
                            )
                        }
                    }
                )
            }

            // Extract name
            for (i in 0 until pid.patientNameReps) {
                val xpn = pid.getPatientName(i)
                addName(
                    HumanName().apply {
                        family = xpn.familyName.surname.value
                        addGiven(xpn.givenName.value)
                        xpn.secondAndFurtherGivenNamesOrInitialsThereof.value?.let {
                            addGiven(it)
                        }
                        xpn.prefixEgDR.value?.let {
                            addPrefix(it)
                        }
                        use = when (xpn.nameTypeCode.value) {
                            "L" -> HumanName.NameUse.OFFICIAL
                            "A" -> HumanName.NameUse.USUAL
                            "M" -> HumanName.NameUse.MAIDEN
                            else -> HumanName.NameUse.OFFICIAL
                        }
                    }
                )
            }

            // Extract birth date
            pid.dateTimeOfBirth.time.value?.let {
                birthDate = parseHl7Date(it)
            }

            // Extract gender
            gender = when (pid.administrativeSex.value) {
                "M" -> Enumerations.AdministrativeGender.MALE
                "F" -> Enumerations.AdministrativeGender.FEMALE
                "O" -> Enumerations.AdministrativeGender.OTHER
                "U" -> Enumerations.AdministrativeGender.UNKNOWN
                else -> Enumerations.AdministrativeGender.UNKNOWN
            }

            // Extract address
            for (i in 0 until pid.patientAddressReps) {
                val xad = pid.getPatientAddress(i)
                addAddress(
                    Address().apply {
                        addLine(xad.streetAddress.streetOrMailingAddress.value)
                        city = xad.city.value
                        state = xad.stateOrProvince.value
                        postalCode = xad.zipOrPostalCode.value
                        country = xad.country.value
                        use = when (xad.addressType.value) {
                            "H" -> Address.AddressUse.HOME
                            "O" -> Address.AddressUse.WORK
                            else -> Address.AddressUse.HOME
                        }
                    }
                )
            }

            // Extract phone numbers
            for (i in 0 until pid.phoneNumberHomeReps) {
                val xtn = pid.getPhoneNumberHome(i)
                addTelecom(
                    ContactPoint().apply {
                        value = xtn.telephoneNumber.value
                        system = ContactPoint.ContactPointSystem.PHONE
                        use = ContactPoint.ContactPointUse.HOME
                    }
                )
            }

            active = true
        }
    }

    fun convertOruR01ToObservations(hl7Message: String): List<Observation> {
        val message = parser.parse(hl7Message) as ca.uhn.hl7v2.model.v25.message.ORU_R01
        val observations = mutableListOf<Observation>()

        // Get patient reference from PID
        val pid = message.patient_RESULT.patient.pid
        val patientRef = Reference("Patient/${pid.getPatientIdentifierList(0).idNumber.value}")

        // Process each order observation
        for (orderObs in message.patient_RESULTAll) {
            for (observation in orderObs.order_OBSERVATIONAll) {
                val obx = observation.obx
                observations.add(convertObxToObservation(obx, patientRef))
            }
        }

        return observations
    }

    private fun convertObxToObservation(obx: OBX, patientRef: Reference): Observation {
        return Observation().apply {
            status = when (obx.observationResultStatus.value) {
                "F" -> Observation.ObservationStatus.FINAL
                "P" -> Observation.ObservationStatus.PRELIMINARY
                "C" -> Observation.ObservationStatus.CORRECTED
                else -> Observation.ObservationStatus.UNKNOWN
            }

            subject = patientRef

            // Set observation code
            val ce = obx.observationIdentifier
            code = CodeableConcept().apply {
                addCoding(
                    Coding().apply {
                        system = "http://loinc.org"
                        code = ce.identifier.value
                        display = ce.text.value
                    }
                )
                text = ce.text.value
            }

            // Set value based on type
            when (obx.valueType.value) {
                "NM" -> {
                    // Numeric value
                    val value = obx.getObservationValue(0).data.toString().toDoubleOrNull()
                    value?.let {
                        this.value = Quantity().apply {
                            this.value = it.toBigDecimal()
                            unit = obx.units.text.value
                        }
                    }
                }
                "ST", "TX" -> {
                    // String/text value
                    this.value = StringType(obx.getObservationValue(0).data.toString())
                }
                "CE", "CWE" -> {
                    // Coded value
                    this.value = CodeableConcept().apply {
                        text = obx.getObservationValue(0).data.toString()
                    }
                }
            }

            // Set observation date/time
            obx.dateTimeOfTheObservation.time.value?.let {
                effective = DateTimeType(parseHl7Date(it))
            }

            // Set reference range
            obx.referencesRange.value?.let { range ->
                addReferenceRange(
                    Observation.ObservationReferenceRangeComponent().apply {
                        text = range
                    }
                )
            }

            // Set abnormal flags
            obx.abnormalFlags.value?.let { flag ->
                addInterpretation(
                    CodeableConcept().apply {
                        addCoding(
                            Coding().apply {
                                system = "http://terminology.hl7.org/CodeSystem/v3-ObservationInterpretation"
                                code = when (flag) {
                                    "H" -> "H"  // High
                                    "L" -> "L"  // Low
                                    "A" -> "A"  // Abnormal
                                    "N" -> "N"  // Normal
                                    else -> flag
                                }
                            }
                        )
                    }
                )
            }
        }
    }

    private fun parseHl7Date(hl7Date: String): java.util.Date {
        val format = when (hl7Date.length) {
            8 -> SimpleDateFormat("yyyyMMdd")
            12 -> SimpleDateFormat("yyyyMMddHHmm")
            14 -> SimpleDateFormat("yyyyMMddHHmmss")
            else -> SimpleDateFormat("yyyyMMddHHmmss")
        }
        return format.parse(hl7Date)
    }
}

// Usage
fun example() {
    val converter = Hl7V2ToFhirConverter()

    val hl7AdtMessage = """
        MSH|^~\&|SENDING_APP|SENDING_FAC|RECEIVING_APP|RECEIVING_FAC|20241116103000||ADT^A01|MSG00001|P|2.5
        EVN|A01|20241116103000
        PID|1||MRN123456^^^HOSPITAL^MR||SMITH^JOHN^ROBERT||19800515|M|||123 MAIN ST^^SPRINGFIELD^IL^62701^USA|||||||||||||||||||
    """.trimIndent()

    val patient = converter.convertAdtA01ToPatient(hl7AdtMessage)
    println("Converted patient: ${patient.nameFirstRep.nameAsSingleString}")
}
```

### Common Conversion Patterns

#### ADT A01 (Admit) → Patient + Encounter

```kotlin
fun convertAdtA01ToBundle(hl7Message: String): Bundle {
    val message = parser.parse(hl7Message) as ADT_A01
    val bundle = Bundle().apply {
        type = Bundle.BundleType.TRANSACTION
    }

    // Convert PID to Patient
    val patient = convertPidToPatient(message.pid)
    val patientUuid = "urn:uuid:${UUID.randomUUID()}"

    bundle.addEntry().apply {
        fullUrl = patientUuid
        resource = patient
        request = Bundle.BundleEntryRequestComponent().apply {
            method = Bundle.HTTPVerb.POST
            url = "Patient"
        }
    }

    // Convert PV1 to Encounter
    val encounter = convertPv1ToEncounter(message.pv1, Reference(patientUuid))

    bundle.addEntry().apply {
        resource = encounter
        request = Bundle.BundleEntryRequestComponent().apply {
            method = Bundle.HTTPVerb.POST
            url = "Encounter"
        }
    }

    return bundle
}

private fun convertPv1ToEncounter(pv1: PV1, patientRef: Reference): Encounter {
    return Encounter().apply {
        subject = patientRef

        status = Encounter.EncounterStatus.INPROGRESS

        `class` = Coding().apply {
            system = "http://terminology.hl7.org/CodeSystem/v3-ActCode"
            code = when (pv1.patientClass.value) {
                "I" -> "IMP"  // Inpatient
                "O" -> "AMB"  // Outpatient/Ambulatory
                "E" -> "EMER" // Emergency
                else -> "AMB"
            }
        }

        // Set location
        pv1.assignedPatientLocation?.let { pl ->
            addLocation(
                Encounter.EncounterLocationComponent().apply {
                    location = Reference().apply {
                        display = "${pl.facility.namespaceID.value}-${pl.pointOfCare.value}-${pl.room.value}"
                    }
                }
            )
        }

        // Set period
        pv1.admitDateTime.time.value?.let {
            period = Period().apply {
                start = parseHl7Date(it)
            }
        }
    }
}
```

#### ORU R01 (Lab Results) → Observation Bundle

```kotlin
fun convertOruR01ToBundle(hl7Message: String): Bundle {
    val converter = Hl7V2ToFhirConverter()
    val observations = converter.convertOruR01ToObservations(hl7Message)

    return Bundle().apply {
        type = Bundle.BundleType.TRANSACTION

        observations.forEach { observation ->
            addEntry().apply {
                resource = observation
                request = Bundle.BundleEntryRequestComponent().apply {
                    method = Bundle.HTTPVerb.POST
                    url = "Observation"
                }
            }
        }
    }
}
```

## FHIR to HL7 v2 Conversion

### Patient → ADT A01

```kotlin
fun convertPatientToAdtA01(patient: Patient): String {
    val hapiContext = DefaultHapiContext()
    val message = ADT_A01()

    // MSH segment
    val msh = message.msh
    msh.fieldSeparator.value = "|"
    msh.encodingCharacters.value = "^~\\&"
    msh.sendingApplication.namespaceID.value = "FHIR_SYSTEM"
    msh.sendingFacility.namespaceID.value = "HOSPITAL"
    msh.receivingApplication.namespaceID.value = "HL7_SYSTEM"
    msh.receivingFacility.namespaceID.value = "HOSPITAL"
    msh.dateTimeOfMessage.time.value = SimpleDateFormat("yyyyMMddHHmmss").format(Date())
    msh.messageType.messageCode.value = "ADT"
    msh.messageType.triggerEvent.value = "A01"
    msh.messageControlID.value = UUID.randomUUID().toString()
    msh.processingID.processingID.value = "P"
    msh.versionID.versionID.value = "2.5"

    // EVN segment
    val evn = message.evn
    evn.eventTypeCode.value = "A01"
    evn.recordedDateTime.time.value = SimpleDateFormat("yyyyMMddHHmmss").format(Date())

    // PID segment
    val pid = message.pid
    pid.setIDPID.value = "1"

    // Set identifier
    patient.identifier.firstOrNull()?.let { identifier ->
        val cx = pid.getPatientIdentifierList(0)
        cx.idNumber.value = identifier.value
        cx.assigningAuthority.namespaceID.value = identifier.system
        cx.identifierTypeCode.value = identifier.type?.codingFirstRep?.code ?: "MR"
    }

    // Set name
    patient.nameFirstRep?.let { name ->
        val xpn = pid.getPatientName(0)
        xpn.familyName.surname.value = name.family
        name.given.firstOrNull()?.let {
            xpn.givenName.value = it.value
        }
    }

    // Set birth date
    patient.birthDate?.let {
        pid.dateTimeOfBirth.time.value = SimpleDateFormat("yyyyMMdd").format(it)
    }

    // Set gender
    pid.administrativeSex.value = when (patient.gender) {
        Enumerations.AdministrativeGender.MALE -> "M"
        Enumerations.AdministrativeGender.FEMALE -> "F"
        Enumerations.AdministrativeGender.OTHER -> "O"
        Enumerations.AdministrativeGender.UNKNOWN -> "U"
        else -> "U"
    }

    // Set address
    patient.addressFirstRep?.let { address ->
        val xad = pid.getPatientAddress(0)
        address.line.firstOrNull()?.let {
            xad.streetAddress.streetOrMailingAddress.value = it.value
        }
        xad.city.value = address.city
        xad.stateOrProvince.value = address.state
        xad.zipOrPostalCode.value = address.postalCode
        xad.country.value = address.country
    }

    return hapiContext.pipeParser.encode(message)
}
```

## Integration Patterns

### HL7 v2 Message Listener

```kotlin
import ca.uhn.hl7v2.app.HL7Service
import ca.uhn.hl7v2.app.SimpleServer
import ca.uhn.hl7v2.protocol.ReceivingApplication
import ca.uhn.hl7v2.protocol.ReceivingApplicationException

class Hl7V2MessageListener(
    private val port: Int,
    private val fhirClient: IGenericClient
) {
    private val hapiContext = DefaultHapiContext()
    private var server: HL7Service? = null

    fun start() {
        server = SimpleServer(port, hapiContext).apply {
            // Register ADT message handler
            registerApplication("ADT", "A01", AdtA01Handler(fhirClient))
            registerApplication("ADT", "A08", AdtA08Handler(fhirClient))

            // Register ORU message handler
            registerApplication("ORU", "R01", OruR01Handler(fhirClient))

            start()
        }
        println("HL7 v2 listener started on port $port")
    }

    fun stop() {
        server?.stopAndWait()
        println("HL7 v2 listener stopped")
    }
}

class AdtA01Handler(private val fhirClient: IGenericClient) : ReceivingApplication<Message> {
    private val converter = Hl7V2ToFhirConverter()

    override fun processMessage(message: Message, metadata: Map<String, Any>): Message {
        try {
            val hl7Message = message.encode()
            val patient = converter.convertAdtA01ToPatient(hl7Message)

            // Create patient in FHIR server
            fhirClient.create()
                .resource(patient)
                .execute()

            // Return ACK
            return message.generateACK()
        } catch (e: Exception) {
            throw ReceivingApplicationException(e)
        }
    }

    override fun canProcess(message: Message): Boolean {
        return message is ADT_A01
    }
}
```

## Best Practices

### 1. Handle Message Versions

HL7 v2 has multiple versions (2.3, 2.4, 2.5, 2.6). Detect and handle appropriately.

### 2. Validate HL7 Messages

```kotlin
fun validateHl7Message(hl7Message: String): Boolean {
    return try {
        val hapiContext = DefaultHapiContext()
        hapiContext.pipeParser.parse(hl7Message)
        true
    } catch (e: HL7Exception) {
        println("Invalid HL7 message: ${e.message}")
        false
    }
}
```

### 3. Use Transaction Bundles

When converting HL7 messages to FHIR, use transaction bundles for atomicity.

### 4. Map Codes Appropriately

- HL7 v2 uses various code systems
- Map to standard FHIR terminologies (LOINC, SNOMED CT)

### 5. Handle Errors Gracefully

```kotlin
fun safeConvertHl7ToFhir(hl7Message: String): Bundle? {
    return try {
        convertAdtA01ToBundle(hl7Message)
    } catch (e: HL7Exception) {
        logger.error("Failed to convert HL7 message", e)
        null
    }
}
```

## References

- [HL7 v2 Specification](https://www.hl7.org/implement/standards/product_brief.cfm?product_id=185)
- [HAPI HL7 v2](https://hapifhir.github.io/hapi-hl7v2/)
- [Microsoft FHIR Converter](https://github.com/microsoft/FHIR-Converter)
- [HL7 v2 to FHIR Mapping](https://build.fhir.org/ig/HL7/v2-to-fhir/)
