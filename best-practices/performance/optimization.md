# Performance Optimization Best Practices

## Introduction

This document provides comprehensive best practices for optimizing application performance across database queries, caching, resource management, and system architecture. These guidelines are based on current industry standards (2024-2025) and proven optimization techniques.

## Core Principles

### Measure First, Optimize Second

- Profile before optimizing
- Identify actual bottlenecks, not assumed ones
- Use metrics to validate improvements
- Avoid premature optimization

### 80/20 Rule

- 80% of performance issues come from 20% of code
- Focus on high-impact optimizations
- Don't optimize code that runs infrequently

### Scalability Considerations

- Design for horizontal scaling
- Avoid single points of contention
- Use asynchronous processing where appropriate
- Implement proper resource pooling

## Database Query Optimization

### The N+1 Query Problem

**Problem**: Making N+1 database calls instead of 1 optimized query

```typescript
// ❌ Bad: N+1 queries
async function getUsersWithOrders() {
  const users = await db.users.findAll(); // 1 query
  
  for (const user of users) {
    user.orders = await db.orders.findByUserId(user.id); // N queries
  }
  
  return users;
}

// ✅ Good: Single query with join
async function getUsersWithOrders() {
  return await db.users.findAll({
    include: [{ model: db.orders }] // 1 query with join
  });
}
```

### Eager Loading vs Lazy Loading

**Eager Loading**: Load related data upfront

```typescript
// TypeORM eager loading
@Entity()
class User {
  @OneToMany(() => Order, order => order.user, { eager: true })
  orders: Order[];
}
```

**Lazy Loading**: Load related data on demand

```typescript
// Load only when needed
const user = await userRepository.findOne(id);
if (needsOrders) {
  user.orders = await orderRepository.findByUserId(id);
}
```

**When to Use**

- Eager loading: When you always need related data
- Lazy loading: When related data is rarely needed
- Selective eager loading: Use query-specific includes

### Query Optimization Techniques

**Use Indexes Effectively**

```sql
-- Create indexes on frequently queried columns
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_orders_user_id ON orders(user_id);
CREATE INDEX idx_orders_created_at ON orders(created_at);

-- Composite indexes for multi-column queries
CREATE INDEX idx_orders_user_status ON orders(user_id, status);
```

**Avoid SELECT ***

```typescript
// ❌ Bad: Fetches all columns
const users = await db.query('SELECT * FROM users');

// ✅ Good: Fetch only needed columns
const users = await db.query('SELECT id, name, email FROM users');
```

**Use Query Limits**

```typescript
// Always limit query results
const recentOrders = await db.orders.findAll({
  limit: 100,
  order: [['created_at', 'DESC']]
});
```

**Optimize JOINs**

```sql
-- Use INNER JOIN when possible (faster than LEFT JOIN)
SELECT u.id, u.name, o.total
FROM users u
INNER JOIN orders o ON u.id = o.user_id
WHERE o.status = 'completed';

-- Avoid joining large tables unnecessarily
-- Consider denormalization for frequently accessed data
```

### Query Analysis and Monitoring

**Use EXPLAIN to Analyze Queries**

```sql
-- PostgreSQL
EXPLAIN ANALYZE
SELECT * FROM orders WHERE user_id = 123;

-- MySQL
EXPLAIN
SELECT * FROM orders WHERE user_id = 123;
```

**Monitor Slow Queries**

```typescript
// Log slow queries
const slowQueryThreshold = 1000; // 1 second

db.on('query', (query, duration) => {
  if (duration > slowQueryThreshold) {
    logger.warn('Slow query detected', {
      query,
      duration,
      threshold: slowQueryThreshold
    });
  }
});
```

### Batch Operations

**Batch Inserts**

```typescript
// ❌ Bad: Individual inserts
for (const user of users) {
  await db.users.insert(user);
}

// ✅ Good: Batch insert
await db.users.insertMany(users);
```

**Batch Updates**

