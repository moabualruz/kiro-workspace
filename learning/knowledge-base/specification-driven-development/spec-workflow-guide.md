# Spec Workflow Visual Guide

## The Complete Workflow

```mermaid
stateDiagram-v2
    [*] --> Requirements : Initial Creation
    
    Requirements : Write Requirements
    Design : Write Design
    Tasks : Write Tasks
    
    Requirements --> ReviewReq : Complete Requirements
    ReviewReq --> Requirements : Feedback/Changes Requested
    ReviewReq --> Design : Explicit Approval
    
    Design --> ReviewDesign : Complete Design
    ReviewDesign --> Design : Feedback/Changes Requested
    ReviewDesign --> Tasks : Explicit Approval
    
    Tasks --> ReviewTasks : Complete Tasks
    ReviewTasks --> Tasks : Feedback/Changes Requested
    ReviewTasks --> [*] : Explicit Approval
    
    Execute : Execute Task
    
    state "Entry Points" as EP {
        [*] --> Requirements : Update
        [*] --> Design : Update
        [*] --> Tasks : Update
        [*] --> Execute : Execute task
    }
    
    Execute --> [*] : Complete
```

## Phase 1: Requirements Gathering

### Input

- Rough idea or feature request
- Business documents (optional)
- Stakeholder input

### Process

```mermaid
graph LR
    A[Rough Idea] --> B[Generate Initial Requirements]
    B --> C[Review with User]
    C --> D{Approved?}
    D -->|No| E[Refine Requirements]
    E --> C
    D -->|Yes| F[Requirements Complete]
```

### Activities

1. **Generate Initial Requirements**
   - Create requirements.md file
   - Write Introduction and Glossary
   - Create user stories
   - Write acceptance criteria using EARS patterns
   - Ensure INCOSE quality compliance

2. **Review with User**
   - Present requirements document
   - Ask: "Do the requirements look good?"
   - Collect feedback

3. **Refine Requirements**
   - Address user feedback
   - Clarify ambiguities
   - Add missing requirements
   - Fix quality issues

4. **Iterate Until Approved**
   - Repeat review and refinement
   - Get explicit approval
   - Move to design phase

### Output

- `specs/<feature-name>/requirements.md`
- Approved by user
- Ready for design phase

### Example Timeline

- Simple feature: 1-2 hours
- Medium feature: 2-4 hours
- Complex feature: 4-8 hours

---

## Phase 2: Design Document

### Input

- Approved requirements.md
- Technical constraints
- Architecture guidelines

### Process

```mermaid
graph LR
    A[Approved Requirements] --> B[Conduct Research]
    B --> C[Generate Initial Design]
    C --> D[Review with User]
    D --> E{Approved?}
    E -->|No| F[Refine Design]
    F --> D
    E -->|Yes| G[Design Complete]
```

### Activities

1. **Conduct Research**
   - Identify areas needing research
   - Research best practices
   - Research patterns and approaches
   - Document findings

2. **Generate Initial Design**
   - Create design.md file
   - Write Overview
   - Define Architecture
   - Specify Components
   - Define Data Models
   - Plan Error Handling
   - Define Testing Strategy

3. **Review with User**
   - Present design document
   - Ask: "Does the design look good?"
   - Collect feedback

4. **Refine Design**
   - Address user feedback
   - Clarify technical decisions
   - Add missing details
   - Update architecture

5. **Iterate Until Approved**
   - Repeat review and refinement
   - Get explicit approval
   - Move to tasks phase

### Output

- `specs/<feature-name>/design.md`
- Approved by user
- Ready for task breakdown

### Example Timeline

- Simple feature: 2-4 hours
- Medium feature: 4-8 hours
- Complex feature: 8-16 hours

---

## Phase 3: Implementation Tasks

### Input

- Approved requirements.md
- Approved design.md
- Implementation constraints

### Process

```mermaid
graph LR
    A[Approved Design] --> B[Generate Task List]
    B --> C[Review with User]
    C --> D{Approved?}
    D -->|No| E[Refine Tasks]
    E --> C
    D -->|Yes| F{Optional Tasks?}
    F -->|Keep Optional| G[Tasks Complete]
    F -->|Make All Required| H[Remove * Markers]
    H --> G
```

