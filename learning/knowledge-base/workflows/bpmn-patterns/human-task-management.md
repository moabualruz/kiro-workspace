# Human Task Management

## Introduction

Human tasks represent work that requires human interaction in workflows. This document covers task assignment strategies, inbox patterns, escalation mechanisms, and delegation workflows.

## Task Assignment Strategies

### Direct Assignment

Assign task to a specific user.

```kotlin
@UserTask(
    id = "approve-request",
    assignee = "\${requestApprover}"
)
class ApproveRequestTask

// JSON Definition
{
  "id": "approve-request",
  "type": "userTask",
  "properties": {
    "assignee": "${requestApprover}"
  }
}
```

### Candidate Users

Pool of users who can claim the task.

```kotlin
@UserTask(
    id = "review-application",
    candidateUsers = ["user1", "user2", "user3"]
)
class ReviewApplicationTask

// Task Service
class TaskService {
    fun claimTask(taskId: String, userId: String) {
        val task = taskRepository.findById(taskId)
            ?: throw TaskNotFoundException(taskId)
        
        if (task.assignee != null) {
            throw TaskAlreadyClaimedException("Task already claimed by ${task.assignee}")
        }
        
        if (userId !in task.candidateUsers) {
            throw UnauthorizedException("User $userId not in candidate list")
        }
        
        task.assignee = userId
        task.claimedAt = Instant.now()
        taskRepository.save(task)
        
        eventBus.publish(TaskClaimedEvent(taskId, userId))
    }
}
```

### Candidate Groups

Assign to groups/roles.

```kotlin
@UserTask(
    id = "manager-approval",
    candidateGroups = ["managers", "senior-managers"]
)
class ManagerApprovalTask

// Group-based query
class TaskQueryService {
    fun getTasksForUser(userId: String): List<UserTask> {
        val userGroups = userService.getUserGroups(userId)
        
        return taskRepository.findByCandidateGroupsIn(userGroups)
            .filter { it.assignee == null || it.assignee == userId }
    }
}
```

### Dynamic Assignment

Calculate assignee at runtime.

```kotlin
@UserTask(
    id = "dynamic-approval",
    assignee = "\${assignmentService.selectApprover(amount, department)}"
)
class DynamicApprovalTask

class AssignmentService {
    fun selectApprover(amount: BigDecimal, department: String): String {
        return when {
            amount > 10000 -> "senior-manager"
            amount > 1000 -> "manager-$department"
            else -> "supervisor-$department"
        }
    }
}
```

### Load Balancing

Distribute tasks evenly across users.

```kotlin
class LoadBalancedAssignmentService {
    fun assignTask(task: UserTask, candidateUsers: List<String>): String {
        val userWorkloads = candidateUsers.associateWith { userId ->
            taskRepository.countActiveTasksByAssignee(userId)
        }
        
        // Assign to user with least tasks
        return userWorkloads.minByOrNull { it.value }?.key
            ?: candidateUsers.first()
    }
}
```

## Inbox Patterns

### Personal Inbox

Tasks assigned to or claimable by a user.

```kotlin
data class TaskInbox(
    val assigned: List<UserTask>,      // Tasks assigned to me
    val claimable: List<UserTask>,     // Tasks I can claim
    val delegated: List<UserTask>      // Tasks I delegated
)

class InboxService {
    fun getInbox(userId: String): TaskInbox {
        val userGroups = userService.getUserGroups(userId)
        
        val assigned = taskRepository.findByAssignee(userId)
        
        val claimable = taskRepository.findUnclaimedTasks()
            .filter { task ->
                userId in task.candidateUsers ||
                task.candidateGroups.any { it in userGroups }
            }
        
        val delegated = taskRepository.findByDelegator(userId)
        
        return TaskInbox(assigned, claimable, delegated)
    }
}
```

### Team Inbox

Shared inbox for a team or group.

```kotlin
class TeamInboxService {
    fun getTeamInbox(groupId: String): List<UserTask> {
        return taskRepository.findByCandidateGroup(groupId)
            .filter { it.assignee == null }
            .sortedByDescending { it.priority }
            .sortedBy { it.dueDate }
    }
}
```