```typescript
// ❌ Bad: Individual updates
for (const id of userIds) {
  await db.users.update({ id }, { status: 'active' });
}

// ✅ Good: Batch update
await db.users.updateMany(
  { id: { $in: userIds } },
  { status: 'active' }
);
```

### Database Connection Pooling

**Connection Pool Configuration**

```typescript
// PostgreSQL connection pool
import { Pool } from 'pg';

const pool = new Pool({
  host: 'localhost',
  database: 'mydb',
  user: 'user',
  password: 'password',
  // Pool configuration
  max: 20, // Maximum number of connections
  min: 5, // Minimum number of connections
  idleTimeoutMillis: 30000, // Close idle connections after 30s
  connectionTimeoutMillis: 2000, // Timeout for acquiring connection
  maxUses: 7500, // Close connection after 7500 uses
});

// Always release connections
async function queryDatabase(sql: string) {
  const client = await pool.connect();
  try {
    const result = await client.query(sql);
    return result.rows;
  } finally {
    client.release(); // Always release
  }
}
```

**Pool Size Calculation**

```
Optimal Pool Size = ((Core Count * 2) + Effective Spindle Count)

For CPU-bound applications: Core Count + 1
For I/O-bound applications: Core Count * 2
```

**Monitor Connection Pool**

```typescript
// Monitor pool health
setInterval(() => {
  logger.info('Connection pool stats', {
    total: pool.totalCount,
    idle: pool.idleCount,
    waiting: pool.waitingCount
  });
}, 60000); // Every minute
```

## Caching Strategies

### Cache Levels

**1. Application-Level Cache (In-Memory)**

```typescript
// Simple in-memory cache
class MemoryCache {
  private cache = new Map<string, { value: any; expiry: number }>();
  
  set(key: string, value: any, ttl: number = 3600): void {
    this.cache.set(key, {
      value,
      expiry: Date.now() + (ttl * 1000)
    });
  }
  
  get(key: string): any | null {
    const item = this.cache.get(key);
    if (!item) return null;
    
    if (Date.now() > item.expiry) {
      this.cache.delete(key);
      return null;
    }
    
    return item.value;
  }
  
  delete(key: string): void {
    this.cache.delete(key);
  }
}
```

**2. Distributed Cache (Redis/Memcached)**

```typescript
// Redis caching
import Redis from 'ioredis';

const redis = new Redis({
  host: 'localhost',
  port: 6379,
  maxRetriesPerRequest: 3,
  retryStrategy: (times) => Math.min(times * 50, 2000)
});

async function getCachedData<T>(
  key: string,
  fetchFn: () => Promise<T>,
  ttl: number = 3600
): Promise<T> {
  // Try cache first
  const cached = await redis.get(key);
  if (cached) {
    return JSON.parse(cached);
  }
  
  // Fetch from source
  const data = await fetchFn();
  
  // Store in cache
  await redis.setex(key, ttl, JSON.stringify(data));
  
  return data;
}
```

**3. CDN Cache (Static Assets)**

- Use CDN for static assets (images, CSS, JS)
- Set appropriate Cache-Control headers
- Use versioned URLs for cache busting

### Caching Patterns

**Cache-Aside (Lazy Loading)**

```typescript
async function getUser(userId: string): Promise<User> {
  const cacheKey = `user:${userId}`;
  
  // Check cache
  const cached = await cache.get(cacheKey);
  if (cached) return cached;
  
  // Fetch from database
  const user = await db.users.findById(userId);
  
  // Store in cache
  await cache.set(cacheKey, user, 3600);
  
  return user;
}
```

**Write-Through Cache**

```typescript
async function updateUser(userId: string, data: Partial<User>): Promise<User> {
  // Update database
  const user = await db.users.update(userId, data);
  
  // Update cache immediately
  const cacheKey = `user:${userId}`;
  await cache.set(cacheKey, user, 3600);
  
  return user;
}
```

**Write-Behind Cache (Write-Back)**

