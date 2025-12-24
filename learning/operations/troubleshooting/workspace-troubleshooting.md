# Workspace Troubleshooting Guide

**Purpose**: Common issues and solutions for workspace development and operations.

**Applies To**: All developers and operators working in the workspace.

---

## Development Environment Issues

### Issue: Dependencies Not Installing

**Symptoms**:
- `npm install` fails
- `pip install` fails
- `cargo build` fails
- Package manager hangs

**Solutions**:

**Node.js**:
```bash
# Clear cache
npm cache clean --force

# Remove lock file and reinstall
rm package-lock.json
npm install

# Use specific registry
npm install --registry https://registry.npmjs.org/

# Check for network issues
npm ping
```

**Python**:
```bash
# Clear pip cache
pip cache purge

# Upgrade pip
pip install --upgrade pip

# Use specific index
pip install -i https://pypi.org/simple/ -r requirements.txt

# Check for network issues
pip index versions package-name
```

**Rust**:
```bash
# Clear cargo cache
cargo clean

# Update index
cargo update

# Check registry
cargo search package-name

# Use offline mode if needed
cargo build --offline
```

### Issue: Port Already in Use

**Symptoms**:
- "Address already in use" error
- Cannot start development server
- Port conflict

**Solutions**:

**Find Process Using Port**:
```bash
# macOS/Linux
lsof -i :3000

# Windows
netstat -ano | findstr :3000
```

**Kill Process**:
```bash
# macOS/Linux
kill -9 <PID>

# Windows
taskkill /PID <PID> /F
```

**Use Different Port**:
```bash
# Node.js
PORT=3001 npm run dev

# Python
python manage.py runserver 8001

# Rust
ROCKET_PORT=8001 cargo run
```

### Issue: Module Not Found

**Symptoms**:
- "Cannot find module" error
- Import errors
- Missing dependencies

**Solutions**:

**TypeScript/Node.js**:
```bash
# Check if module is installed
npm list package-name

# Install missing module
npm install package-name

# Check for typos in import
# import { Component } from 'react' (correct)
# import { component } from 'react' (wrong - case sensitive)

# Check tsconfig.json paths
# Verify baseUrl and paths are correct
```

**Python**:
```bash
# Check if module is installed
pip show package-name

# Install missing module
pip install package-name

# Check PYTHONPATH
echo $PYTHONPATH

# Verify __init__.py files exist in packages
```

**Rust**:
```bash
# Check Cargo.toml
cat Cargo.toml

# Add missing dependency
cargo add package-name

# Check module visibility
# pub mod module_name; (in lib.rs or main.rs)
```

---

## Build and Compilation Issues

### Issue: Build Fails

**Symptoms**:
- Compilation errors
- Build process hangs
- Out of memory during build

**Solutions**:

**TypeScript**:
```bash
# Check for type errors
npx tsc --noEmit

# Clear build cache
rm -rf dist/
npm run build

# Increase Node memory
NODE_OPTIONS=--max-old-space-size=4096 npm run build
```

**Python**:
```bash
# Check for syntax errors
python -m py_compile file.py

# Run linter
pylint file.py

# Check imports
python -c "import module"
```

**Rust**:
```bash
# Check for errors
cargo check

# Clean and rebuild
cargo clean
cargo build

# Increase parallel jobs
cargo build -j 1  # Reduce parallelism if OOM

# Check for circular dependencies
cargo tree
```

### Issue: Type Errors

**Symptoms**:
- Type mismatch errors
- Cannot assign type X to type Y
- Missing type definitions

**Solutions**:

**TypeScript**:
```bash
# Check strict mode
# In tsconfig.json: "strict": true

# Install type definitions
npm install --save-dev @types/package-name

# Check for any types
# Avoid: let x: any = value
# Use: let x: SpecificType = value

# Run type checker
npx tsc --noEmit
```

**Python**:
```bash
# Run mypy
mypy file.py

# Add type hints
def function(x: int) -> str:
    return str(x)

# Check for missing types
mypy --strict file.py
```