### Priority Inbox

Organize tasks by priority and due date.

```kotlin
data class PriorityInbox(
    val overdue: List<UserTask>,
    val dueToday: List<UserTask>,
    val dueSoon: List<UserTask>,
    val normal: List<UserTask>
)

class PriorityInboxService {
    fun getPriorityInbox(userId: String): PriorityInbox {
        val tasks = inboxService.getInbox(userId).assigned
        val now = Instant.now()
        val today = LocalDate.now()
        
        return PriorityInbox(
            overdue = tasks.filter { it.dueDate?.isBefore(now) == true },
            dueToday = tasks.filter { 
                it.dueDate?.let { LocalDate.ofInstant(it, ZoneId.systemDefault()) == today } == true 
            },
            dueSoon = tasks.filter {
                it.dueDate?.let { 
                    val dueDate = LocalDate.ofInstant(it, ZoneId.systemDefault())
                    dueDate.isAfter(today) && dueDate.isBefore(today.plusDays(3))
                } == true
            },
            normal = tasks.filter { it.dueDate == null || it.dueDate.isAfter(now.plus(Duration.ofDays(3))) }
        )
    }
}
```

## Escalation Strategies

### Time-Based Escalation

Escalate if task not completed within SLA.

```kotlin
@UserTask(
    id = "approve-request",
    assignee = "\${manager}",
    dueDate = "\${now() + duration('P2D')}"
)
@BoundaryEvent(
    attachedTo = "approve-request",
    type = BoundaryEventType.TIMER,
    timerDuration = "PT48H",
    interrupting = false
)
fun escalateApproval(@Variable taskId: String) {
    val task = taskService.getTask(taskId)
    
    // Escalate to senior manager
    val seniorManager = userService.getSeniorManager(task.assignee)
    
    taskService.escalate(
        taskId = taskId,
        escalateTo = seniorManager,
        reason = "SLA exceeded"
    )
    
    notificationService.sendEscalation(
        to = seniorManager,
        subject = "Escalated: ${task.name}",
        body = "Task ${task.name} has exceeded SLA and requires your attention"
    )
}
```

### Hierarchical Escalation

Escalate up the management chain.

```kotlin
class HierarchicalEscalationService {
    fun escalateTask(taskId: String) {
        val task = taskService.getTask(taskId)
        val currentAssignee = task.assignee ?: throw IllegalStateException("Task not assigned")
        
        val escalationChain = userService.getEscalationChain(currentAssignee)
        val nextLevel = escalationChain.firstOrNull()
            ?: throw EscalationException("No escalation path available")
        
        taskService.reassign(
            taskId = taskId,
            newAssignee = nextLevel,
            reason = "Escalated from $currentAssignee"
        )
        
        taskRepository.saveEscalationHistory(
            EscalationHistory(
                taskId = taskId,
                fromUser = currentAssignee,
                toUser = nextLevel,
                timestamp = Instant.now(),
                reason = "Hierarchical escalation"
            )
        )
    }
}
```

### Workload-Based Escalation

Escalate if user has too many tasks.

```kotlin
class WorkloadEscalationService {
    fun checkAndEscalate(userId: String, maxTasks: Int = 10) {
        val activeTasks = taskRepository.countActiveTasksByAssignee(userId)
        
        if (activeTasks > maxTasks) {
            val overloadedTasks = taskRepository.findByAssignee(userId)
                .sortedBy { it.priority }
                .take(activeTasks - maxTasks)
            
            overloadedTasks.forEach { task ->
                val alternativeAssignee = findAlternativeAssignee(task)
                
                taskService.reassign(
                    taskId = task.id,
                    newAssignee = alternativeAssignee,
                    reason = "Workload balancing"
                )
            }
        }
    }
    
    private fun findAlternativeAssignee(task: UserTask): String {
        val candidateUsers = task.candidateUsers.ifEmpty {
            userService.getUsersByGroups(task.candidateGroups)
        }
        
        return candidateUsers
            .map { it to taskRepository.countActiveTasksByAssignee(it) }
            .minByOrNull { it.second }
            ?.first
            ?: throw EscalationException("No alternative assignee found")
    }
}
```