```typescript
// Queue writes for batch processing
const writeQueue = new Queue();

async function updateUserAsync(userId: string, data: Partial<User>): Promise<void> {
  // Update cache immediately
  const cacheKey = `user:${userId}`;
  await cache.set(cacheKey, data, 3600);
  
  // Queue database write
  writeQueue.add({ userId, data });
}

// Process queue periodically
setInterval(async () => {
  const batch = writeQueue.getBatch(100);
  await db.users.updateMany(batch);
}, 5000);
```

**Cache Invalidation**

```typescript
// Invalidate cache on update
async function updateUser(userId: string, data: Partial<User>): Promise<User> {
  const user = await db.users.update(userId, data);
  
  // Invalidate related caches
  await Promise.all([
    cache.delete(`user:${userId}`),
    cache.delete(`user:${userId}:profile`),
    cache.delete(`user:${userId}:orders`)
  ]);
  
  return user;
}

// Pattern-based invalidation
async function invalidateUserCaches(userId: string): Promise<void> {
  const pattern = `user:${userId}:*`;
  const keys = await redis.keys(pattern);
  if (keys.length > 0) {
    await redis.del(...keys);
  }
}
```

### Cache Best Practices

**Set Appropriate TTL**

- Frequently changing data: 5-15 minutes
- Moderately changing data: 1-6 hours
- Rarely changing data: 24 hours+
- Static data: 7-30 days

**Cache Key Naming**

```typescript
// Use consistent, hierarchical naming
const cacheKeys = {
  user: (id: string) => `user:${id}`,
  userProfile: (id: string) => `user:${id}:profile`,
  userOrders: (id: string) => `user:${id}:orders`,
  productList: (category: string, page: number) => `products:${category}:page:${page}`
};
```

**Handle Cache Failures Gracefully**

```typescript
async function getCachedData<T>(
  key: string,
  fetchFn: () => Promise<T>
): Promise<T> {
  try {
    const cached = await cache.get(key);
    if (cached) return cached;
  } catch (error) {
    logger.warn('Cache read failed', { key, error });
    // Continue to fetch from source
  }
  
  const data = await fetchFn();
  
  try {
    await cache.set(key, data);
  } catch (error) {
    logger.warn('Cache write failed', { key, error });
    // Don't fail the request
  }
  
  return data;
}
```

**Avoid Cache Stampede**

```typescript
// Use locking to prevent multiple simultaneous fetches
import { Mutex } from 'async-mutex';

const mutexes = new Map<string, Mutex>();

async function getCachedDataWithLock<T>(
  key: string,
  fetchFn: () => Promise<T>,
  ttl: number = 3600
): Promise<T> {
  // Check cache first
  const cached = await cache.get(key);
  if (cached) return cached;
  
  // Acquire lock for this key
  if (!mutexes.has(key)) {
    mutexes.set(key, new Mutex());
  }
  const mutex = mutexes.get(key)!;
  
  return await mutex.runExclusive(async () => {
    // Double-check cache after acquiring lock
    const cached = await cache.get(key);
    if (cached) return cached;
    
    // Fetch and cache
    const data = await fetchFn();
    await cache.set(key, data, ttl);
    
    return data;
  });
}
```

## Pagination and Lazy Loading

### Pagination Strategies

**Offset-Based Pagination**

```typescript
// Simple but can be slow for large offsets
async function getUsers(page: number, limit: number = 20) {
  const offset = (page - 1) * limit;
  
  return await db.users.findAll({
    limit,
    offset,
    order: [['created_at', 'DESC']]
  });
}
```

**Cursor-Based Pagination (Keyset Pagination)**

```typescript
// More efficient for large datasets
async function getUsersAfter(cursor: string | null, limit: number = 20) {
  const query: any = {
    limit,
    order: [['id', 'ASC']]
  };
  
  if (cursor) {
    query.where = {
      id: { $gt: cursor }
    };
  }
  
  const users = await db.users.findAll(query);
  
  return {
    data: users,
    nextCursor: users.length > 0 ? users[users.length - 1].id : null,
    hasMore: users.length === limit
  };
}
```

**Seek Method (Best for Large Datasets)**