### Activities

1. **Generate Task List**
   - Create tasks.md file
   - Break design into tasks
   - Add research steps (X.0)
   - Trace to requirements
   - Reference design sections
   - Mark optional tasks with `*`

2. **Review with User**
   - Present task list
   - Ask about optional tasks
   - Options: "Keep optional" or "Make all required"
   - Collect feedback

3. **Refine Tasks**
   - Address user feedback
   - Adjust task granularity
   - Clarify task descriptions
   - Update requirements tracing

4. **Handle Optional Tasks**
   - If "Keep optional": Leave `*` markers
   - If "Make all required": Remove `*` markers

5. **Finalize Tasks**
   - Get explicit approval
   - Ready for execution

### Output

- `specs/<feature-name>/tasks.md`
- Approved by user
- Ready for implementation

### Example Timeline

- Simple feature: 1-2 hours
- Medium feature: 2-4 hours
- Complex feature: 4-8 hours

---

## Task Execution Phase

### Input

- Approved tasks.md
- Approved requirements.md
- Approved design.md

### Process

```mermaid
graph TD
    A[Select Task] --> B[Read Spec Files]
    B --> C[Execute Research Step]
    C --> D[Document Findings]
    D --> E[Implement Sub-tasks]
    E --> F[Update Task Status]
    F --> G{All Sub-tasks Done?}
    G -->|No| E
    G -->|Yes| H[Mark Task Complete]
    H --> I[Stop for Review]
```

### Activities

1. **Select Task**
   - Choose next task from list
   - Verify dependencies complete
   - Check if optional (can skip)

2. **MANDATORY: Load Task Specifications**
   - **If Properly Linked**: Read the specific requirements (`_Requirements: X, Y_`) and design sections (`_Design Sections: A, B_`)
   - **If Not Linked**: Follow the fallback process below
   - **Understand Task Goal**: The linked specs define WHAT the task must accomplish and HOW it fits into the system
   - **Cannot Proceed Without Understanding**: Implementation without reading relevant specs violates the methodology

**CRITICAL: Correct Task Format**
- Parent task checkbox: `[ ] X.` (e.g., `[ ] 8.`)
- Research step: `[ ] X.1` (always first sub-task - NO X.0!)
- Implementation steps: `[ ] X.2`, `[ ] X.3`, `[ ] X.4` etc. (continuing from research)
- **NEVER use .0 anywhere** - decimal numbers ALWAYS start from .1!

### Fallback Process: When Task Linking is Missing

**If a task lacks `_Requirements:` or `_Design Sections:` links:**

1. **Analyze Task Description**
   - Read the task description and sub-tasks
   - Identify what functionality is being implemented

2. **Search Requirements Document**
   - Read `requirements.md` to find relevant requirements
   - Look for requirements that match the task's functionality
   - Note requirement numbers/identifiers

3. **Search Design Document**
   - Read `design.md` to find relevant design sections
   - If design lacks numbered sections, identify relevant content areas
   - Note design section numbers or content areas

4. **Update Task with Proper Links**
   - Add `_Requirements: X, Y_` to the task
   - Add `_Design Sections: A, B_` to the task
   - If design needs sectioning, suggest updating `design.md`

5. **Alternative: Include Full Context in Task**
   - If updating specs isn't feasible, add to task description:
     - "Read requirements.md sections X, Y for requirements"
     - "Read design.md sections A, B for design guidance"
   - Or: "Read entire requirements.md and design.md for context"

6. **Document for Future Improvement**
   - Note that specs need better linking for future tasks
   - Suggest spec updates to the team

3. **Execute Research Step**
   - Read referenced design sections
   - Read referenced requirements
   - Research best practices
   - Document findings

4. **Implement Sub-tasks**
   - Execute each sub-task
   - Write code
   - Update task status
   - Skip optional tasks if desired

5. **Complete Task**
   - Mark all sub-tasks complete
   - Mark parent task complete
   - Stop for user review

6. **User Review**
   - User reviews implementation
   - User decides next task
   - Repeat for next task

### Output

- Implemented code
- Updated task status
- Context files (research, implementation notes)