## Delegation

### Temporary Delegation

Delegate task while retaining ownership.

```kotlin
class DelegationService {
    fun delegateTask(
        taskId: String,
        delegator: String,
        delegatee: String,
        reason: String
    ) {
        val task = taskService.getTask(taskId)
        
        if (task.assignee != delegator) {
            throw UnauthorizedException("Only assignee can delegate task")
        }
        
        task.delegatee = delegatee
        task.delegator = delegator
        task.delegatedAt = Instant.now()
        task.delegationReason = reason
        taskRepository.save(task)
        
        notificationService.sendDelegation(
            to = delegatee,
            subject = "Task Delegated: ${task.name}",
            body = "$delegator has delegated task ${task.name} to you. Reason: $reason"
        )
        
        eventBus.publish(TaskDelegatedEvent(taskId, delegator, delegatee))
    }
    
    fun reclaimTask(taskId: String, delegator: String) {
        val task = taskService.getTask(taskId)
        
        if (task.delegator != delegator) {
            throw UnauthorizedException("Only delegator can reclaim task")
        }
        
        task.delegatee = null
        task.delegator = null
        task.delegatedAt = null
        task.delegationReason = null
        taskRepository.save(task)
        
        eventBus.publish(TaskReclaimedEvent(taskId, delegator))
    }
}
```

### Permanent Reassignment

Transfer task ownership.

```kotlin
class ReassignmentService {
    fun reassignTask(
        taskId: String,
        currentAssignee: String,
        newAssignee: String,
        reason: String
    ) {
        val task = taskService.getTask(taskId)
        
        if (task.assignee != currentAssignee) {
            throw UnauthorizedException("Only assignee can reassign task")
        }
        
        task.assignee = newAssignee
        task.reassignedAt = Instant.now()
        task.reassignmentReason = reason
        taskRepository.save(task)
        
        taskRepository.saveReassignmentHistory(
            ReassignmentHistory(
                taskId = taskId,
                fromUser = currentAssignee,
                toUser = newAssignee,
                timestamp = Instant.now(),
                reason = reason
            )
        )
        
        notificationService.sendReassignment(
            to = newAssignee,
            subject = "Task Assigned: ${task.name}",
            body = "Task ${task.name} has been reassigned to you from $currentAssignee"
        )
        
        eventBus.publish(TaskReassignedEvent(taskId, currentAssignee, newAssignee))
    }
}
```

## Task Lifecycle

```
┌─────────┐
│ CREATED │
└────┬────┘
     │ assign() / claim()
     ▼
┌──────────┐
│ ASSIGNED │◄──────┐
└────┬─────┘       │
     │             │ delegate()
     │ delegate()  │
     ▼             │
┌───────────┐      │
│ DELEGATED │──────┘
└───────────┘
     │
     │ complete() / cancel()
     ▼
┌───────────┐
│ COMPLETED │
└───────────┘
```

## Best Practices

1. **Clear Assignment Rules**: Document who can claim/complete tasks
2. **SLA Monitoring**: Track task completion times
3. **Escalation Policies**: Define clear escalation paths
4. **Workload Balancing**: Distribute tasks evenly
5. **Notification Strategy**: Don't overwhelm users with notifications
6. **Audit Trail**: Log all task state changes
7. **Priority Management**: Use priority levels effectively
8. **Due Date Enforcement**: Set realistic due dates
9. **Delegation Policies**: Define when delegation is appropriate
10. **Inbox Organization**: Provide filtering and sorting options

## Resources

- [Camunda Task Management](https://docs.camunda.org/manual/latest/user-guide/process-engine/tasklist/)
- [BPMN User Tasks](https://www.omg.org/spec/BPMN/2.0/)

## Next Steps

- Review [Workflow Monitoring](./workflow-monitoring.md)
- Explore [Timer Events and Scheduling](./timer-events-scheduling.md)
- Learn about [Compensation and Error Handling](./compensation-error-handling.md)