```typescript
// Most efficient for deep pagination
async function getUsersSeek(lastId: string | null, lastCreatedAt: Date | null, limit: number = 20) {
  let query = db.users.createQueryBuilder('user');
  
  if (lastId && lastCreatedAt) {
    query = query.where(
      '(user.created_at, user.id) > (:lastCreatedAt, :lastId)',
      { lastCreatedAt, lastId }
    );
  }
  
  const users = await query
    .orderBy('user.created_at', 'ASC')
    .addOrderBy('user.id', 'ASC')
    .limit(limit)
    .getMany();
  
  return {
    data: users,
    nextCursor: users.length > 0 ? {
      id: users[users.length - 1].id,
      createdAt: users[users.length - 1].createdAt
    } : null
  };
}
```

### Pagination Best Practices

**Enforce Maximum Limit**

```typescript
const MAX_PAGE_SIZE = 100;

function validatePageSize(limit: number): number {
  return Math.min(limit, MAX_PAGE_SIZE);
}
```

**Lazy Load Total Count**

```typescript
// Only compute total when explicitly requested
async function getUsersPaginated(page: number, limit: number, includeTotalCount: boolean = false) {
  const offset = (page - 1) * limit;
  
  const [users, totalCount] = await Promise.all([
    db.users.findAll({ limit, offset }),
    includeTotalCount ? db.users.count() : Promise.resolve(null)
  ]);
  
  return {
    data: users,
    page,
    limit,
    totalCount
  };
}
```

**Index for Pagination**

```sql
-- Create composite index for efficient pagination
CREATE INDEX idx_users_created_id ON users(created_at DESC, id DESC);
```

### Lazy Loading Patterns

**Infinite Scroll**

```typescript
// Frontend: Load more as user scrolls
class InfiniteScroll {
  private cursor: string | null = null;
  private loading = false;
  
  async loadMore() {
    if (this.loading) return;
    
    this.loading = true;
    try {
      const response = await api.getUsers(this.cursor, 20);
      this.appendUsers(response.data);
      this.cursor = response.nextCursor;
    } finally {
      this.loading = false;
    }
  }
  
  onScroll() {
    const scrollPosition = window.scrollY + window.innerHeight;
    const threshold = document.body.scrollHeight - 200;
    
    if (scrollPosition >= threshold && this.cursor) {
      this.loadMore();
    }
  }
}
```

**Virtual Scrolling**

```typescript
// Render only visible items
class VirtualList {
  private itemHeight = 50;
  private visibleCount = 20;
  
  getVisibleRange(scrollTop: number) {
    const start = Math.floor(scrollTop / this.itemHeight);
    const end = start + this.visibleCount;
    
    return { start, end };
  }
  
  render(scrollTop: number, items: any[]) {
    const { start, end } = this.getVisibleRange(scrollTop);
    const visibleItems = items.slice(start, end);
    
    return {
      items: visibleItems,
      offsetY: start * this.itemHeight,
      totalHeight: items.length * this.itemHeight
    };
  }
}
```

## Background Processing

### Async Job Queues

**Job Queue Implementation**

```typescript
import Bull from 'bull';

// Create queue
const emailQueue = new Bull('email', {
  redis: { host: 'localhost', port: 6379 }
});

// Add job to queue
async function sendEmailAsync(to: string, subject: string, body: string) {
  await emailQueue.add({
    to,
    subject,
    body
  }, {
    attempts: 3,
    backoff: {
      type: 'exponential',
      delay: 2000
    }
  });
}

// Process jobs
emailQueue.process(async (job) => {
  const { to, subject, body } = job.data;
  await emailService.send(to, subject, body);
});

// Handle failures
emailQueue.on('failed', (job, err) => {
  logger.error('Email job failed', {
    jobId: job.id,
    error: err.message,
    data: job.data
  });
});
```

### Background Task Patterns

**Fire and Forget**

```typescript
// Don't wait for non-critical operations
async function createUser(userData: UserData) {
  const user = await db.users.create(userData);
  
  // Fire and forget
  sendWelcomeEmail(user.email).catch(err => {
    logger.error('Welcome email failed', { userId: user.id, error: err });
  });
  
  return user;
}
```