**Rust**:
```bash
# Check types
cargo check

# Add type annotations
let x: i32 = 5;

# Check trait bounds
// error: the trait bound `T: Display` is not satisfied
// Solution: add Display bound to generic
```

---

## Runtime Issues

### Issue: Application Crashes

**Symptoms**:
- Segmentation fault
- Panic/exception
- Unexpected exit

**Solutions**:

**Node.js**:
```bash
# Run with verbose logging
DEBUG=* npm start

# Use debugger
node --inspect app.js

# Check for unhandled rejections
process.on('unhandledRejection', (reason, promise) => {
  console.error('Unhandled Rejection:', reason);
});

# Check for uncaught exceptions
process.on('uncaughtException', (error) => {
  console.error('Uncaught Exception:', error);
});
```

**Python**:
```bash
# Run with verbose logging
python -v app.py

# Use debugger
python -m pdb app.py

# Check for exceptions
try:
    # code
except Exception as e:
    logger.error(f"Error: {e}", exc_info=True)
```

**Rust**:
```bash
# Run with backtrace
RUST_BACKTRACE=1 cargo run

# Use debugger
rust-gdb ./target/debug/app

# Check for panics
match result {
    Ok(value) => value,
    Err(e) => panic!("Error: {}", e)
}
```

### Issue: Memory Leak

**Symptoms**:
- Memory usage grows over time
- Application becomes slow
- Eventually crashes

**Solutions**:

**Node.js**:
```bash
# Profile memory
node --inspect app.js
# Open chrome://inspect in Chrome

# Check for circular references
// Ensure objects are garbage collected
obj = null;

# Use memory profiler
npm install --save-dev clinic
clinic doctor -- node app.js
```

**Python**:
```bash
# Profile memory
pip install memory-profiler
python -m memory_profiler app.py

# Check for circular references
import gc
gc.collect()

# Use tracemalloc
import tracemalloc
tracemalloc.start()
```

**Rust**:
```bash
# Profile memory
valgrind ./target/debug/app

# Check for memory leaks
cargo build --release
valgrind --leak-check=full ./target/release/app

# Use flamegraph
cargo install flamegraph
cargo flamegraph
```

### Issue: High CPU Usage

**Symptoms**:
- CPU usage at 100%
- Application unresponsive
- System slow

**Solutions**:

**Identify Hot Spots**:
```bash
# Node.js
node --prof app.js
node --prof-process isolate-*.log > profile.txt

# Python
pip install py-spy
py-spy record -o profile.svg -- python app.py

# Rust
cargo install flamegraph
cargo flamegraph
```

**Optimize Code**:
```typescript
// ❌ Inefficient: O(n²)
for (let i = 0; i < items.length; i++) {
  for (let j = 0; j < items.length; j++) {
    // process
  }
}

// ✅ Efficient: O(n)
const map = new Map();
for (const item of items) {
  map.set(item.id, item);
}
```

---

## Database Issues

### Issue: Database Connection Failed

**Symptoms**:
- "Connection refused" error
- Cannot connect to database
- Timeout errors

**Solutions**:

**Check Database Status**:
```bash
# PostgreSQL
psql -U user -d database -h localhost

# MySQL
mysql -u user -p -h localhost

# MongoDB
mongo mongodb://localhost:27017
```

**Check Connection String**:
```
# Format: protocol://user:password@host:port/database
postgresql://user:password@localhost:5432/mydb
mysql://user:password@localhost:3306/mydb
mongodb://user:password@localhost:27017/mydb
```

**Check Firewall**:
```bash
# Test port connectivity
telnet localhost 5432

# Check firewall rules
sudo ufw status
```

### Issue: Slow Queries

**Symptoms**:
- Queries take too long
- Application hangs on database operations
- High database CPU

**Solutions**:

**Analyze Query Performance**:
```sql
-- PostgreSQL
EXPLAIN ANALYZE SELECT * FROM users WHERE email = 'user@example.com';

-- MySQL
EXPLAIN SELECT * FROM users WHERE email = 'user@example.com';
```

