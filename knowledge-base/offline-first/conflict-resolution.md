# Conflict Resolution Guide

## Overview

This guide provides practical strategies for resolving conflicts in offline-first applications. It covers Last Write Wins (LWW), First Write Wins (FWW), CRDTs, Operational Transformation, custom resolution strategies, and vector clocks with implementation examples.

## Table of Contents

1. [Understanding Conflicts](#understanding-conflicts)
2. [Last Write Wins (LWW)](#last-write-wins-lww)
3. [First Write Wins (FWW)](#first-write-wins-fww)
4. [CRDTs (Conflict-free Replicated Data Types)](#crdts-conflict-free-replicated-data-types)
5. [Operational Transformation](#operational-transformation)
6. [Custom Resolution Strategies](#custom-resolution-strategies)
7. [Vector Clocks](#vector-clocks)
8. [Implementation Examples](#implementation-examples)

## Understanding Conflicts

### What is a Conflict?

A conflict occurs when the same data is modified in multiple places before synchronization.

**Example Scenario:**

```
Time    Device A              Server                Device B
────────────────────────────────────────────────────────────
T0      Task: "Buy milk"      Task: "Buy milk"      Task: "Buy milk"
        status: pending       status: pending       status: pending

T1      [OFFLINE]             [ONLINE]              [ONLINE]
        Update:                                     Update:
        status: completed                           title: "Buy milk and eggs"
                                                    ↓
T2                            Task: "Buy milk and eggs"
                              status: pending

T3      [ONLINE]
        Sync attempt:
        status: completed
        ↓
        CONFLICT!
        Server: "Buy milk and eggs", pending
        Device A: "Buy milk", completed
```

### Types of Conflicts

1. **Update-Update**: Both sides modify the same field
2. **Update-Delete**: One side updates, other deletes
3. **Create-Create**: Same ID created on multiple devices
4. **Structural**: Changes to relationships or hierarchies

## Last Write Wins (LWW)

### Strategy

The most recent change (by timestamp) wins.

**Pros:**

- Simple to implement
- Deterministic
- No user intervention needed

**Cons:**

- Data loss possible
- Timestamp synchronization required
- Not suitable for collaborative editing

### Implementation

**TypeScript:**

```typescript
// infrastructure/sync/LWWConflictResolver.ts
export interface Versioned {
    id: string;
    data: any;
    timestamp: Date;
    version: number;
}

export class LWWConflictResolver {
    resolve(local: Versioned, remote: Versioned): Versioned {
        // Compare timestamps
        if (local.timestamp > remote.timestamp) {
            return local;
        } else if (remote.timestamp > local.timestamp) {
            return remote;
        } else {
            // Timestamps equal, use version number as tiebreaker
            return local.version > remote.version ? local : remote;
        }
    }
}

// Usage in sync engine
class SyncEngine {
    async handleConflict(local: Versioned, remote: Versioned): Promise<void> {
        const resolver = new LWWConflictResolver();
        const winner = resolver.resolve(local, remote);
        
        // Apply winning version
        await this.localRepository.save(winner);
        
        // If local lost, push winner to server
        if (winner === remote) {
            // Local version lost, no need to push
        } else {
            // Local version won, push to server
            await this.apiClient.update(winner);
        }
    }
}
```

**Python:**

```python
# infrastructure/sync/lww_conflict_resolver.py
from dataclasses import dataclass
from datetime import datetime
from typing import Any

@dataclass
class Versioned:
    id: str
    data: Any
    timestamp: datetime
    version: int

class LWWConflictResolver:
    def resolve(self, local: Versioned, remote: Versioned) -> Versioned:
        # Compare timestamps
        if local.timestamp > remote.timestamp:
            return local
        elif remote.timestamp > local.timestamp:
            return remote
        else:
            # Timestamps equal, use version as tiebreaker
            return local if local.version > remote.version else remote
```

**Kotlin:**

```kotlin
// infrastructure/sync/LWWConflictResolver.kt
package com.example.infrastructure.sync

import java.time.Instant

data class Versioned<T>(
    val id: String,
    val data: T,
    val timestamp: Instant,
    val version: Long
)

class LWWConflictResolver<T> {
    fun resolve(local: Versioned<T>, remote: Versioned<T>): Versioned<T> {
        return when {
            local.timestamp > remote.timestamp -> local
            remote.timestamp > local.timestamp -> remote
            else -> if (local.version > remote.version) local else remote
        }
    }
}
```

### Field-Level LWW

Apply LWW per field instead of entire record.

**TypeScript:**

```typescript
// infrastructure/sync/FieldLevelLWWResolver.ts
export interface FieldVersion {
    value: any;
    timestamp: Date;
}

export interface VersionedRecord {
    id: string;
    fields: Map<string, FieldVersion>;
}

export class FieldLevelLWWResolver {
    resolve(local: VersionedRecord, remote: VersionedRecord): VersionedRecord {
        const resolved: Map<string, FieldVersion> = new Map();
        
        // Get all field names from both versions
        const allFields = new Set([
            ...local.fields.keys(),
            ...remote.fields.keys()
        ]);
        
        // Resolve each field independently
        for (const fieldName of allFields) {
            const localField = local.fields.get(fieldName);
            const remoteField = remote.fields.get(fieldName);
            
            if (!localField) {
                resolved.set(fieldName, remoteField!);
            } else if (!remoteField) {
                resolved.set(fieldName, localField);
            } else {
                // Both exist, compare timestamps
                const winner = localField.timestamp > remoteField.timestamp
                    ? localField
                    : remoteField;
                resolved.set(fieldName, winner);
            }
        }
        
        return {
            id: local.id,
            fields: resolved
        };
    }
}

// Example usage
const local: VersionedRecord = {
    id: 'task-1',
    fields: new Map([
        ['title', { value: 'Buy milk', timestamp: new Date('2024-01-01T10:00:00Z') }],
        ['status', { value: 'completed', timestamp: new Date('2024-01-01T11:00:00Z') }]
    ])
};

const remote: VersionedRecord = {
    id: 'task-1',
    fields: new Map([
        ['title', { value: 'Buy milk and eggs', timestamp: new Date('2024-01-01T10:30:00Z') }],
        ['status', { value: 'pending', timestamp: new Date('2024-01-01T09:00:00Z') }]
    ])
};

const resolver = new FieldLevelLWWResolver();
const resolved = resolver.resolve(local, remote);

// Result:
// title: 'Buy milk and eggs' (remote timestamp newer)
// status: 'completed' (local timestamp newer)
```

## First Write Wins (FWW)

### Strategy

The first change (by timestamp) wins, later changes are rejected.

**Pros:**

- Preserves original intent
- Useful for immutable data

**Cons:**

- Later changes lost
- Less intuitive for users

### Implementation

**TypeScript:**

```typescript
// infrastructure/sync/FWWConflictResolver.ts
export class FWWConflictResolver {
    resolve(local: Versioned, remote: Versioned): Versioned {
        // First write (earliest timestamp) wins
        if (local.timestamp < remote.timestamp) {
            return local;
        } else if (remote.timestamp < local.timestamp) {
            return remote;
        } else {
            // Timestamps equal, use version as tiebreaker
            return local.version < remote.version ? local : remote;
        }
    }
}
```

## CRDTs (Conflict-free Replicated Data Types)

### What are CRDTs?

Data structures that automatically resolve conflicts through mathematical properties.

### Types of CRDTs

1. **G-Counter** (Grow-only Counter)
2. **PN-Counter** (Positive-Negative Counter)
3. **G-Set** (Grow-only Set)
4. **2P-Set** (Two-Phase Set)
5. **LWW-Element-Set**
6. **OR-Set** (Observed-Remove Set)

### G-Counter Implementation

**TypeScript:**

```typescript
// domain/crdts/GCounter.ts
export class GCounter {
    private counts: Map<string, number> = new Map();
    
    constructor(private readonly nodeId: string) {}
    
    increment(amount: number = 1): void {
        const current = this.counts.get(this.nodeId) || 0;
        this.counts.set(this.nodeId, current + amount);
    }
    
    value(): number {
        let total = 0;
        for (const count of this.counts.values()) {
            total += count;
        }
        return total;
    }
    
    merge(other: GCounter): void {
        for (const [nodeId, count] of other.counts.entries()) {
            const current = this.counts.get(nodeId) || 0;
            this.counts.set(nodeId, Math.max(current, count));
        }
    }
    
    toJSON(): any {
        return {
            nodeId: this.nodeId,
            counts: Array.from(this.counts.entries())
        };
    }
    
    static fromJSON(json: any): GCounter {
        const counter = new GCounter(json.nodeId);
        counter.counts = new Map(json.counts);
        return counter;
    }
}

// Usage
const counter1 = new GCounter('device-1');
counter1.increment(5);

const counter2 = new GCounter('device-2');
counter2.increment(3);

// Merge counters (conflict-free!)
counter1.merge(counter2);
console.log(counter1.value()); // 8
```

### PN-Counter Implementation

**TypeScript:**

```typescript
// domain/crdts/PNCounter.ts
export class PNCounter {
    private increments: GCounter;
    private decrements: GCounter;
    
    constructor(private readonly nodeId: string) {
        this.increments = new GCounter(nodeId);
        this.decrements = new GCounter(nodeId);
    }
    
    increment(amount: number = 1): void {
        this.increments.increment(amount);
    }
    
    decrement(amount: number = 1): void {
        this.decrements.increment(amount);
    }
    
    value(): number {
        return this.increments.value() - this.decrements.value();
    }
    
    merge(other: PNCounter): void {
        this.increments.merge(other.increments);
        this.decrements.merge(other.decrements);
    }
}

// Usage
const counter1 = new PNCounter('device-1');
counter1.increment(10);
counter1.decrement(3);

const counter2 = new PNCounter('device-2');
counter2.increment(5);

counter1.merge(counter2);
console.log(counter1.value()); // 12 (10 - 3 + 5)
```

### LWW-Element-Set Implementation

**TypeScript:**

```typescript
// domain/crdts/LWWElementSet.ts
export class LWWElementSet<T> {
    private adds: Map<T, Date> = new Map();
    private removes: Map<T, Date> = new Map();
    
    add(element: T, timestamp: Date = new Date()): void {
        this.adds.set(element, timestamp);
    }
    
    remove(element: T, timestamp: Date = new Date()): void {
        this.removes.set(element, timestamp);
    }
    
    has(element: T): boolean {
        const addTime = this.adds.get(element);
        const removeTime = this.removes.get(element);
        
        if (!addTime) return false;
        if (!removeTime) return true;
        
        // Element exists if add timestamp is newer than remove timestamp
        return addTime > removeTime;
    }
    
    values(): T[] {
        const result: T[] = [];
        for (const element of this.adds.keys()) {
            if (this.has(element)) {
                result.push(element);
            }
        }
        return result;
    }
    
    merge(other: LWWElementSet<T>): void {
        // Merge adds
        for (const [element, timestamp] of other.adds.entries()) {
            const current = this.adds.get(element);
            if (!current || timestamp > current) {
                this.adds.set(element, timestamp);
            }
        }
        
        // Merge removes
        for (const [element, timestamp] of other.removes.entries()) {
            const current = this.removes.get(element);
            if (!current || timestamp > current) {
                this.removes.set(element, timestamp);
            }
        }
    }
}

// Usage
const set1 = new LWWElementSet<string>();
set1.add('apple', new Date('2024-01-01T10:00:00Z'));
set1.add('banana', new Date('2024-01-01T10:00:00Z'));

const set2 = new LWWElementSet<string>();
set2.add('cherry', new Date('2024-01-01T10:00:00Z'));
set2.remove('apple', new Date('2024-01-01T11:00:00Z')); // Later timestamp

set1.merge(set2);
console.log(set1.values()); // ['banana', 'cherry'] (apple removed)
```

### OR-Set (Observed-Remove Set)

**TypeScript:**

```typescript
// domain/crdts/ORSet.ts
export class ORSet<T> {
    private elements: Map<T, Set<string>> = new Map();
    private tombstones: Map<T, Set<string>> = new Map();
    
    add(element: T, uniqueId: string = this.generateId()): void {
        if (!this.elements.has(element)) {
            this.elements.set(element, new Set());
        }
        this.elements.get(element)!.add(uniqueId);
    }
    
    remove(element: T): void {
        const ids = this.elements.get(element);
        if (!ids) return;
        
        if (!this.tombstones.has(element)) {
            this.tombstones.set(element, new Set());
        }
        
        // Move all IDs to tombstones
        for (const id of ids) {
            this.tombstones.get(element)!.add(id);
        }
    }
    
    has(element: T): boolean {
        const ids = this.elements.get(element);
        if (!ids || ids.size === 0) return false;
        
        const tombstoneIds = this.tombstones.get(element);
        if (!tombstoneIds) return true;
        
        // Element exists if it has IDs not in tombstones
        for (const id of ids) {
            if (!tombstoneIds.has(id)) {
                return true;
            }
        }
        return false;
    }
    
    values(): T[] {
        const result: T[] = [];
        for (const element of this.elements.keys()) {
            if (this.has(element)) {
                result.push(element);
            }
        }
        return result;
    }
    
    merge(other: ORSet<T>): void {
        // Merge elements
        for (const [element, ids] of other.elements.entries()) {
            if (!this.elements.has(element)) {
                this.elements.set(element, new Set());
            }
            for (const id of ids) {
                this.elements.get(element)!.add(id);
            }
        }
        
        // Merge tombstones
        for (const [element, ids] of other.tombstones.entries()) {
            if (!this.tombstones.has(element)) {
                this.tombstones.set(element, new Set());
            }
            for (const id of ids) {
                this.tombstones.get(element)!.add(id);
            }
        }
    }
    
    private generateId(): string {
        return `${Date.now()}-${Math.random()}`;
    }
}
```

## Operational Transformation

### Strategy

Transform operations so they can be applied in any order.

**Use Case**: Collaborative text editing (like Google Docs)

### Implementation

**TypeScript:**

```typescript
// domain/ot/TextOperation.ts
export type Operation = 
    | { type: 'retain', count: number }
    | { type: 'insert', text: string }
    | { type: 'delete', count: number };

export class TextOT {
    static transform(op1: Operation[], op2: Operation[]): [Operation[], Operation[]] {
        // Transform op1 against op2 and vice versa
        const op1Prime = this.transformOp(op1, op2);
        const op2Prime = this.transformOp(op2, op1);
        return [op1Prime, op2Prime];
    }
    
    private static transformOp(op: Operation[], against: Operation[]): Operation[] {
        // Simplified OT transformation
        // Real implementation would be more complex
        const result: Operation[] = [];
        let i = 0, j = 0;
        
        while (i < op.length || j < against.length) {
            const o1 = op[i];
            const o2 = against[j];
            
            if (!o1) {
                result.push(o2);
                j++;
            } else if (!o2) {
                result.push(o1);
                i++;
            } else if (o1.type === 'retain' && o2.type === 'retain') {
                const minCount = Math.min(o1.count, o2.count);
                result.push({ type: 'retain', count: minCount });
                
                if (o1.count > minCount) {
                    op[i] = { type: 'retain', count: o1.count - minCount };
                } else {
                    i++;
                }
                
                if (o2.count > minCount) {
                    against[j] = { type: 'retain', count: o2.count - minCount };
                } else {
                    j++;
                }
            } else if (o1.type === 'insert') {
                result.push(o1);
                i++;
            } else if (o2.type === 'insert') {
                result.push({ type: 'retain', count: o2.text.length });
                j++;
            } else {
                // Handle delete operations
                i++;
                j++;
            }
        }
        
        return result;
    }
    
    static apply(text: string, operations: Operation[]): string {
        let result = '';
        let index = 0;
        
        for (const op of operations) {
            if (op.type === 'retain') {
                result += text.substring(index, index + op.count);
                index += op.count;
            } else if (op.type === 'insert') {
                result += op.text;
            } else if (op.type === 'delete') {
                index += op.count;
            }
        }
        
        result += text.substring(index);
        return result;
    }
}

// Usage
const text = 'Hello World';

const op1: Operation[] = [
    { type: 'retain', count: 6 },
    { type: 'insert', text: 'Beautiful ' }
];

const op2: Operation[] = [
    { type: 'retain', count: 5 },
    { type: 'delete', count: 1 },
    { type: 'insert', count: '!' }
];

const [op1Prime, op2Prime] = TextOT.transform(op1, op2);

// Both operations can now be applied in any order
const result1 = TextOT.apply(TextOT.apply(text, op1), op2Prime);
const result2 = TextOT.apply(TextOT.apply(text, op2), op1Prime);

console.log(result1 === result2); // true
```

## Custom Resolution Strategies

### Strategy: Business Logic-Based Resolution

**TypeScript:**

```typescript
// infrastructure/sync/CustomConflictResolver.ts
export interface Task {
    id: string;
    title: string;
    status: 'pending' | 'in-progress' | 'completed';
    priority: 'low' | 'medium' | 'high';
    assignee: string;
    updatedAt: Date;
}

export class TaskConflictResolver {
    resolve(local: Task, remote: Task): Task {
        // Custom business rules
        
        // Rule 1: Completed status always wins
        if (local.status === 'completed') {
            return local;
        }
        if (remote.status === 'completed') {
            return remote;
        }
        
        // Rule 2: Higher priority wins
        const priorityOrder = { low: 1, medium: 2, high: 3 };
        if (priorityOrder[local.priority] > priorityOrder[remote.priority]) {
            return local;
        }
        if (priorityOrder[remote.priority] > priorityOrder[local.priority]) {
            return remote;
        }
        
        // Rule 3: If priorities equal, use LWW
        return local.updatedAt > remote.updatedAt ? local : remote;
    }
}
```

### Strategy: User-Prompted Resolution

**TypeScript:**

```typescript
// infrastructure/sync/UserPromptedResolver.ts
export class UserPromptedResolver {
    constructor(private readonly ui: ConflictUI) {}
    
    async resolve(local: any, remote: any): Promise<any> {
        // Show conflict to user
        const choice = await this.ui.showConflictDialog({
            local,
            remote,
            options: [
                { label: 'Keep Local', value: 'local' },
                { label: 'Keep Remote', value: 'remote' },
                { label: 'Merge Manually', value: 'merge' }
            ]
        });
        
        switch (choice) {
            case 'local':
                return local;
            case 'remote':
                return remote;
            case 'merge':
                return await this.ui.showMergeEditor(local, remote);
            default:
                throw new Error('User cancelled conflict resolution');
        }
    }
}
```

### Strategy: Three-Way Merge

**TypeScript:**

```typescript
// infrastructure/sync/ThreeWayMergeResolver.ts
export class ThreeWayMergeResolver {
    resolve<T extends Record<string, any>>(
        base: T,
        local: T,
        remote: T
    ): T {
        const result: any = {};
        
        // Get all keys from all versions
        const allKeys = new Set([
            ...Object.keys(base),
            ...Object.keys(local),
            ...Object.keys(remote)
        ]);
        
        for (const key of allKeys) {
            const baseValue = base[key];
            const localValue = local[key];
            const remoteValue = remote[key];
            
            // No conflict if values are the same
            if (localValue === remoteValue) {
                result[key] = localValue;
                continue;
            }
            
            // Local changed, remote didn't
            if (localValue !== baseValue && remoteValue === baseValue) {
                result[key] = localValue;
                continue;
            }
            
            // Remote changed, local didn't
            if (remoteValue !== baseValue && localValue === baseValue) {
                result[key] = remoteValue;
                continue;
            }
            
            // Both changed - conflict!
            // Use custom resolution strategy
            result[key] = this.resolveFieldConflict(key, localValue, remoteValue);
        }
        
        return result as T;
    }
    
    private resolveFieldConflict(key: string, local: any, remote: any): any {
        // Default to LWW or custom logic per field
        // This is where you'd implement field-specific rules
        return local; // Placeholder
    }
}
```

## Vector Clocks

### Strategy

Track causality between events across distributed systems.

**TypeScript Implementation:**

```typescript
// domain/vector-clock/VectorClock.ts
export class VectorClock {
    private clock: Map<string, number> = new Map();
    
    constructor(private readonly nodeId: string) {
        this.clock.set(nodeId, 0);
    }
    
    increment(): void {
        const current = this.clock.get(this.nodeId) || 0;
        this.clock.set(this.nodeId, current + 1);
    }
    
    update(other: VectorClock): void {
        for (const [nodeId, timestamp] of other.clock.entries()) {
            const current = this.clock.get(nodeId) || 0;
            this.clock.set(nodeId, Math.max(current, timestamp));
        }
        this.increment();
    }
    
    compare(other: VectorClock): 'before' | 'after' | 'concurrent' {
        let hasLess = false;
        let hasGreater = false;
        
        const allNodes = new Set([
            ...this.clock.keys(),
            ...other.clock.keys()
        ]);
        
        for (const nodeId of allNodes) {
            const thisTime = this.clock.get(nodeId) || 0;
            const otherTime = other.clock.get(nodeId) || 0;
            
            if (thisTime < otherTime) hasLess = true;
            if (thisTime > otherTime) hasGreater = true;
        }
        
        if (hasLess && !hasGreater) return 'before';
        if (hasGreater && !hasLess) return 'after';
        return 'concurrent';
    }
    
    toJSON(): any {
        return {
            nodeId: this.nodeId,
            clock: Array.from(this.clock.entries())
        };
    }
    
    static fromJSON(json: any): VectorClock {
        const vc = new VectorClock(json.nodeId);
        vc.clock = new Map(json.clock);
        return vc;
    }
}

// Usage
const clock1 = new VectorClock('device-1');
clock1.increment(); // {device-1: 1}

const clock2 = new VectorClock('device-2');
clock2.increment(); // {device-2: 1}

// Concurrent events
console.log(clock1.compare(clock2)); // 'concurrent'

// Update clock1 with clock2's information
clock1.update(clock2); // {device-1: 2, device-2: 1}

// Now clock1 is after clock2
console.log(clock1.compare(clock2)); // 'after'
```

### Using Vector Clocks for Conflict Detection

**TypeScript:**

```typescript
// infrastructure/sync/VectorClockConflictDetector.ts
export interface VersionedData<T> {
    data: T;
    vectorClock: VectorClock;
}

export class VectorClockConflictDetector {
    detectConflict<T>(
        local: VersionedData<T>,
        remote: VersionedData<T>
    ): boolean {
        const comparison = local.vectorClock.compare(remote.vectorClock);
        return comparison === 'concurrent';
    }
    
    resolve<T>(
        local: VersionedData<T>,
        remote: VersionedData<T>,
        resolver: (local: T, remote: T) => T
    ): VersionedData<T> {
        const comparison = local.vectorClock.compare(remote.vectorClock);
        
        switch (comparison) {
            case 'before':
                // Remote is newer, use it
                return remote;
                
            case 'after':
                // Local is newer, use it
                return local;
                
            case 'concurrent':
                // Conflict! Use resolver
                const resolved = resolver(local.data, remote.data);
                const mergedClock = new VectorClock(local.vectorClock.nodeId);
                mergedClock.update(local.vectorClock);
                mergedClock.update(remote.vectorClock);
                
                return {
                    data: resolved,
                    vectorClock: mergedClock
                };
        }
    }
}
```

## Implementation Examples

### Complete Conflict Resolution System

**TypeScript:**

```typescript
// infrastructure/sync/ConflictResolutionSystem.ts
export class ConflictResolutionSystem {
    private strategies: Map<string, ConflictResolver> = new Map();
    
    constructor() {
        // Register default strategies
        this.registerStrategy('lww', new LWWConflictResolver());
        this.registerStrategy('fww', new FWWConflictResolver());
        this.registerStrategy('custom', new CustomConflictResolver());
    }
    
    registerStrategy(name: string, resolver: ConflictResolver): void {
        this.strategies.set(name, resolver);
    }
    
    async resolve(
        entity: string,
        local: any,
        remote: any
    ): Promise<any> {
        // Get strategy for entity type
        const strategyName = this.getStrategyForEntity(entity);
        const resolver = this.strategies.get(strategyName);
        
        if (!resolver) {
            throw new Error(`No resolver found for strategy: ${strategyName}`);
        }
        
        return resolver.resolve(local, remote);
    }
    
    private getStrategyForEntity(entity: string): string {
        // Map entity types to strategies
        const strategyMap: Record<string, string> = {
            'task': 'custom',
            'note': 'lww',
            'counter': 'crdt'
        };
        
        return strategyMap[entity] || 'lww';
    }
}
```

## Summary

Conflict resolution strategies:

- **LWW**: Simple, timestamp-based (data loss possible)
- **FWW**: First write preserved (later changes lost)
- **CRDTs**: Automatic, mathematical conflict resolution
- **OT**: Transform operations for collaborative editing
- **Custom**: Business logic-based resolution
- **Vector Clocks**: Track causality for conflict detection

Key takeaways:

1. Choose strategy based on use case and data type
2. Use CRDTs for counters, sets, and collaborative data
3. Use LWW for simple cases where data loss is acceptable
4. Use custom strategies for complex business rules
5. Use vector clocks to detect true conflicts
6. Consider user-prompted resolution for critical data
7. Test conflict resolution thoroughly
