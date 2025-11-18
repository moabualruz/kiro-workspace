---
inclusion: always
---

# Automatic Correction of Boilerplates, Templates, and Workspace Rules

**Agent Hook**: This process is automated by the "Boilerplate Auto-Correction Hook". This document provides the rules for manual correction or hook reference.

## Core Principle

**When any generated file has any issue, fix both the file AND the source that generated it.**

This ensures continuous improvement and prevents recurring issues across all future generations.

## Correction Process

Whenever any generated file has any issue — even trivial issues like:

- Whitespace or formatting
- Linting errors
- Incorrect casing or naming
- Wrong folder placement
- Missing or incorrect imports
- Missing details or incomplete implementation
- Type errors or compilation issues
- Style violations

You MUST follow this process:

### 1. Fix the Issue Immediately

Correct the problem in the generated file right away. Don't leave broken code.

### 2. Identify the Source

Determine where the faulty pattern came from:

- **Boilerplate**: `/boilerplates/<project-name>/`
- **Template**: `/templates/`
- **Best Practice**: `/best-practices/`
- **Steering Rule**: `.kiro/steering/`
- **Spec File**: `.kiro/specs/<project-name>/`
- **Style Guide**: `/style-guides/`
- **Automation Script**: `/automation/`
- **Project Context**: `.kiro/specs/<project-name>/context/`

### 3. Update the Source File

Make the correction inside the workspace file that produced the faulty output.

**Examples:**

- If a boilerplate generated incorrect imports → Update the boilerplate
- If a template had wrong formatting → Update the template
- If a steering rule suggested bad patterns → Update the steering rule
- If a style guide was incomplete → Update the style guide

### 4. Ensure Forward Propagation

All future generations must:

- Use the updated boilerplate/rule
- Not reintroduce the same issue
- Benefit from the correction automatically

### 5. Scope to Relevant Languages/Frameworks

Apply corrections to files relevant to the project's language/framework:

- **TypeScript project issue** → Update TypeScript boilerplates/rules
- **Python project issue** → Update Python boilerplates/rules
- **React component issue** → Update React templates/rules

**Do NOT** update unrelated language/framework files unless explicitly instructed.

### 6. Confirm the Fix

After fixing, briefly confirm:

1. **What issue was found**: Describe the problem
2. **What file was fixed**: The generated file that had the issue
3. **Which boilerplate/rule was updated**: The source file that was corrected
4. **What was changed**: The specific correction made to prevent recurrence

## Examples

### Example 1: Import Path Issue

**Issue Found**: Generated TypeScript file has incorrect relative import path

```typescript
// Generated file: projects/my-api/src/services/user.service.ts
import { User } from '../models/user'; // ❌ Wrong path
```

**Actions:**

1. **Fix the file**:

   ```typescript
   import { User } from '../entities/user.entity'; // ✅ Correct path
   ```

2. **Identify source**: `/boilerplates/nestjs-service/service.template.ts`

3. **Update boilerplate**:

   ```typescript
   // Before
   import { {{EntityName}} } from '../models/{{entity-file}}';
   
   // After
   import { {{EntityName}} } from '../entities/{{entity-file}}.entity';
   ```

4. **Confirm**:
   - Issue: Incorrect import path pattern in NestJS service
   - Fixed: `projects/my-api/src/services/user.service.ts`
   - Updated: `/boilerplates/nestjs-service/service.template.ts`
   - Change: Corrected import path to use `../entities/` and `.entity` suffix

### Example 2: Missing Error Handling

**Issue Found**: Generated API endpoint missing try-catch block

```typescript
// Generated file: projects/my-api/src/controllers/user.controller.ts
async getUser(id: string) {
  return this.userService.findById(id); // ❌ No error handling
}
```

**Actions:**

1. **Fix the file**:

   ```typescript
   async getUser(id: string) {
     try {
       return this.userService.findById(id);
     } catch (error) {
       throw new NotFoundException(`User ${id} not found`);
     }
   }
   ```

2. **Identify source**: `.kiro/specs/my-api/context/standards.md`

3. **Update standards**:

   ```markdown
   ## Error Handling
   
   - All async controller methods MUST include try-catch blocks
   - Throw appropriate HTTP exceptions (NotFoundException, BadRequestException, etc.)
   - Never let unhandled errors propagate to the client
   ```

4. **Confirm**:
   - Issue: Missing error handling in controller method
   - Fixed: `projects/my-api/src/controllers/user.controller.ts`
   - Updated: `.kiro/specs/my-api/context/standards.md`
   - Change: Added explicit error handling requirement for all async methods

### Example 3: Formatting Issue

**Issue Found**: Generated React component has inconsistent spacing

```tsx
// Generated file: projects/my-web/src/components/Button.tsx
export const Button = ({label}:{label:string}) => { // ❌ No spaces
  return <button>{label}</button>
}
```

**Actions:**

1. **Fix the file**:

   ```tsx
   export const Button = ({ label }: { label: string }) => {
     return <button>{label}</button>;
   };
   ```

2. **Identify source**: `/boilerplates/react-component/component.template.tsx`

3. **Update boilerplate**:

   ```tsx
   // Before
   export const {{ComponentName}} = ({{{props}}}:{{{propsType}}}) => {
   
   // After
   export const {{ComponentName}} = ({ {{props}} }: { {{propsType}} }) => {
   ```

4. **Confirm**:
   - Issue: Inconsistent spacing in component props destructuring
   - Fixed: `projects/my-web/src/components/Button.tsx`
   - Updated: `/boilerplates/react-component/component.template.tsx`
   - Change: Added proper spacing around destructured props and type annotations

## When to Apply

Apply this rule:

- ✅ During task execution when generating code
- ✅ When creating files from boilerplates
- ✅ When applying templates
- ✅ When following steering rules that produce incorrect output
- ✅ After any linting, type-checking, or compilation errors
- ✅ When user reports issues with generated code

Do NOT apply:

- ❌ To user-written code (unless explicitly asked)
- ❌ To third-party dependencies
- ❌ To issues in existing project code that wasn't generated by Kiro

## Benefits

- **Self-improving workspace**: Rules get better over time
- **Fewer repeated mistakes**: Fix once, benefit forever
- **Consistent quality**: All projects benefit from corrections
- **Knowledge capture**: Lessons learned are encoded in workspace files
- **Reduced manual intervention**: Automation improves automatically

## Tracking Improvements

Consider documenting significant corrections in:

- `/knowledge-base/corrections-log.md` - Track major pattern fixes
- Commit messages when updating workspace files
- Comments in boilerplates explaining why certain patterns are used

This creates a learning history for the workspace.
