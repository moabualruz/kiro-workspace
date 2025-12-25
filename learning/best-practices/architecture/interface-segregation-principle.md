# Interface Segregation Principle (ISP)

## Definition

**"Clients should not be forced to depend on methods they don't use."**

The Interface Segregation Principle states that no code should be forced to depend on interfaces it doesn't use. Instead of one large, monolithic interface, break it into smaller, focused interfaces that represent distinct capabilities or roles.

---

## Why ISP Matters

### 1. Reduces Coupling
- Clients depend only on the methods they actually need
- Changes to unused methods don't trigger client recompilation/retesting
- Dependency graph becomes more granular and manageable

### 2. Improves Testability
- Smaller interfaces mean simpler mocks/stubs
- Test doubles only implement relevant behavior
- Reduces boilerplate in test code

### 3. Enables Focused Implementations
- Classes implement only what they can actually support
- No empty methods or `throw new NotImplementedException()`
- Clear contract boundaries

### 4. Better Code Organization
- Interfaces grouped by cohesive responsibilities
- Easier to understand what a component can do
- Self-documenting capability model

---

## Signs of ISP Violations

### Red Flags

1. **Interfaces with 10+ methods**
   - Likely mixing multiple concerns
   - Hard to implement fully
   - Difficult to test

2. **Implementors with empty/throwing methods**
   ```typescript
   class ReadOnlyFile implements IFile {
     read() { /* works */ }
     write() { throw new Error("Read-only!"); } // ❌ ISP violation
     delete() { throw new Error("Read-only!"); } // ❌ ISP violation
   }
   ```

3. **"Kitchen sink" interfaces**
   - Interface tries to serve all possible clients
   - Name like `IComponent`, `IManager`, `IService` (too vague)
   - Contains unrelated method groups

4. **Multiple interface versions**
   ```typescript
   interface IComponentV1 { /* 5 methods */ }
   interface IComponentV2 extends IComponentV1 { /* 10 more methods */ }
   // ❌ Better to segregate by capability
   ```

5. **Boolean flags to enable/disable features**
   ```typescript
   interface IDataStore {
     supportsTransactions(): boolean;
     beginTransaction(): void; // ❌ Some implementors can't support this
   }
   ```

---

## Splitting Strategies

### 1. Role-Based Interfaces
Group methods by the role/perspective of the client:

```typescript
// Instead of one IFile interface:
interface IReadable {
  read(buffer: Buffer): number;
  seek(position: number): void;
}

interface IWritable {
  write(data: Buffer): number;
  flush(): void;
}

interface ICloseable {
  close(): void;
}

// Compose as needed:
class ReadWriteFile implements IReadable, IWritable, ICloseable { }
class ReadOnlyFile implements IReadable, ICloseable { }
```

### 2. Cohesion-Based Grouping
Group methods that change together:

```typescript
// Lifecycle methods
interface ILifecycle {
  initialize(): Promise<void>;
  dispose(): Promise<void>;
}

// Configuration methods
interface IConfigurable {
  configure(options: Options): void;
  getConfiguration(): Options;
}

// Runtime methods
interface IExecutable {
  execute(input: Input): Output;
  cancel(): void;
}
```

### 3. Client-Driven Design
Define interfaces based on what clients actually need:

```typescript
// UI layer only needs rendering
interface IRenderable {
  render(): ReactNode;
}

// Event system only needs event handling
interface IEventHandler {
  handleEvent(event: Event): void;
}

// Component implements both
class Button implements IRenderable, IEventHandler { }
```

---

## Ideal Interface Size

### Guideline: 3-7 Methods Per Interface

- **1-2 methods**: Often good (single responsibility)
- **3-7 methods**: Sweet spot for cohesive capability
- **8-10 methods**: Consider splitting
- **10+ methods**: Likely violating ISP

### Exceptions
- Domain-specific rich interfaces (e.g., mathematical types with many operations)
- Stable, well-understood abstractions (e.g., `Iterator`, `Stream`)

---

## Composition Over Inheritance

### Combine Multiple Small Interfaces

```rust
// Rust trait composition
trait Renderable {
    fn render(&self) -> String;
}

trait Interactive {
    fn on_click(&mut self);
    fn on_hover(&mut self);
}

trait Focusable {
    fn focus(&mut self);
    fn blur(&mut self);
}

// Compose capabilities
struct Button {
    label: String,
    focused: bool,
}

impl Renderable for Button { /* ... */ }
impl Interactive for Button { /* ... */ }
impl Focusable for Button { /* ... */ }
```