**Scheduled Jobs**

```typescript
import cron from 'node-cron';

// Run cleanup job daily at 2 AM
cron.schedule('0 2 * * *', async () => {
  await cleanupOldData();
});

// Run report generation every hour
cron.schedule('0 * * * *', async () => {
  await generateHourlyReport();
});
```

## Resource Pooling

### Thread/Worker Pools

**Worker Pool for CPU-Intensive Tasks**

```typescript
import { Worker, isMainThread, parentPort, workerData } from 'worker_threads';

class WorkerPool {
  private workers: Worker[] = [];
  private queue: Array<{ task: any; resolve: Function; reject: Function }> = [];
  
  constructor(private poolSize: number, private workerScript: string) {
    for (let i = 0; i < poolSize; i++) {
      this.createWorker();
    }
  }
  
  private createWorker() {
    const worker = new Worker(this.workerScript);
    
    worker.on('message', (result) => {
      const next = this.queue.shift();
      if (next) {
        this.executeTask(worker, next);
      } else {
        this.workers.push(worker);
      }
    });
    
    this.workers.push(worker);
  }
  
  async execute(task: any): Promise<any> {
    return new Promise((resolve, reject) => {
      const worker = this.workers.pop();
      
      if (worker) {
        this.executeTask(worker, { task, resolve, reject });
      } else {
        this.queue.push({ task, resolve, reject });
      }
    });
  }
  
  private executeTask(worker: Worker, { task, resolve, reject }: any) {
    worker.once('message', resolve);
    worker.once('error', reject);
    worker.postMessage(task);
  }
}
```

### HTTP Connection Pooling

**HTTP Agent Configuration**

```typescript
import http from 'http';
import https from 'https';

// Configure HTTP agent with connection pooling
const httpAgent = new http.Agent({
  keepAlive: true,
  maxSockets: 50,
  maxFreeSockets: 10,
  timeout: 60000,
  keepAliveMsecs: 30000
});

const httpsAgent = new https.Agent({
  keepAlive: true,
  maxSockets: 50,
  maxFreeSockets: 10,
  timeout: 60000,
  keepAliveMsecs: 30000
});

// Use with axios
import axios from 'axios';

const api = axios.create({
  httpAgent,
  httpsAgent
});
```

## Memory Management

### Memory Leak Prevention

**Avoid Memory Leaks**

```typescript
// ❌ Bad: Event listener not removed
class Component {
  constructor() {
    window.addEventListener('resize', this.handleResize);
  }
  
  handleResize() {
    // Handle resize
  }
}

// ✅ Good: Clean up event listeners
class Component {
  constructor() {
    this.handleResize = this.handleResize.bind(this);
    window.addEventListener('resize', this.handleResize);
  }
  
  destroy() {
    window.removeEventListener('resize', this.handleResize);
  }
  
  handleResize() {
    // Handle resize
  }
}
```

**Stream Large Files**

```typescript
// ❌ Bad: Load entire file into memory
async function processLargeFile(filePath: string) {
  const content = await fs.readFile(filePath, 'utf8');
  return processContent(content);
}

// ✅ Good: Stream file
async function processLargeFile(filePath: string) {
  const stream = fs.createReadStream(filePath);
  const processor = new Transform({
    transform(chunk, encoding, callback) {
      // Process chunk
      callback(null, processChunk(chunk));
    }
  });
  
  return pipeline(stream, processor, outputStream);
}
```

### Garbage Collection Optimization

**Reduce Object Creation**

```typescript
// ❌ Bad: Creates new object on every call
function formatUser(user: User) {
  return {
    id: user.id,
    name: user.name,
    email: user.email
  };
}

// ✅ Good: Reuse object when possible
const userFormatter = {
  format(user: User, target: any = {}) {
    target.id = user.id;
    target.name = user.name;
    target.email = user.email;
    return target;
  }
};
```

**Monitor Memory Usage**