**Add Indexes**:
```sql
-- Create index on frequently queried column
CREATE INDEX idx_users_email ON users(email);

-- Create composite index
CREATE INDEX idx_orders_user_created ON orders(user_id, created_at);
```

**Optimize Query**:
```sql
-- ❌ Inefficient: N+1 queries
SELECT * FROM users;
-- Then for each user:
SELECT * FROM orders WHERE user_id = ?;

-- ✅ Efficient: Single query with JOIN
SELECT u.*, o.* FROM users u
LEFT JOIN orders o ON u.id = o.user_id;
```

### Issue: Database Locked

**Symptoms**:
- "Database is locked" error
- Cannot write to database
- Transactions hang

**Solutions**:

**Check Active Connections**:
```sql
-- PostgreSQL
SELECT * FROM pg_stat_activity;

-- MySQL
SHOW PROCESSLIST;

-- SQLite
PRAGMA database_list;
```

**Kill Long-Running Query**:
```sql
-- PostgreSQL
SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE query LIKE '%slow_query%';

-- MySQL
KILL QUERY process_id;
```

**Increase Lock Timeout**:
```sql
-- PostgreSQL
SET lock_timeout = '10s';

-- MySQL
SET innodb_lock_wait_timeout = 50;
```

---

## API and Network Issues

### Issue: API Request Fails

**Symptoms**:
- HTTP error responses
- Connection timeout
- Invalid response

**Solutions**:

**Check API Endpoint**:
```bash
# Test endpoint
curl -X GET http://localhost:3000/api/users

# Check response headers
curl -i http://localhost:3000/api/users

# Check with verbose output
curl -v http://localhost:3000/api/users
```

**Check Request Format**:
```bash
# POST with JSON
curl -X POST http://localhost:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"name":"John"}'

# Check authentication
curl -H "Authorization: Bearer token" http://localhost:3000/api/users
```

**Check CORS Issues**:
```typescript
// Add CORS headers
app.use((req, res, next) => {
  res.header('Access-Control-Allow-Origin', '*');
  res.header('Access-Control-Allow-Methods', 'GET, POST, PUT, DELETE');
  res.header('Access-Control-Allow-Headers', 'Content-Type, Authorization');
  next();
});
```

### Issue: Timeout Errors

**Symptoms**:
- Request timeout
- Connection hangs
- No response from server

**Solutions**:

**Increase Timeout**:
```typescript
// Node.js
const timeout = 30000; // 30 seconds
http.get(url, { timeout }, callback);

// Python
import requests
requests.get(url, timeout=30)

// Rust
let client = reqwest::Client::builder()
    .timeout(Duration::from_secs(30))
    .build()?;
```

**Check Server Status**:
```bash
# Check if server is running
curl -i http://localhost:3000/health

# Check server logs
tail -f logs/app.log

# Check system resources
top
```

---

## Testing Issues

### Issue: Tests Fail

**Symptoms**:
- Test failures
- Assertion errors
- Timeout in tests

**Solutions**:

**Run Tests with Verbose Output**:
```bash
# Node.js
npm test -- --verbose

# Python
pytest -v

# Rust
cargo test -- --nocapture
```

**Debug Specific Test**:
```bash
# Node.js
npm test -- --testNamePattern="specific test"

# Python
pytest -k "specific_test" -v

# Rust
cargo test specific_test -- --nocapture
```

**Increase Test Timeout**:
```typescript
// Jest
jest.setTimeout(10000);

// Mocha
this.timeout(10000);
```

### Issue: Flaky Tests

**Symptoms**:
- Tests pass sometimes, fail other times
- Race conditions
- Timing-dependent failures

**Solutions**:

**Add Proper Waits**:
```typescript
// ❌ Flaky: No wait
const element = document.querySelector('.result');
expect(element).toBeDefined();

// ✅ Stable: Wait for element
await waitFor(() => {
  const element = document.querySelector('.result');
  expect(element).toBeDefined();
});
```

