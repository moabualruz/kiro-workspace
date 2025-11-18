# Workflow Versioning and Migration

## Introduction

Workflow versioning enables safe evolution of business processes while maintaining backward compatibility with running instances. This document covers versioning strategies, migration patterns, and best practices for managing workflow changes over time.

## Versioning Strategies

### Semantic Versioning

Use MAJOR.MINOR.PATCH versioning for workflows.

**Version Components:**

- **MAJOR**: Breaking changes (incompatible with previous versions)
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes (backward compatible)

**Example:**

```kotlin
data class WorkflowVersion(
    val major: Int,
    val minor: Int,
    val patch: Int
) {
    override fun toString() = "$major.$minor.$patch"
    
    fun isCompatibleWith(other: WorkflowVersion): Boolean {
        return this.major == other.major
    }
}
```

### Version Pinning

Pin process instances to specific workflow versions.

```kotlin
data class ProcessInstance(
    val id: String,
    val processDefinitionKey: String,
    val processDefinitionVersion: WorkflowVersion,
    val state: ProcessInstanceState,
    val variables: Map<String, Any>
)

class VersionedProcessRepository(
    private val dataSource: DataSource
) {
    fun getProcessDefinition(key: String, version: WorkflowVersion): ProcessDefinition {
        return dataSource.connection.use { conn ->
            conn.prepareStatement("""
                SELECT definition FROM process_definitions
                WHERE key = ? AND major_version = ? AND minor_version = ? AND patch_version = ?
            """).use { stmt ->
                stmt.setString(1, key)
                stmt.setInt(2, version.major)
                stmt.setInt(3, version.minor)
                stmt.setInt(4, version.patch)
                
                val rs = stmt.executeQuery()
                if (rs.next()) {
                    objectMapper.readValue(rs.getString("definition"), ProcessDefinition::class.java)
                } else {
                    throw ProcessDefinitionNotFoundException("Process $key version $version not found")
                }
            }
        }
    }
}
```

### Worker Versioning (Temporal Pattern)

Route workflow instances to workers running specific code versions.

```kotlin
@WorkerVersion(version = "1.0.0")
class OrderFulfillmentWorkerV1 {
    
    @WorkflowMethod
    fun processOrder(orderId: String) {
        // Version 1.0.0 implementation
        validateOrder(orderId)
        processPayment(orderId)
        shipOrder(orderId)
    }
}

@WorkerVersion(version = "2.0.0")
class OrderFulfillmentWorkerV2 {
    
    @WorkflowMethod
    fun processOrder(orderId: String) {
        // Version 2.0.0 implementation with new fraud check
        validateOrder(orderId)
        checkForFraud(orderId)  // New step
        processPayment(orderId)
        shipOrder(orderId)
    }
}
```

## Migration Patterns

### In-Place Migration

Migrate running instances to new workflow version.

```kotlin
class WorkflowMigrator(
    private val stateStore: StateStore,
    private val processRepository: ProcessRepository
) {
    
    fun migrateProcessInstance(
        processInstanceId: String,
        targetVersion: WorkflowVersion
    ): MigrationResult {
        val instance = stateStore.getProcessInstance(processInstanceId)
            ?: throw ProcessInstanceNotFoundException(processInstanceId)
        
        val sourceDefinition = processRepository.getProcessDefinition(
            instance.processDefinitionKey,
            instance.processDefinitionVersion
        )
        
        val targetDefinition = processRepository.getProcessDefinition(
            instance.processDefinitionKey,
            targetVersion
        )
        
        // Validate migration is possible
        val validation = validateMigration(sourceDefinition, targetDefinition, instance)
        if (!validation.isValid) {
            return MigrationResult.failure(validation.errors)
        }
        
        // Map current nodes to target nodes
        val nodeMapping = createNodeMapping(sourceDefinition, targetDefinition)
        
        // Migrate active tokens
        val activeTokens = stateStore.getActiveTokens(processInstanceId)
        activeTokens.forEach { token ->
            val targetNodeId = nodeMapping[token.nodeId]
                ?: throw MigrationException("No mapping for node ${token.nodeId}")
            
            stateStore.updateToken(token.copy(nodeId = targetNodeId))
        }
        
        // Update process instance version
        stateStore.updateProcessInstanceVersion(processInstanceId, targetVersion)
        
        // Record migration event
        stateStore.saveHistoryEvent(
            HistoryEvent(
                id = UUID.randomUUID().toString(),
                processInstanceId = processInstanceId,
                eventType = "PROCESS_MIGRATED",
                timestamp = Instant.now(),
                data = mapOf(
                    "sourceVersion" to instance.processDefinitionVersion.toString(),
                    "targetVersion" to targetVersion.toString()
                )
            )
        )
        
        return MigrationResult.success()
    }
    
    private fun validateMigration(
        source: ProcessDefinition,
        target: ProcessDefinition,
        instance: ProcessInstance
    ): ValidationResult {
        val errors = mutableListOf<String>()
        
        // Check if all active nodes exist in target
        val activeTokens = stateStore.getActiveTokens(instance.id)
        activeTokens.forEach { token ->
            if (target.nodes.none { it.id == token.nodeId }) {
                errors.add("Active node ${token.nodeId} not found in target version")
            }
        }
        
        // Check variable compatibility
        target.variables.forEach { (name, targetVar) ->
            val sourceVar = source.variables[name]
            if (sourceVar != null && sourceVar.type != targetVar.type) {
                errors.add("Variable $name type changed from ${sourceVar.type} to ${targetVar.type}")
            }
        }
        
        return if (errors.isEmpty()) {
            ValidationResult.success()
        } else {
            ValidationResult.failure(errors)
        }
    }
}
```