```typescript
// Monitor heap usage
setInterval(() => {
  const usage = process.memoryUsage();
  logger.info('Memory usage', {
    heapUsed: Math.round(usage.heapUsed / 1024 / 1024) + ' MB',
    heapTotal: Math.round(usage.heapTotal / 1024 / 1024) + ' MB',
    external: Math.round(usage.external / 1024 / 1024) + ' MB'
  });
  
  // Alert if memory usage is high
  if (usage.heapUsed / usage.heapTotal > 0.9) {
    logger.warn('High memory usage detected');
  }
}, 60000);
```

## API Performance

### Response Compression

**Enable Gzip/Brotli Compression**

```typescript
import compression from 'compression';

app.use(compression({
  level: 6, // Compression level (0-9)
  threshold: 1024, // Only compress responses > 1KB
  filter: (req, res) => {
    if (req.headers['x-no-compression']) {
      return false;
    }
    return compression.filter(req, res);
  }
}));
```

### Response Optimization

**Minimize Payload Size**

```typescript
// ❌ Bad: Return entire object with unnecessary fields
async function getUser(id: string) {
  return await db.users.findById(id); // Returns all fields
}

// ✅ Good: Return only necessary fields
async function getUser(id: string) {
  return await db.users.findById(id, {
    select: ['id', 'name', 'email', 'avatar']
  });
}

// ✅ Better: Support field selection
async function getUser(id: string, fields?: string[]) {
  return await db.users.findById(id, {
    select: fields || ['id', 'name', 'email']
  });
}
```

**Use ETags for Caching**

```typescript
import etag from 'etag';

app.get('/api/users/:id', async (req, res) => {
  const user = await getUser(req.params.id);
  const userEtag = etag(JSON.stringify(user));
  
  // Check if client has cached version
  if (req.headers['if-none-match'] === userEtag) {
    return res.status(304).end();
  }
  
  res.setHeader('ETag', userEtag);
  res.setHeader('Cache-Control', 'private, max-age=300'); // 5 minutes
  res.json(user);
});
```

### Rate Limiting

**Implement Rate Limiting**

```typescript
import rateLimit from 'express-rate-limit';

// Global rate limit
const globalLimiter = rateLimit({
  windowMs: 15 * 60 * 1000, // 15 minutes
  max: 100, // Limit each IP to 100 requests per windowMs
  standardHeaders: true,
  legacyHeaders: false,
  handler: (req, res) => {
    res.status(429).json({
      error: 'Too many requests',
      retryAfter: req.rateLimit.resetTime
    });
  }
});

// Endpoint-specific rate limit
const authLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 5, // 5 login attempts per 15 minutes
  skipSuccessfulRequests: true
});

app.use('/api/', globalLimiter);
app.post('/api/auth/login', authLimiter, loginHandler);
```

## Frontend Performance

### Code Splitting

**Dynamic Imports**

```typescript
// Lazy load components
const Dashboard = lazy(() => import('./Dashboard'));
const Settings = lazy(() => import('./Settings'));

function App() {
  return (
    <Suspense fallback={<Loading />}>
      <Routes>
        <Route path="/dashboard" element={<Dashboard />} />
        <Route path="/settings" element={<Settings />} />
      </Routes>
    </Suspense>
  );
}
```

### Asset Optimization

**Image Optimization**

- Use WebP format with fallbacks
- Implement lazy loading for images
- Use responsive images (srcset)
- Compress images before deployment

```html
<!-- Responsive images with lazy loading -->
<img
  src="image-small.webp"
  srcset="image-small.webp 400w, image-medium.webp 800w, image-large.webp 1200w"
  sizes="(max-width: 400px) 400px, (max-width: 800px) 800px, 1200px"
  loading="lazy"
  alt="Description"
/>
```

### Bundle Optimization

**Webpack Configuration**

```javascript
module.exports = {
  optimization: {
    splitChunks: {
      chunks: 'all',
      cacheGroups: {
        vendor: {
          test: /[\\/]node_modules[\\/]/,
          name: 'vendors',
          priority: 10
        },
        common: {
          minChunks: 2,
          priority: 5,
          reuseExistingChunk: true
        }
      }
    },
    minimize: true,
    usedExports: true // Tree shaking
  }
};
```

