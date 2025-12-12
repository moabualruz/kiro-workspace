# Local Storage Guide

## Overview

This guide provides practical guidance for implementing local storage in offline-first applications. It covers SQLite, IndexedDB, Protocol Buffers, storage size limits, migration strategies, encryption at rest, and performance optimization across multiple platforms.

## Table of Contents

1. [Storage Technology Overview](#storage-technology-overview)
2. [SQLite](#sqlite)
3. [IndexedDB](#indexeddb)
4. [Protocol Buffers](#protocol-buffers)
5. [Storage Size Limits](#storage-size-limits)
6. [Migration Strategies](#migration-strategies)
7. [Encryption at Rest](#encryption-at-rest)
8. [Performance Optimization](#performance-optimization)

## Storage Technology Overview

### Comparison Matrix

| Technology | Platform | Structured | Query | Size Limit | Performance |
|------------|----------|------------|-------|------------|-------------|
| SQLite | Mobile, Desktop, Web (WASM) | Yes | SQL | Device storage | Excellent |
| IndexedDB | Web | Yes | Key-value + indexes | ~50MB-unlimited | Good |
| Protocol Buffers | All | Yes | N/A (serialization) | N/A | Excellent |
| LocalStorage | Web | No | Key-value | ~5-10MB | Poor |
| AsyncStorage | React Native | No | Key-value | ~6MB | Fair |

### When to Use Each

**SQLite:**

- Complex queries needed
- Relational data
- Large datasets
- Mobile/desktop apps

**IndexedDB:**

- Web applications
- Structured data with indexes
- Moderate data size

**Protocol Buffers:**

- Cross-platform data exchange
- Efficient serialization
- Schema evolution
- Combined with SQLite or IndexedDB

## SQLite

### Mobile (Android/iOS)

**Kotlin with Room (Android):**

```kotlin
// infrastructure/database/AppDatabase.kt
package com.example.infrastructure.database

import androidx.room.*
import com.example.domain.entities.Task

@Database(entities = [TaskEntity::class], version = 1)
abstract class AppDatabase : RoomDatabase() {
    abstract fun taskDao(): TaskDao
    
    companion object {
        @Volatile
        private var INSTANCE: AppDatabase? = null
        
        fun getDatabase(context: Context): AppDatabase {
            return INSTANCE ?: synchronized(this) {
                val instance = Room.databaseBuilder(
                    context.applicationContext,
                    AppDatabase::class.java,
                    "app_database"
                )
                    .fallbackToDestructiveMigration()
                    .build()
                INSTANCE = instance
                instance
            }
        }
    }
}

@Entity(tableName = "tasks")
data class TaskEntity(
    @PrimaryKey val id: String,
    @ColumnInfo(name = "title") val title: String,
    @ColumnInfo(name = "status") val status: String,
    @ColumnInfo(name = "created_at") val createdAt: Long,
    @ColumnInfo(name = "updated_at") val updatedAt: Long,
    @ColumnInfo(name = "synced") val synced: Boolean = false
)

@Dao
interface TaskDao {
    @Query("SELECT * FROM tasks")
    suspend fun getAll(): List<TaskEntity>
    
    @Query("SELECT * FROM tasks WHERE id = :id")
    suspend fun getById(id: String): TaskEntity?
    
    @Query("SELECT * FROM tasks WHERE synced = 0")
    suspend fun getUnsynced(): List<TaskEntity>
    
    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insert(task: TaskEntity)
    
    @Update
    suspend fun update(task: TaskEntity)
    
    @Delete
    suspend fun delete(task: TaskEntity)
    
    @Query("DELETE FROM tasks WHERE id = :id")
    suspend fun deleteById(id: String)
}
```

**Dart with Drift (Flutter):**

```dart
// infrastructure/database/database.dart
import 'package:drift/drift.dart';
import 'package:drift/native.dart';
import 'package:path_provider/path_provider.dart';
import 'package:path/path.dart' as p;
import 'dart:io';

part 'database.g.dart';

class Tasks extends Table {
  TextColumn get id => text()();
  TextColumn get title => text()();
  TextColumn get status => text()();
  DateTimeColumn get createdAt => dateTime()();
  DateTimeColumn get updatedAt => dateTime()();
  BoolColumn get synced => boolean().withDefault(const Constant(false))();
  
  @override
  Set<Column> get primaryKey => {id};
}

@DriftDatabase(tables: [Tasks])
class AppDatabase extends _$AppDatabase {
  AppDatabase() : super(_openConnection());
  
  @override
  int get schemaVersion => 1;
  
  // Queries
  Future<List<Task>> getAllTasks() => select(tasks).get();
  
  Future<Task?> getTaskById(String id) =>
      (select(tasks)..where((t) => t.id.equals(id))).getSingleOrNull();
  
  Future<List<Task>> getUnsyncedTasks() =>
      (select(tasks)..where((t) => t.synced.equals(false))).get();
  
  // Mutations
  Future<int> insertTask(TasksCompanion task) =>
      into(tasks).insert(task);
  
  Future<bool> updateTask(TasksCompanion task) =>
      update(tasks).replace(task);
  
  Future<int> deleteTask(String id) =>
      (delete(tasks)..where((t) => t.id.equals(id))).go();
}

LazyDatabase _openConnection() {
  return LazyDatabase(() async {
    final dbFolder = await getApplicationDocumentsDirectory();
    final file = File(p.join(dbFolder.path, 'app.db'));
    return NativeDatabase(file);
  });
}
```

### Desktop (Rust)

**Rust with rusqlite:**

```rust
// infrastructure/storage/sqlite_repository.rs
use rusqlite::{Connection, params, Result};
use crate::domain::entities::Task;
use std::sync::{Arc, Mutex};

pub struct SqliteTaskRepository {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteTaskRepository {
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        
        // Create table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                synced INTEGER NOT NULL DEFAULT 0
            )",
            [],
        )?;
        
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }
    
    pub fn insert(&self, task: &Task) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO tasks (id, title, status, created_at, updated_at, synced)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                task.id.to_string(),
                task.title,
                task.status.to_string(),
                task.created_at.timestamp(),
                task.updated_at.timestamp(),
                task.synced as i32,
            ],
        )?;
        Ok(())
    }
    
    pub fn find_by_id(&self, id: &str) -> Result<Option<Task>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, status, created_at, updated_at, synced
             FROM tasks WHERE id = ?1"
        )?;
        
        let task = stmt.query_row(params![id], |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                status: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
                synced: row.get::<_, i32>(5)? != 0,
            })
        }).optional()?;
        
        Ok(task)
    }
    
    pub fn find_unsynced(&self) -> Result<Vec<Task>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, status, created_at, updated_at, synced
             FROM tasks WHERE synced = 0"
        )?;
        
        let tasks = stmt.query_map([], |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                status: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
                synced: row.get::<_, i32>(5)? != 0,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
        
        Ok(tasks)
    }
    
    pub fn update(&self, task: &Task) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE tasks
             SET title = ?1, status = ?2, updated_at = ?3, synced = ?4
             WHERE id = ?5",
            params![
                task.title,
                task.status.to_string(),
                task.updated_at.timestamp(),
                task.synced as i32,
                task.id.to_string(),
            ],
        )?;
        Ok(())
    }
    
    pub fn delete(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
        Ok(())
    }
}
```

### Web (SQLite via WASM)

**TypeScript with sql.js:**

```typescript
// infrastructure/storage/SqliteWebStorage.ts
import initSqlJs, { Database } from 'sql.js';

export class SqliteWebStorage {
    private db: Database | null = null;
    
    async initialize(): Promise<void> {
        const SQL = await initSqlJs({
            locateFile: file => `https://sql.js.org/dist/${file}`
        });
        
        // Load existing database from IndexedDB or create new
        const savedDb = await this.loadFromIndexedDB();
        
        if (savedDb) {
            this.db = new SQL.Database(savedDb);
        } else {
            this.db = new SQL.Database();
            this.createTables();
        }
    }
    
    private createTables(): void {
        this.db!.run(`
            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                synced INTEGER NOT NULL DEFAULT 0
            )
        `);
    }
    
    async insert(task: Task): Promise<void> {
        this.db!.run(
            `INSERT INTO tasks (id, title, status, created_at, updated_at, synced)
             VALUES (?, ?, ?, ?, ?, ?)`,
            [task.id, task.title, task.status, task.createdAt, task.updatedAt, task.synced ? 1 : 0]
        );
        
        await this.saveToIndexedDB();
    }
    
    findById(id: string): Task | null {
        const result = this.db!.exec(
            `SELECT id, title, status, created_at, updated_at, synced
             FROM tasks WHERE id = ?`,
            [id]
        );
        
        if (result.length === 0 || result[0].values.length === 0) {
            return null;
        }
        
        const row = result[0].values[0];
        return this.rowToTask(row);
    }
    
    findUnsynced(): Task[] {
        const result = this.db!.exec(
            `SELECT id, title, status, created_at, updated_at, synced
             FROM tasks WHERE synced = 0`
        );
        
        if (result.length === 0) return [];
        
        return result[0].values.map(row => this.rowToTask(row));
    }
    
    async update(task: Task): Promise<void> {
        this.db!.run(
            `UPDATE tasks
             SET title = ?, status = ?, updated_at = ?, synced = ?
             WHERE id = ?`,
            [task.title, task.status, task.updatedAt, task.synced ? 1 : 0, task.id]
        );
        
        await this.saveToIndexedDB();
    }
    
    async delete(id: string): Promise<void> {
        this.db!.run(`DELETE FROM tasks WHERE id = ?`, [id]);
        await this.saveToIndexedDB();
    }
    
    private rowToTask(row: any[]): Task {
        return {
            id: row[0] as string,
            title: row[1] as string,
            status: row[2] as string,
            createdAt: row[3] as number,
            updatedAt: row[4] as number,
            synced: row[5] === 1
        };
    }
    
    private async saveToIndexedDB(): Promise<void> {
        const data = this.db!.export();
        const db = await this.openIndexedDB();
        const tx = db.transaction(['sqlite'], 'readwrite');
        const store = tx.objectStore('sqlite');
        await store.put(data, 'database');
    }
    
    private async loadFromIndexedDB(): Promise<Uint8Array | null> {
        try {
            const db = await this.openIndexedDB();
            const tx = db.transaction(['sqlite'], 'readonly');
            const store = tx.objectStore('sqlite');
            const data = await store.get('database');
            return data || null;
        } catch {
            return null;
        }
    }
    
    private openIndexedDB(): Promise<IDBDatabase> {
        return new Promise((resolve, reject) => {
            const request = indexedDB.open('SqliteStorage', 1);
            
            request.onerror = () => reject(request.error);
            request.onsuccess = () => resolve(request.result);
            
            request.onupgradeneeded = (event) => {
                const db = (event.target as IDBOpenDBRequest).result;
                if (!db.objectStoreNames.contains('sqlite')) {
                    db.createObjectStore('sqlite');
                }
            };
        });
    }
}
```

## IndexedDB

### Basic Usage (TypeScript)

```typescript
// infrastructure/storage/IndexedDBStorage.ts
export class IndexedDBStorage {
    private dbName = 'AppDatabase';
    private version = 1;
    private db: IDBDatabase | null = null;
    
    async initialize(): Promise<void> {
        return new Promise((resolve, reject) => {
            const request = indexedDB.open(this.dbName, this.version);
            
            request.onerror = () => reject(request.error);
            request.onsuccess = () => {
                this.db = request.result;
                resolve();
            };
            
            request.onupgradeneeded = (event) => {
                const db = (event.target as IDBOpenDBRequest).result;
                
                // Create object stores
                if (!db.objectStoreNames.contains('tasks')) {
                    const taskStore = db.createObjectStore('tasks', { keyPath: 'id' });
                    taskStore.createIndex('status', 'status', { unique: false });
                    taskStore.createIndex('synced', 'synced', { unique: false });
                    taskStore.createIndex('updatedAt', 'updatedAt', { unique: false });
                }
            };
        });
    }
    
    async insert(storeName: string, data: any): Promise<void> {
        return new Promise((resolve, reject) => {
            const tx = this.db!.transaction([storeName], 'readwrite');
            const store = tx.objectStore(storeName);
            const request = store.add(data);
            
            request.onsuccess = () => resolve();
            request.onerror = () => reject(request.error);
        });
    }
    
    async update(storeName: string, data: any): Promise<void> {
        return new Promise((resolve, reject) => {
            const tx = this.db!.transaction([storeName], 'readwrite');
            const store = tx.objectStore(storeName);
            const request = store.put(data);
            
            request.onsuccess = () => resolve();
            request.onerror = () => reject(request.error);
        });
    }
    
    async findById(storeName: string, id: string): Promise<any | null> {
        return new Promise((resolve, reject) => {
            const tx = this.db!.transaction([storeName], 'readonly');
            const store = tx.objectStore(storeName);
            const request = store.get(id);
            
            request.onsuccess = () => resolve(request.result || null);
            request.onerror = () => reject(request.error);
        });
    }
    
    async findAll(storeName: string): Promise<any[]> {
        return new Promise((resolve, reject) => {
            const tx = this.db!.transaction([storeName], 'readonly');
            const store = tx.objectStore(storeName);
            const request = store.getAll();
            
            request.onsuccess = () => resolve(request.result);
            request.onerror = () => reject(request.error);
        });
    }
    
    async findByIndex(
        storeName: string,
        indexName: string,
        value: any
    ): Promise<any[]> {
        return new Promise((resolve, reject) => {
            const tx = this.db!.transaction([storeName], 'readonly');
            const store = tx.objectStore(storeName);
            const index = store.index(indexName);
            const request = index.getAll(value);
            
            request.onsuccess = () => resolve(request.result);
            request.onerror = () => reject(request.error);
        });
    }
    
    async delete(storeName: string, id: string): Promise<void> {
        return new Promise((resolve, reject) => {
            const tx = this.db!.transaction([storeName], 'readwrite');
            const store = tx.objectStore(storeName);
            const request = store.delete(id);
            
            request.onsuccess = () => resolve();
            request.onerror = () => reject(request.error);
        });
    }
    
    async clear(storeName: string): Promise<void> {
        return new Promise((resolve, reject) => {
            const tx = this.db!.transaction([storeName], 'readwrite');
            const store = tx.objectStore(storeName);
            const request = store.clear();
            
            request.onsuccess = () => resolve();
            request.onerror = () => reject(request.error);
        });
    }
}
```

### Using Dexie.js (Simplified IndexedDB)

```typescript
// infrastructure/storage/DexieStorage.ts
import Dexie, { Table } from 'dexie';

export interface Task {
    id: string;
    title: string;
    status: string;
    createdAt: number;
    updatedAt: number;
    synced: boolean;
}

export class AppDatabase extends Dexie {
    tasks!: Table<Task, string>;
    
    constructor() {
        super('AppDatabase');
        
        this.version(1).stores({
            tasks: 'id, status, synced, updatedAt'
        });
    }
}

// Usage
const db = new AppDatabase();

// Insert
await db.tasks.add({
    id: 'task-1',
    title: 'Buy milk',
    status: 'pending',
    createdAt: Date.now(),
    updatedAt: Date.now(),
    synced: false
});

// Find by ID
const task = await db.tasks.get('task-1');

// Find by index
const unsyncedTasks = await db.tasks
    .where('synced')
    .equals(false)
    .toArray();

// Update
await db.tasks.update('task-1', {
    status: 'completed',
    updatedAt: Date.now()
});

// Delete
await db.tasks.delete('task-1');

// Complex queries
const recentTasks = await db.tasks
    .where('updatedAt')
    .above(Date.now() - 86400000) // Last 24 hours
    .and(task => task.status === 'pending')
    .toArray();
```

## Protocol Buffers

### Schema Definition

```protobuf
// schemas/task.proto
syntax = "proto3";

package app;

message Task {
  string id = 1;
  string title = 2;
  TaskStatus status = 3;
  int64 created_at = 4;
  int64 updated_at = 5;
  bool synced = 6;
}

enum TaskStatus {
  PENDING = 0;
  IN_PROGRESS = 1;
  COMPLETED = 2;
}

message TaskList {
  repeated Task tasks = 1;
}
```

### TypeScript Usage

```typescript
// Generated from protobuf
import { Task, TaskStatus } from './generated/task_pb';

// Serialize
const task = new Task();
task.setId('task-1');
task.setTitle('Buy milk');
task.setStatus(TaskStatus.PENDING);
task.setCreatedAt(Date.now());
task.setUpdatedAt(Date.now());
task.setSynced(false);

const bytes = task.serializeBinary();

// Store in IndexedDB or send over network
await indexedDB.put('tasks', { id: 'task-1', data: bytes });

// Deserialize
const storedBytes = await indexedDB.get('tasks', 'task-1');
const deserializedTask = Task.deserializeBinary(storedBytes.data);

console.log(deserializedTask.getTitle()); // 'Buy milk'
```

### Rust Usage

```rust
// Generated from protobuf
use crate::proto::task::{Task, TaskStatus};
use prost::Message;

// Serialize
let task = Task {
    id: "task-1".to_string(),
    title: "Buy milk".to_string(),
    status: TaskStatus::Pending as i32,
    created_at: chrono::Utc::now().timestamp(),
    updated_at: chrono::Utc::now().timestamp(),
    synced: false,
};

let mut buf = Vec::new();
task.encode(&mut buf).unwrap();

// Store in SQLite or send over network
conn.execute(
    "INSERT INTO tasks (id, data) VALUES (?1, ?2)",
    params![task.id, buf],
)?;

// Deserialize
let stored_bytes: Vec<u8> = conn.query_row(
    "SELECT data FROM tasks WHERE id = ?1",
    params!["task-1"],
    |row| row.get(0),
)?;

let deserialized_task = Task::decode(&stored_bytes[..]).unwrap();
println!("{}", deserialized_task.title); // "Buy milk"
```

## Storage Size Limits

### Platform Limits

**Web (IndexedDB):**

- Chrome: ~60% of available disk space
- Firefox: ~50% of available disk space
- Safari: ~1GB (prompts user for more)
- Minimum guaranteed: ~50MB

**Mobile:**

- Android: Limited by device storage
- iOS: Limited by device storage (but can be cleared by OS)

**Desktop:**

- SQLite: Limited by file system (typically TB+)

### Checking Available Space

**Web:**

```typescript
// infrastructure/storage/StorageQuota.ts
export class StorageQuota {
    async getQuota(): Promise<{ usage: number; quota: number }> {
        if ('storage' in navigator && 'estimate' in navigator.storage) {
            const estimate = await navigator.storage.estimate();
            return {
                usage: estimate.usage || 0,
                quota: estimate.quota || 0
            };
        }
        
        // Fallback for older browsers
        return { usage: 0, quota: 0 };
    }
    
    async getUsagePercentage(): Promise<number> {
        const { usage, quota } = await this.getQuota();
        if (quota === 0) return 0;
        return (usage / quota) * 100;
    }
    
    async hasSpace(requiredBytes: number): Promise<boolean> {
        const { usage, quota } = await this.getQuota();
        return (usage + requiredBytes) < quota;
    }
}
```

**Android (Kotlin):**

```kotlin
// infrastructure/storage/StorageChecker.kt
package com.example.infrastructure.storage

import android.os.StatFs
import android.os.Environment
import java.io.File

class StorageChecker {
    fun getAvailableSpace(): Long {
        val path = Environment.getDataDirectory()
        val stat = StatFs(path.path)
        return stat.availableBlocksLong * stat.blockSizeLong
    }
    
    fun getTotalSpace(): Long {
        val path = Environment.getDataDirectory()
        val stat = StatFs(path.path)
        return stat.blockCountLong * stat.blockSizeLong
    }
    
    fun getUsedSpace(): Long {
        return getTotalSpace() - getAvailableSpace()
    }
    
    fun hasSpace(requiredBytes: Long): Boolean {
        return getAvailableSpace() > requiredBytes
    }
}
```

## Migration Strategies

### Schema Versioning

**SQLite (Kotlin with Room):**

```kotlin
// infrastructure/database/migrations/Migration1to2.kt
package com.example.infrastructure.database.migrations

import androidx.room.migration.Migration
import androidx.sqlite.db.SupportSQLiteDatabase

val MIGRATION_1_2 = object : Migration(1, 2) {
    override fun migrate(database: SupportSQLiteDatabase) {
        // Add new column
        database.execSQL("ALTER TABLE tasks ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium'")
        
        // Create new table
        database.execSQL("""
            CREATE TABLE IF NOT EXISTS tags (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                color TEXT NOT NULL
            )
        """)
        
        // Create junction table
        database.execSQL("""
            CREATE TABLE IF NOT EXISTS task_tags (
                task_id TEXT NOT NULL,
                tag_id TEXT NOT NULL,
                PRIMARY KEY (task_id, tag_id),
                FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
                FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
            )
        """)
    }
}

// Register migration
@Database(entities = [TaskEntity::class, TagEntity::class], version = 2)
abstract class AppDatabase : RoomDatabase() {
    companion object {
        fun getDatabase(context: Context): AppDatabase {
            return Room.databaseBuilder(
                context.applicationContext,
                AppDatabase::class.java,
                "app_database"
            )
                .addMigrations(MIGRATION_1_2)
                .build()
        }
    }
}
```

**IndexedDB (TypeScript):**

```typescript
// infrastructure/storage/IndexedDBMigrations.ts
export class IndexedDBMigrations {
    private dbName = 'AppDatabase';
    
    async migrate(): Promise<IDBDatabase> {
        return new Promise((resolve, reject) => {
            // Increment version to trigger migration
            const request = indexedDB.open(this.dbName, 2);
            
            request.onerror = () => reject(request.error);
            request.onsuccess = () => resolve(request.result);
            
            request.onupgradeneeded = (event) => {
                const db = (event.target as IDBOpenDBRequest).result;
                const oldVersion = event.oldVersion;
                const newVersion = event.newVersion || 0;
                
                // Migration from version 1 to 2
                if (oldVersion < 2) {
                    this.migrateToV2(db);
                }
                
                // Future migrations
                // if (oldVersion < 3) {
                //     this.migrateToV3(db);
                // }
            };
        });
    }
    
    private migrateToV2(db: IDBDatabase): void {
        // Add new object store
        if (!db.objectStoreNames.contains('tags')) {
            const tagStore = db.createObjectStore('tags', { keyPath: 'id' });
            tagStore.createIndex('name', 'name', { unique: false });
        }
        
        // Add new index to existing store
        const tx = (event.target as IDBOpenDBRequest).transaction!;
        const taskStore = tx.objectStore('tasks');
        
        if (!taskStore.indexNames.contains('priority')) {
            taskStore.createIndex('priority', 'priority', { unique: false });
        }
        
        // Migrate data
        this.migrateTaskData(taskStore);
    }
    
    private migrateTaskData(store: IDBObjectStore): void {
        const request = store.openCursor();
        
        request.onsuccess = (event) => {
            const cursor = (event.target as IDBRequest).result;
            if (cursor) {
                const task = cursor.value;
                
                // Add default priority if missing
                if (!task.priority) {
                    task.priority = 'medium';
                    cursor.update(task);
                }
                
                cursor.continue();
            }
        };
    }
}
```

**Drift (Flutter):**

```dart
// infrastructure/database/migrations.dart
import 'package:drift/drift.dart';

@DriftDatabase(tables: [Tasks, Tags])
class AppDatabase extends _$AppDatabase {
  AppDatabase() : super(_openConnection());
  
  @override
  int get schemaVersion => 2;
  
  @override
  MigrationStrategy get migration {
    return MigrationStrategy(
      onCreate: (Migrator m) async {
        await m.createAll();
      },
      onUpgrade: (Migrator m, int from, int to) async {
        if (from < 2) {
          // Add new column
          await m.addColumn(tasks, tasks.priority);
          
          // Create new table
          await m.createTable(tags);
          
          // Set default values for existing rows
          await customStatement(
            'UPDATE tasks SET priority = ? WHERE priority IS NULL',
            ['medium'],
          );
        }
      },
    );
  }
}
```

### Data Migration

**Migrating Between Storage Technologies:**

```typescript
// infrastructure/storage/StorageMigrator.ts
export class StorageMigrator {
    async migrateFromLocalStorageToIndexedDB(): Promise<void> {
        // Read from localStorage
        const tasksJson = localStorage.getItem('tasks');
        if (!tasksJson) return;
        
        const tasks = JSON.parse(tasksJson);
        
        // Write to IndexedDB
        const db = await this.openIndexedDB();
        const tx = db.transaction(['tasks'], 'readwrite');
        const store = tx.objectStore('tasks');
        
        for (const task of tasks) {
            await store.add(task);
        }
        
        // Clear localStorage after successful migration
        localStorage.removeItem('tasks');
    }
    
    async migrateFromIndexedDBToSQLite(): Promise<void> {
        // Read from IndexedDB
        const indexedDB = new IndexedDBStorage();
        await indexedDB.initialize();
        const tasks = await indexedDB.findAll('tasks');
        
        // Write to SQLite (WASM)
        const sqlite = new SqliteWebStorage();
        await sqlite.initialize();
        
        for (const task of tasks) {
            await sqlite.insert(task);
        }
        
        // Optionally clear IndexedDB
        await indexedDB.clear('tasks');
    }
}
```

## Encryption at Rest

### SQLite Encryption

**Android with SQLCipher:**

```kotlin
// infrastructure/database/EncryptedDatabase.kt
package com.example.infrastructure.database

import net.sqlcipher.database.SQLiteDatabase
import net.sqlcipher.database.SupportFactory

@Database(entities = [TaskEntity::class], version = 1)
abstract class EncryptedAppDatabase : RoomDatabase() {
    companion object {
        fun getDatabase(context: Context, passphrase: String): EncryptedAppDatabase {
            // Initialize SQLCipher
            SQLiteDatabase.loadLibs(context)
            
            val factory = SupportFactory(passphrase.toByteArray())
            
            return Room.databaseBuilder(
                context.applicationContext,
                EncryptedAppDatabase::class.java,
                "encrypted_database"
            )
                .openHelperFactory(factory)
                .build()
        }
    }
}
```

**iOS with SQLCipher (Swift):**

```swift
// infrastructure/storage/EncryptedDatabase.swift
import SQLCipher

class EncryptedDatabase {
    private var db: OpaquePointer?
    
    func open(path: String, key: String) throws {
        guard sqlite3_open(path, &db) == SQLITE_OK else {
            throw DatabaseError.openFailed
        }
        
        // Set encryption key
        let keyData = key.data(using: .utf8)!
        let keyPointer = (keyData as NSData).bytes
        
        guard sqlite3_key(db, keyPointer, Int32(keyData.count)) == SQLITE_OK else {
            throw DatabaseError.encryptionFailed
        }
    }
}
```

### IndexedDB Encryption

**Client-Side Encryption:**

```typescript
// infrastructure/storage/EncryptedIndexedDB.ts
import { AES, enc } from 'crypto-js';

export class EncryptedIndexedDB {
    constructor(
        private readonly storage: IndexedDBStorage,
        private readonly encryptionKey: string
    ) {}
    
    async insert(storeName: string, data: any): Promise<void> {
        const encrypted = this.encrypt(data);
        await this.storage.insert(storeName, {
            id: data.id,
            data: encrypted
        });
    }
    
    async findById(storeName: string, id: string): Promise<any | null> {
        const result = await this.storage.findById(storeName, id);
        if (!result) return null;
        
        return this.decrypt(result.data);
    }
    
    private encrypt(data: any): string {
        const json = JSON.stringify(data);
        return AES.encrypt(json, this.encryptionKey).toString();
    }
    
    private decrypt(encrypted: string): any {
        const decrypted = AES.decrypt(encrypted, this.encryptionKey);
        const json = decrypted.toString(enc.Utf8);
        return JSON.parse(json);
    }
}
```

### Key Management

**Secure Key Storage:**

```typescript
// infrastructure/security/KeyManager.ts
export class KeyManager {
    private static readonly KEY_NAME = 'encryption_key';
    
    async generateKey(): Promise<CryptoKey> {
        return await crypto.subtle.generateKey(
            {
                name: 'AES-GCM',
                length: 256
            },
            true,
            ['encrypt', 'decrypt']
        );
    }
    
    async storeKey(key: CryptoKey): Promise<void> {
        const exported = await crypto.subtle.exportKey('jwk', key);
        
        // Store in secure location (e.g., encrypted with user password)
        sessionStorage.setItem(KEY_NAME, JSON.stringify(exported));
    }
    
    async retrieveKey(): Promise<CryptoKey | null> {
        const stored = sessionStorage.getItem(KEY_NAME);
        if (!stored) return null;
        
        const jwk = JSON.parse(stored);
        return await crypto.subtle.importKey(
            'jwk',
            jwk,
            { name: 'AES-GCM', length: 256 },
            true,
            ['encrypt', 'decrypt']
        );
    }
    
    clearKey(): void {
        sessionStorage.removeItem(KEY_NAME);
    }
}
```

## Performance Optimization

### Indexing

**Create Indexes for Frequent Queries:**

```sql
-- SQLite
CREATE INDEX idx_tasks_status ON tasks(status);
CREATE INDEX idx_tasks_synced ON tasks(synced);
CREATE INDEX idx_tasks_updated_at ON tasks(updated_at);

-- Composite index for common query patterns
CREATE INDEX idx_tasks_status_synced ON tasks(status, synced);
```

**IndexedDB Indexes:**

```typescript
// Create indexes during database setup
request.onupgradeneeded = (event) => {
    const db = (event.target as IDBOpenDBRequest).result;
    const store = db.createObjectStore('tasks', { keyPath: 'id' });
    
    // Single-column indexes
    store.createIndex('status', 'status', { unique: false });
    store.createIndex('synced', 'synced', { unique: false });
    store.createIndex('updatedAt', 'updatedAt', { unique: false });
    
    // Compound index
    store.createIndex('status_synced', ['status', 'synced'], { unique: false });
};
```

### Batch Operations

**SQLite Transactions:**

```kotlin
// Batch insert with transaction
suspend fun insertBatch(tasks: List<Task>) {
    database.withTransaction {
        tasks.forEach { task ->
            taskDao.insert(task)
        }
    }
}
```

**IndexedDB Batch:**

```typescript
async insertBatch(storeName: string, items: any[]): Promise<void> {
    const tx = this.db!.transaction([storeName], 'readwrite');
    const store = tx.objectStore(storeName);
    
    for (const item of items) {
        store.add(item);
    }
    
    return new Promise((resolve, reject) => {
        tx.oncomplete = () => resolve();
        tx.onerror = () => reject(tx.error);
    });
}
```

### Query Optimization

**Use Prepared Statements:**

```rust
// Rust with rusqlite
pub fn find_by_status(&self, status: &str) -> Result<Vec<Task>> {
    let conn = self.conn.lock().unwrap();
    
    // Prepared statement (cached by rusqlite)
    let mut stmt = conn.prepare_cached(
        "SELECT id, title, status, created_at, updated_at, synced
         FROM tasks WHERE status = ?1"
    )?;
    
    let tasks = stmt.query_map(params![status], |row| {
        Ok(Task {
            id: row.get(0)?,
            title: row.get(1)?,
            status: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
            synced: row.get::<_, i32>(5)? != 0,
        })
    })?
    .collect::<Result<Vec<_>>>()?;
    
    Ok(tasks)
}
```

### Pagination

**Limit Query Results:**

```typescript
// IndexedDB pagination
async findPaginated(
    storeName: string,
    page: number,
    pageSize: number
): Promise<any[]> {
    return new Promise((resolve, reject) => {
        const tx = this.db!.transaction([storeName], 'readonly');
        const store = tx.objectStore(storeName);
        const request = store.openCursor();
        
        const results: any[] = [];
        let skipped = 0;
        const skipCount = page * pageSize;
        
        request.onsuccess = (event) => {
            const cursor = (event.target as IDBRequest).result;
            
            if (cursor) {
                if (skipped < skipCount) {
                    skipped++;
                    cursor.continue();
                } else if (results.length < pageSize) {
                    results.push(cursor.value);
                    cursor.continue();
                } else {
                    resolve(results);
                }
            } else {
                resolve(results);
            }
        };
        
        request.onerror = () => reject(request.error);
    });
}
```

### Lazy Loading

**Load Data On-Demand:**

```typescript
// Load only IDs initially, fetch full data when needed
async loadTaskList(): Promise<TaskSummary[]> {
    const summaries = await this.db.exec(
        `SELECT id, title, status FROM tasks ORDER BY updated_at DESC LIMIT 50`
    );
    
    return summaries.map(row => ({
        id: row[0],
        title: row[1],
        status: row[2]
    }));
}

async loadTaskDetails(id: string): Promise<Task> {
    const result = await this.db.exec(
        `SELECT * FROM tasks WHERE id = ?`,
        [id]
    );
    
    return this.rowToTask(result[0].values[0]);
}
```

## Summary

Local storage strategies for offline-first applications:

- **SQLite**: Best for mobile/desktop with complex queries
- **IndexedDB**: Best for web applications with structured data
- **Protocol Buffers**: Efficient serialization for cross-platform data
- **Encryption**: Protect sensitive data at rest
- **Migrations**: Handle schema evolution gracefully
- **Optimization**: Use indexes, batching, and pagination

Key takeaways:

1. Choose storage technology based on platform and requirements
2. Implement proper indexing for query performance
3. Use transactions for batch operations
4. Encrypt sensitive data at rest
5. Plan for schema migrations from the start
6. Monitor storage usage and handle limits
7. Optimize queries with prepared statements and pagination