### Use Aggregation for Capability Mixing

```typescript
// TypeScript interface composition
interface IComponent extends IRenderable, ILifecycle { }

interface IInteractiveComponent extends IComponent, IEventHandler { }

interface IFocusableComponent extends IInteractiveComponent, IFocusable { }
```

---

## Examples

### Before: Monolithic Interface (ISP Violation)

```typescript
// ❌ 35-method "kitchen sink" interface
interface IComponent {
  // Rendering (7 methods)
  render(): ReactNode;
  shouldUpdate(props: Props): boolean;
  getStyles(): CSSProperties;
  getBoundingBox(): Rectangle;
  setVisible(visible: boolean): void;
  repaint(): void;
  invalidate(): void;

  // Interaction (8 methods)
  onClick(handler: Handler): void;
  onDoubleClick(handler: Handler): void;
  onMouseEnter(handler: Handler): void;
  onMouseLeave(handler: Handler): void;
  onKeyPress(handler: Handler): void;
  onDrag(handler: Handler): void;
  onDrop(handler: Handler): void;
  setEnabled(enabled: boolean): void;

  // Focus (5 methods)
  focus(): void;
  blur(): void;
  isFocused(): boolean;
  setTabIndex(index: number): void;
  focusNext(): void;

  // Hierarchy (7 methods)
  getParent(): IComponent | null;
  getChildren(): IComponent[];
  addChild(child: IComponent): void;
  removeChild(child: IComponent): void;
  findById(id: string): IComponent | null;
  traverseDepthFirst(visitor: Visitor): void;
  traverseBreadthFirst(visitor: Visitor): void;

  // Messaging (8 methods)
  sendMessage(msg: Message): void;
  broadcastMessage(msg: Message): void;
  subscribe(topic: string, handler: Handler): void;
  unsubscribe(topic: string, handler: Handler): void;
  emit(event: string, data: any): void;
  on(event: string, handler: Handler): void;
  off(event: string, handler: Handler): void;
  clearAllListeners(): void;
}

// Problem: Simple label component forced to implement all 35 methods!
class Label implements IComponent {
  render() { return <span>...</span>; }
  
  // ❌ Forced to implement unused methods
  onClick() { /* no-op */ }
  onDoubleClick() { /* no-op */ }
  addChild() { throw new Error("Labels can't have children"); }
  sendMessage() { /* no-op */ }
  // ... 30 more unwanted methods
}
```

### After: Segregated Interfaces (ISP Compliant)

```typescript
// ✅ Focused interfaces (3-7 methods each)

interface IRenderable {
  render(): ReactNode;
  shouldUpdate(props: Props): boolean;
  getStyles(): CSSProperties;
  getBoundingBox(): Rectangle;
}

interface IInteractive {
  onClick(handler: Handler): void;
  onDoubleClick(handler: Handler): void;
  onKeyPress(handler: Handler): void;
  setEnabled(enabled: boolean): void;
}

interface IFocusable {
  focus(): void;
  blur(): void;
  isFocused(): boolean;
  setTabIndex(index: number): void;
}

interface IHierarchical {
  getParent(): IComponent | null;
  getChildren(): IComponent[];
  addChild(child: IComponent): void;
  removeChild(child: IComponent): void;
}

interface IMessageable {
  sendMessage(msg: Message): void;
  subscribe(topic: string, handler: Handler): void;
  unsubscribe(topic: string, handler: Handler): void;
}

// ✅ Simple label only implements what it needs
class Label implements IRenderable {
  render() { return <span>...</span>; }
  shouldUpdate(props: Props) { return true; }
  getStyles() { return {}; }
  getBoundingBox() { return new Rectangle(0, 0, 100, 20); }
}

// ✅ Interactive button implements relevant interfaces
class Button implements IRenderable, IInteractive, IFocusable {
  // Only 12 methods total, all meaningful
}

// ✅ Container implements hierarchy
class Panel implements IRenderable, IHierarchical, IMessageable {
  // Can manage children and messages
}
```

---

## Language-Specific Notes

### Rust: Trait Composition & Supertraits

```rust
// Separate focused traits
trait Drawable {
    fn draw(&self);
}

trait Clickable {
    fn on_click(&mut self);
}

// Supertrait for combined capabilities
trait Widget: Drawable + Clickable {
    fn get_id(&self) -> u32;
}

// Implement separately
struct Button {
    id: u32,
    label: String,
}

impl Drawable for Button {
    fn draw(&self) {
        println!("Drawing button: {}", self.label);
    }
}

impl Clickable for Button {
    fn on_click(&mut self) {
        println!("Button clicked!");
    }
}

impl Widget for Button {
    fn get_id(&self) -> u32 {
        self.id
    }
}

// Generic functions can require specific capabilities
fn render_all<T: Drawable>(items: &[T]) {
    for item in items {
        item.draw();
    }
}
```