### Parallel Execution

Run old and new versions in parallel during transition.

```kotlin
class ParallelVersionExecutor(
    private val stateStore: StateStore
) {
    
    fun startProcessWithVersionSelection(
        processDefinitionKey: String,
        variables: Map<String, Any>,
        versionStrategy: VersionStrategy
    ): String {
        val version = when (versionStrategy) {
            is VersionStrategy.Latest -> {
                processRepository.getLatestVersion(processDefinitionKey)
            }
            is VersionStrategy.Specific -> {
                versionStrategy.version
            }
            is VersionStrategy.Canary -> {
                selectCanaryVersion(processDefinitionKey, versionStrategy.percentage)
            }
        }
        
        return startProcess(processDefinitionKey, version, variables)
    }
    
    private fun selectCanaryVersion(
        processDefinitionKey: String,
        canaryPercentage: Int
    ): WorkflowVersion {
        val random = Random.nextInt(100)
        
        return if (random < canaryPercentage) {
            processRepository.getCanaryVersion(processDefinitionKey)
        } else {
            processRepository.getStableVersion(processDefinitionKey)
        }
    }
}

sealed class VersionStrategy {
    object Latest : VersionStrategy()
    data class Specific(val version: WorkflowVersion) : VersionStrategy()
    data class Canary(val percentage: Int) : VersionStrategy()
}
```

### Graceful Deprecation

Allow old versions to complete while preventing new instances.

```kotlin
data class ProcessDefinitionMetadata(
    val key: String,
    val version: WorkflowVersion,
    val status: DefinitionStatus,
    val deprecatedAt: Instant?,
    val retiredAt: Instant?
)

enum class DefinitionStatus {
    ACTIVE,      // Can start new instances
    DEPRECATED,  // Can complete existing, no new instances
    RETIRED      // No longer available
}

class DeprecationManager(
    private val processRepository: ProcessRepository,
    private val stateStore: StateStore
) {
    
    fun deprecateVersion(key: String, version: WorkflowVersion) {
        processRepository.updateStatus(
            key,
            version,
            DefinitionStatus.DEPRECATED,
            deprecatedAt = Instant.now()
        )
        
        logger.info("Deprecated workflow $key version $version")
    }
    
    fun retireVersion(key: String, version: WorkflowVersion) {
        // Check for running instances
        val runningInstances = stateStore.getRunningInstancesByVersion(key, version)
        
        if (runningInstances.isNotEmpty()) {
            throw RetirementException(
                "Cannot retire version with ${runningInstances.size} running instances"
            )
        }
        
        processRepository.updateStatus(
            key,
            version,
            DefinitionStatus.RETIRED,
            retiredAt = Instant.now()
        )
        
        logger.info("Retired workflow $key version $version")
    }
    
    fun startProcess(
        key: String,
        version: WorkflowVersion,
        variables: Map<String, Any>
    ): String {
        val metadata = processRepository.getMetadata(key, version)
        
        when (metadata.status) {
            DefinitionStatus.ACTIVE -> {
                // OK to start
            }
            DefinitionStatus.DEPRECATED -> {
                throw DeprecatedVersionException(
                    "Version $version is deprecated, use latest version"
                )
            }
            DefinitionStatus.RETIRED -> {
                throw RetiredVersionException(
                    "Version $version is retired and no longer available"
                )
            }
        }
        
        return workflowEngine.startProcess(key, version, variables)
    }
}
```