**Mock Time-Dependent Code**:
```typescript
// ❌ Flaky: Real timers
setTimeout(() => {
  // code
}, 1000);

// ✅ Stable: Fake timers
jest.useFakeTimers();
jest.advanceTimersByTime(1000);
```

**Isolate Tests**:
```typescript
// ❌ Flaky: Shared state
let counter = 0;
test('test 1', () => {
  counter++;
  expect(counter).toBe(1);
});

// ✅ Stable: Isolated state
test('test 1', () => {
  let counter = 0;
  counter++;
  expect(counter).toBe(1);
});
```

---

## Deployment Issues

### Issue: Deployment Fails

**Symptoms**:
- Deployment script fails
- Application won't start
- Health checks fail

**Solutions**:

**Check Deployment Logs**:
```bash
# View deployment logs
kubectl logs deployment/app

# View pod events
kubectl describe pod pod-name

# Check application logs
docker logs container-id
```

**Verify Configuration**:
```bash
# Check environment variables
env | grep APP_

# Check configuration files
cat config/production.yml

# Verify secrets
kubectl get secrets
```

**Rollback Deployment**:
```bash
# Kubernetes
kubectl rollout undo deployment/app

# Docker
docker run image:previous-tag

# Manual rollback
git revert commit-hash
```

### Issue: Application Won't Start

**Symptoms**:
- Container exits immediately
- Application crashes on startup
- Health checks fail

**Solutions**:

**Check Startup Logs**:
```bash
# Docker
docker logs container-id

# Kubernetes
kubectl logs pod-name

# Direct execution
./app 2>&1 | head -50
```

**Verify Dependencies**:
```bash
# Check database connection
psql -U user -d database -h host

# Check external services
curl http://external-service/health

# Check file permissions
ls -la /app/config/
```

**Test Locally**:
```bash
# Build locally
docker build -t app:test .

# Run locally
docker run -it app:test

# Check for errors
docker run app:test 2>&1
```

---

## Performance Issues

### Issue: Application Slow

**Symptoms**:
- Slow response times
- High latency
- Poor user experience

**Solutions**:

**Profile Application**:
```bash
# Node.js
node --prof app.js
node --prof-process isolate-*.log > profile.txt

# Python
pip install py-spy
py-spy record -o profile.svg -- python app.py

# Rust
cargo install flamegraph
cargo flamegraph
```

**Optimize Code**:
- Use caching
- Optimize database queries
- Reduce network calls
- Minimize computations

**Scale Application**:
- Add more instances
- Use load balancing
- Implement caching layer
- Use CDN for static assets

---

## Monitoring and Alerting

### Issue: No Visibility into Issues

**Solutions**:

**Set Up Monitoring**:
```bash
# Prometheus + Grafana
docker run -d -p 9090:9090 prom/prometheus

# ELK Stack
docker-compose up -d elasticsearch kibana logstash

# Datadog
pip install datadog
```

**Configure Alerts**:
```yaml
# Prometheus alert rules
groups:
  - name: app
    rules:
      - alert: HighErrorRate
        expr: rate(errors_total[5m]) > 0.05
        for: 5m
        annotations:
          summary: "High error rate detected"
```

---

## Getting Help

### Resources

1. **Check Documentation**: Review relevant steering documents
2. **Search Issues**: Check GitHub issues or internal issue tracker
3. **Ask Team**: Reach out to team members or Slack channel
4. **Escalate**: Contact team lead or architecture team

### Reporting Issues

**Include**:
- Error message (full stack trace)
- Steps to reproduce
- Environment (OS, versions, etc.)
- Expected vs actual behavior
- Relevant logs

---

## Related Documents

- [Workspace Governance](./workspace-governance.md) - Governance procedures
- [Quality Standards](../../.ai/control-sack/quality-standards.md) - Quality requirements and testing approaches
- [Observability Standards](../../.ai/control-sack/observability.md) - Monitoring guidance
- [Security Compliance](../../.ai/control-sack/security-compliance.md) - Security requirements