### Example Timeline per Task

- Simple task: 1-4 hours
- Medium task: 4-8 hours
- Complex task: 8-16 hours

---

## Approval Gates

### Gate 1: Requirements Approval

**Question**: "Do the requirements look good? If so, we can move on to the design."

**Options**:

- ✅ "Yes" / "Approved" / "Looks good" → Proceed to design
- ❌ "No" / "Changes needed" → Refine requirements
- 💬 Specific feedback → Address feedback, then ask again

**Required**: Explicit approval before proceeding

### Gate 2: Design Approval

**Question**: "Does the design look good? If so, we can move on to the implementation plan."

**Options**:

- ✅ "Yes" / "Approved" / "Looks good" → Proceed to tasks
- ❌ "No" / "Changes needed" → Refine design
- 💬 Specific feedback → Address feedback, then ask again

**Required**: Explicit approval before proceeding

### Gate 3: Tasks Approval

**Question**: "The current task list marks some tasks (e.g. unit tests, documentation) as optional to focus on core features first."

**Options**:

- "Keep optional tasks (faster MVP)" → Keep `*` markers
- "Make all tasks required (comprehensive from start)" → Remove `*` markers
- 💬 Specific feedback → Address feedback, then ask again

**Required**: Explicit choice before proceeding

---

## Iteration Patterns

### Requirements Iteration

```mermaid
graph LR
    A[Initial Requirements] --> B[User Review]
    B --> C{Issues?}
    C -->|Yes| D[Identify Issues]
    D --> E[Fix Issues]
    E --> B
    C -->|No| F[Approved]
```

**Common Issues**:

- Vague language
- Missing requirements
- Ambiguous criteria
- EARS pattern violations
- INCOSE quality issues

### Design Iteration

```mermaid
graph LR
    A[Initial Design] --> B[User Review]
    B --> C{Issues?}
    C -->|Yes| D[Identify Issues]
    D --> E[Fix Issues]
    E --> B
    C -->|No| F[Approved]
```

**Common Issues**:

- Missing components
- Unclear architecture
- Incomplete data models
- Missing error handling
- Insufficient detail

### Tasks Iteration

```mermaid
graph LR
    A[Initial Tasks] --> B[User Review]
    B --> C{Issues?}
    C -->|Yes| D[Identify Issues]
    D --> E[Fix Issues]
    E --> B
    C -->|No| F[Approved]
```

**Common Issues**:

- Tasks too large
- Tasks too small
- Missing requirements tracing
- Missing research steps
- Incorrect optional marking

---

## File Evolution

### Initial Creation

```
specs/<feature-name>/
└── requirements.md (created)
```

### After Requirements Approval

```
specs/<feature-name>/
├── requirements.md (approved)
└── design.md (created)
```

### After Design Approval

```
specs/<feature-name>/
├── requirements.md (approved)
├── design.md (approved)
└── tasks.md (created)
```

### During Task Execution

```
specs/<feature-name>/
├── requirements.md (approved)
├── design.md (approved)
├── tasks.md (in progress)
└── context/
    ├── research-1.md
    ├── implementation-1.md
    ├── research-2.md
    └── implementation-2.md
```

---

## Decision Points

### When to Create a Spec?

✅ **Create a spec when**:

- Building a new feature
- Making significant changes
- Adding complex functionality
- Need clear requirements
- Multiple developers involved
- Compliance required

❌ **Don't create a spec for**:

- Bug fixes
- Minor tweaks
- Obvious changes
- Urgent hotfixes
- Trivial updates

### When to Update a Spec?

✅ **Update when**:

- Requirements change
- Design evolves
- New tasks needed
- Scope expands
- Approach changes

❌ **Don't update for**:

- Implementation details
- Code refactoring
- Bug fixes
- Minor adjustments

### When to Skip Optional Tasks?

✅ **Skip optional tasks when**:

- Building MVP
- Time constrained
- Prototyping
- Proof of concept
- Rapid iteration

❌ **Don't skip when**:

- Production release
- Critical features
- Compliance required
- High quality needed
- Long-term maintenance

---

## Success Metrics

### Requirements Phase