## Change Patterns

### Backward Compatible Changes

Changes that don't break existing instances.

**Safe Changes:**

- Adding new optional nodes
- Adding new variables with defaults
- Adding new outgoing edges from gateways
- Changing node names/descriptions
- Adding compensation handlers

**Example:**

```kotlin
// Version 1.0.0
{
  "nodes": [
    {"id": "validate", "type": "serviceTask"},
    {"id": "process", "type": "serviceTask"}
  ]
}

// Version 1.1.0 - Added optional notification (backward compatible)
{
  "nodes": [
    {"id": "validate", "type": "serviceTask"},
    {"id": "process", "type": "serviceTask"},
    {"id": "notify", "type": "serviceTask"}  // New optional node
  ],
  "variables": {
    "sendNotification": {"type": "boolean", "default": false}  // New optional variable
  }
}
```

### Breaking Changes

Changes that require migration.

**Breaking Changes:**

- Removing nodes
- Removing variables
- Changing variable types
- Changing node types
- Removing edges
- Changing gateway logic

**Example:**

```kotlin
// Version 1.0.0
{
  "variables": {
    "amount": {"type": "number"}
  }
}

// Version 2.0.0 - Changed amount to Money type (breaking change)
{
  "variables": {
    "amount": {
      "type": "object",
      "properties": {
        "value": {"type": "number"},
        "currency": {"type": "string"}
      }
    }
  }
}

// Migration required
class AmountMigration : VariableMigration {
    override fun migrate(oldValue: Any): Any {
        val numericAmount = oldValue as Number
        return mapOf(
            "value" to numericAmount,
            "currency" to "USD"  // Default currency
        )
    }
}
```

### Patch/GetVersion API (Temporal Pattern)

Use version markers in workflow code.

```kotlin
class OrderWorkflow {
    
    @WorkflowMethod
    fun processOrder(orderId: String) {
        validateOrder(orderId)
        
        // Version 1: Simple payment
        // Version 2: Added fraud check
        val version = Workflow.getVersion("fraud-check", Workflow.DEFAULT_VERSION, 2)
        
        if (version >= 2) {
            checkForFraud(orderId)
        }
        
        processPayment(orderId)
        shipOrder(orderId)
    }
}
```

## Best Practices

1. **Use Semantic Versioning**: Clear version numbering
2. **Test Migrations**: Test migration paths before production
3. **Document Changes**: Maintain changelog for each version
4. **Gradual Rollout**: Use canary deployments for new versions
5. **Monitor Both Versions**: Track metrics for old and new versions
6. **Plan Deprecation**: Set deprecation timelines
7. **Automate Migration**: Script common migration patterns
8. **Version APIs**: Version external service contracts
9. **Backward Compatibility**: Prefer backward compatible changes
10. **Archive Old Versions**: Keep old versions for audit/compliance

## Migration Checklist

- [ ] Identify breaking vs non-breaking changes
- [ ] Create migration script
- [ ] Test migration on copy of production data
- [ ] Document migration steps
- [ ] Plan rollback strategy
- [ ] Schedule maintenance window (if needed)
- [ ] Notify stakeholders
- [ ] Execute migration
- [ ] Verify migrated instances
- [ ] Monitor for issues
- [ ] Update documentation

## Resources

- [Temporal Versioning](https://docs.temporal.io/workflows#versioning)
- [Camunda Migration](https://docs.camunda.org/manual/latest/user-guide/process-engine/process-instance-migration/)
- [Semantic Versioning](https://semver.org/)

## Next Steps

- Review [Workflow Monitoring](./workflow-monitoring.md)
- Explore [Human Task Management](./human-task-management.md)
- Learn about [Compensation and Error Handling](./compensation-error-handling.md)