### TypeScript: Interface Extends

```typescript
// Small, focused interfaces
interface IIdentifiable {
  getId(): string;
}

interface IRenderable {
  render(): JSX.Element;
}

interface ISerializable {
  toJSON(): object;
  fromJSON(json: object): void;
}

// Compose via extends
interface IComponent extends IIdentifiable, IRenderable { }

interface IPersistentComponent extends IComponent, ISerializable { }

// Implement as needed
class Widget implements IComponent {
  getId() { return this.id; }
  render() { return <div />; }
}

class SaveableWidget implements IPersistentComponent {
  getId() { return this.id; }
  render() { return <div />; }
  toJSON() { return { id: this.id }; }
  fromJSON(json: object) { this.id = json.id; }
}
```

### Go: Implicit Interface Satisfaction

```go
// Small interfaces (Go idiom: "accept interfaces, return structs")
type Reader interface {
    Read(p []byte) (n int, err error)
}

type Writer interface {
    Write(p []byte) (n int, err error)
}

type Closer interface {
    Close() error
}

// Compose interfaces
type ReadCloser interface {
    Reader
    Closer
}

type WriteCloser interface {
    Writer
    Closer
}

type ReadWriteCloser interface {
    Reader
    Writer
    Closer
}

// Types implicitly satisfy interfaces
type File struct { /* ... */ }

func (f *File) Read(p []byte) (int, error) { /* ... */ }
func (f *File) Write(p []byte) (int, error) { /* ... */ }
func (f *File) Close() error { /* ... */ }

// File automatically implements ReadWriteCloser without declaration

// Functions accept minimal interfaces
func Copy(dst Writer, src Reader) (int64, error) {
    // Only depends on what's needed
}
```

### Python: Protocol Classes (3.8+)

```python
from typing import Protocol

# Define focused protocols
class Drawable(Protocol):
    def draw(self) -> None: ...

class Clickable(Protocol):
    def on_click(self) -> None: ...

class Focusable(Protocol):
    def focus(self) -> None: ...
    def blur(self) -> None: ...

# Structural subtyping - no explicit inheritance needed
class Button:
    def draw(self) -> None:
        print("Drawing button")
    
    def on_click(self) -> None:
        print("Button clicked")
    
    def focus(self) -> None:
        print("Button focused")
    
    def blur(self) -> None:
        print("Button blurred")

# Functions accept minimal protocols
def render(component: Drawable) -> None:
    component.draw()

def make_interactive(component: Clickable) -> None:
    component.on_click()

# Button satisfies all protocols without explicit declaration
button = Button()
render(button)  # ✅ Works
make_interactive(button)  # ✅ Works
```

---

## Practical Guidelines

### When Splitting Interfaces

1. **Look for method clusters** that are used together
2. **Identify client perspectives** - what does each client need?
3. **Check implementation patterns** - do all implementors support all methods?
4. **Consider stability** - do some methods change more frequently?
5. **Avoid premature segregation** - wait for concrete need

### When NOT to Split

- Interface is stable and all methods are cohesive
- All clients use all methods
- Splitting would create excessive boilerplate
- Domain model naturally has rich operations (e.g., numeric types)

### Refactoring Tips

1. **Start with usage analysis** - which clients use which methods?
2. **Group by cohesion** - methods that change together, stay together
3. **Introduce gradually** - create new interfaces alongside old ones
4. **Use adapter pattern** - bridge old monolithic interface to new segregated ones
5. **Update clients incrementally** - migrate one client at a time

---

## Related Principles

- **Single Responsibility Principle**: ISP for interfaces, SRP for classes
- **Dependency Inversion Principle**: Depend on abstractions (ISP makes abstractions cleaner)
- **Liskov Substitution Principle**: ISP reduces chance of LSP violations

---

## Key Takeaways

✅ **DO:**
- Keep interfaces small and focused (3-7 methods)
- Split by client needs or cohesive capabilities
- Use composition to combine interfaces
- Design role-based interfaces

❌ **DON'T:**
- Create "kitchen sink" interfaces with 10+ methods
- Force implementors to throw NotImplementedException
- Use boolean flags to indicate capability support
- Violate ISP just to reduce number of files

**Remember**: "Many client-specific interfaces are better than one general-purpose interface."