## Monitoring and Profiling

### Performance Metrics

**Key Metrics to Track**

- Response time (p50, p95, p99)
- Throughput (requests per second)
- Error rate
- Database query time
- Cache hit rate
- Memory usage
- CPU usage

**Application Performance Monitoring**

```typescript
import { performance } from 'perf_hooks';

// Measure operation duration
async function measurePerformance<T>(
  name: string,
  operation: () => Promise<T>
): Promise<T> {
  const start = performance.now();
  
  try {
    const result = await operation();
    const duration = performance.now() - start;
    
    logger.info('Performance metric', {
      operation: name,
      duration: Math.round(duration),
      success: true
    });
    
    return result;
  } catch (error) {
    const duration = performance.now() - start;
    
    logger.error('Performance metric', {
      operation: name,
      duration: Math.round(duration),
      success: false,
      error: error.message
    });
    
    throw error;
  }
}

// Usage
const users = await measurePerformance('getUsers', () => db.users.findAll());
```

### Profiling Tools

**Node.js Profiling**

```bash
# CPU profiling
node --prof app.js
node --prof-process isolate-*.log > processed.txt

# Heap snapshot
node --inspect app.js
# Then use Chrome DevTools to capture heap snapshot
```

**Database Query Profiling**

```typescript
// Log all queries with execution time
db.on('query', (sql, duration) => {
  if (duration > 100) { // Log queries > 100ms
    logger.warn('Slow query', { sql, duration });
  }
});
```

## Load Testing

### Load Testing Tools

**Artillery**

```yaml
# load-test.yml
config:
  target: 'http://localhost:3000'
  phases:
    - duration: 60
      arrivalRate: 10
      name: "Warm up"
    - duration: 300
      arrivalRate: 50
      name: "Sustained load"
    - duration: 60
      arrivalRate: 100
      name: "Spike"

scenarios:
  - name: "Get users"
    flow:
      - get:
          url: "/api/users"
      - think: 1
```

**k6**

```javascript
import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  stages: [
    { duration: '1m', target: 50 },
    { duration: '3m', target: 100 },
    { duration: '1m', target: 0 },
  ],
  thresholds: {
    http_req_duration: ['p(95)<500'], // 95% of requests must complete below 500ms
    http_req_failed: ['rate<0.01'], // Error rate must be below 1%
  },
};

export default function () {
  const res = http.get('http://localhost:3000/api/users');
  check(res, {
    'status is 200': (r) => r.status === 200,
    'response time < 500ms': (r) => r.timings.duration < 500,
  });
  sleep(1);
}
```

## Performance Checklist

### Database

- [ ] Indexes on frequently queried columns
- [ ] No N+1 queries
- [ ] Connection pooling configured
- [ ] Slow query logging enabled
- [ ] Query result caching implemented
- [ ] Batch operations for bulk updates

### Caching

- [ ] Redis/Memcached for distributed caching
- [ ] Appropriate TTL values set
- [ ] Cache invalidation strategy implemented
- [ ] Cache hit rate monitored
- [ ] CDN for static assets

### API

- [ ] Response compression enabled
- [ ] Pagination implemented
- [ ] Rate limiting configured
- [ ] ETags for caching
- [ ] Field selection supported
- [ ] API response times monitored

### Frontend

- [ ] Code splitting implemented
- [ ] Images optimized and lazy loaded
- [ ] Bundle size optimized
- [ ] Service worker for offline support
- [ ] Critical CSS inlined

### Infrastructure

- [ ] Horizontal scaling configured
- [ ] Load balancer in place
- [ ] Auto-scaling policies defined
- [ ] Health checks implemented
- [ ] Monitoring and alerting configured

## References

- Web Performance Working Group (W3C)
- Google Web Vitals
- AWS Performance Efficiency Pillar
- Database Performance Tuning (NIST)
- Redis Best Practices
- PostgreSQL Performance Optimization

## Last Updated

November 2024
