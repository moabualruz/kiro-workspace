# SvelteKit Standards

**Command**: Leverage reactivity. TypeScript first. Offline-first design. Progressive enhancement.

## Standards

| Aspect | Requirement | Enforcement |
|--------|-------------|-------------|
| **Naming** | PascalCase components, camelCase variables, kebab-case routes | Code review checks |
| **Reactivity** | Use $: declarations, avoid manual updates | Type checking |
| **TypeScript** | Strict mode, typed props and stores | CI type checking |
| **Offline-First** | Service workers, IndexedDB, sync engines | Architecture review |

## Component Structure Rules

**Organize by**: Imports → Props → State → Reactive → Functions → Lifecycle → Template → Styles
**Use Slots**: For flexible component composition
**Type Events**: Use createEventDispatcher with typed events

## Reactivity Rules

**Always Use**: $: for reactive declarations and statements
**Never Manual**: Update derived values manually
**Use Stores**: For shared state with auto-subscription

## SvelteKit Patterns Rules

**Load Functions**: Use +page.ts for client, +page.server.ts for server
**Form Actions**: Use enhance for progressive enhancement
**Routes**: kebab-case folders, PascalCase components

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "sveltekit", "svelte", "offline-first", "progressive enhancement", "reactive", "stores"

**SvelteKit Enforcement**:

- Require TypeScript usage
- Validate reactive patterns
- Ensure offline-first implementation
- Check component organization

## Conditional Loading

**Always Load When**: Building SvelteKit applications, implementing offline-first features, using reactive patterns

**Load When Needed** (trigger keywords in parentheses):

- **Routing Setup** (routes, pages, navigation): Use SvelteKit routing patterns
- **Data Loading** (load functions, server data): Implement proper load functions
- **Forms** (form actions, enhancement): Use progressive form enhancement
- **Offline Features** (service worker, indexeddb, sync): Implement offline-first patterns

## Resources

**Component Patterns**: learning/style-guides/sveltekit.md for detailed component structure and reactivity patterns

**Offline-First**: learning/style-guides/sveltekit.md for service worker, IndexedDB, and sync engine implementations

**Related Standards**: [TypeScript Standards](./typescript-standards.md) | [Quality Standards](./quality-standards.md) | [Language Steering](./language-steering.md)