- ✅ All terms defined in Glossary
- ✅ All requirements use EARS patterns
- ✅ All criteria pass INCOSE quality rules
- ✅ User explicitly approves
- ✅ No ambiguous language

### Design Phase

- ✅ All requirements addressed
- ✅ Architecture clearly defined
- ✅ Components specified
- ✅ Data models complete
- ✅ Error handling planned
- ✅ Testing strategy defined
- ✅ User explicitly approves

### Tasks Phase

- ✅ All tasks trace to requirements
- ✅ Research steps present
- ✅ Design sections referenced
- ✅ Tasks build incrementally
- ✅ Optional tasks marked correctly
- ✅ User explicitly approves

### Execution Phase

- ✅ Research completed first
- ✅ Findings documented
- ✅ Code implements design
- ✅ Requirements satisfied
- ✅ Task status updated
- ✅ User reviews progress

---

## Common Pitfalls

### ❌ Skipping Approval Gates

**Problem**: Moving to next phase without explicit approval
**Solution**: Always ask and wait for explicit "yes"

### ❌ Vague Requirements

**Problem**: Using ambiguous language in requirements
**Solution**: Use EARS patterns and INCOSE quality rules

### ❌ Design Without Requirements

**Problem**: Creating design before requirements approved
**Solution**: Follow the workflow strictly

### ❌ Tasks Without Tracing

**Problem**: Tasks don't reference requirements
**Solution**: Add `_Requirements: X, Y_` to every task

### ❌ Skipping Research

**Problem**: Implementing without research step
**Solution**: Always execute X.0 research step first

### ❌ Auto-Proceeding

**Problem**: Moving to next task without user approval
**Solution**: Stop after each task for user review

---

## Tips for Success

1. **Be Patient**: Don't rush through phases
2. **Be Specific**: Avoid vague language
3. **Be Thorough**: Address all requirements
4. **Be Iterative**: Expect multiple rounds
5. **Be Explicit**: Get clear approvals
6. **Be Traceable**: Link everything
7. **Be Research-Driven**: Ground in best practices
8. **Be Incremental**: One task at a time

---

## Example Workflow Session

For complete templates and formats, see [spec-file-formats.md](spec-file-formats.md).

### Session 1: Requirements (2 hours)

```
Developer: Writes initial requirements.md
          - Creates user stories
          - Writes acceptance criteria using EARS
          - Defines glossary terms

Developer: Reviews requirements
          - Checks EARS patterns
          - Verifies INCOSE quality
          - Identifies gaps

Developer: Refines requirements
          - Adds password reset functionality
          - Clarifies ambiguous criteria
          - Completes glossary

Developer: ✅ Requirements finalized, moving to design
```

### Session 2: Design (3 hours)

```
Developer: Writes initial design.md
          - Defines architecture
          - Specifies components
          - Plans data models

Developer: Reviews design
          - Checks all requirements addressed
          - Evaluates technical decisions
          - Identifies improvements

Developer: Refines design
          - Changes to JWT tokens instead of sessions
          - Updates security model
          - Clarifies error handling

Developer: ✅ Design finalized, moving to tasks
```

### Session 3: Tasks (1 hour)

```
Developer: Writes initial tasks.md
          - Breaks down design into tasks
          - Adds research steps
          - Traces to requirements

Developer: Reviews tasks
          - Checks task granularity
          - Verifies traceability
          - Marks optional tasks

Developer: Finalizes tasks
          - Keeps optional tasks for MVP approach
          - Confirms task order
          - Validates completeness

Developer: ✅ Tasks finalized, ready for implementation
```

### Session 4+: Implementation (ongoing)

```
Developer: Starts task 1
          - Reads requirements and design
          - Completes research step
          - Implements sub-tasks
          ✅ Task 1 complete

Developer: Starts task 2
          - Follows same process
          - Documents decisions
          - Updates task status
          ✅ Task 2 complete

[Repeat until all tasks complete]
```

---

## Conclusion

The spec workflow provides a structured, systematic approach to building features. By following the three phases (requirements, design, tasks) with explicit approval gates, teams can build with confidence and clarity.

The key is discipline: resist the urge to skip phases, and invest time in thoughtful planning before implementation.
