# Database Connection Troubleshooting Guide

## Overview

This guide helps you diagnose and resolve common database connection issues.

**Last Updated**: 2024-11-29

**Version**: 1.0.0

## Quick Diagnosis

Use this flowchart to quickly identify your issue:

```
Can you connect to the database?
├─ YES → Go to "Query Issues" section
└─ NO → Go to "Connection Issues" section

Is the connection slow?
├─ YES → Check "Performance Issues" section
└─ NO → Check "Other Issues" section

Is it a permission issue?
├─ YES → Check "Permission Issues" section
└─ NO → Check "Other Issues" section
```

## Table of Contents

1. [Common Issues](#common-issues)
2. [Error Messages](#error-messages)
3. [Diagnosis Steps](#diagnosis-steps)
4. [Solutions](#solutions)
5. [Prevention](#prevention)
6. [Getting Help](#getting-help)

## Common Issues

### Issue 1: Cannot Connect to Database

**Symptoms**:
- "Connection refused" error
- Application hangs when connecting
- "No route to host" error
- Connection timeout

**Possible Causes**:
- Database server is not running
- Firewall is blocking the connection
- Wrong host or port in connection string
- Network connectivity issue

**Diagnosis Steps**:

1. Check if database server is running
   ```bash
   # For PostgreSQL
   sudo systemctl status postgresql
   
   # For MySQL
   sudo systemctl status mysql
   
   # For MongoDB
   sudo systemctl status mongod
   ```

2. Test network connectivity
   ```bash
   # Test if host is reachable
   ping database.example.com
   
   # Test if port is open
   nc -zv database.example.com 5432
   ```

3. Check connection string
   ```bash
   # Verify connection string format
   echo $DATABASE_URL
   
   # Should be: postgresql://user:password@host:port/database
   ```

**Solutions**:

**Solution A**: Start the database server

If the database server is not running, start it:

```bash
# For PostgreSQL
sudo systemctl start postgresql

# For MySQL
sudo systemctl start mysql

# For MongoDB
sudo systemctl start mongod
```

**Solution B**: Check firewall rules

If firewall is blocking the connection:

```bash
# For Linux (UFW)
sudo ufw allow 5432/tcp

# For Linux (iptables)
sudo iptables -A INPUT -p tcp --dport 5432 -j ACCEPT

# For macOS (check System Preferences > Security & Privacy)
# For Windows (check Windows Defender Firewall)
```

**Solution C**: Verify connection string

Update your connection string with correct credentials:

```bash
# Correct format
DATABASE_URL="postgresql://username:password@localhost:5432/mydb"

# Common mistakes to avoid:
# - Missing protocol (postgresql://)
# - Wrong port (5432 for PostgreSQL, 3306 for MySQL)
# - Special characters in password (must be URL-encoded)
# - Wrong database name
```

**Verification**:

After applying the solution, verify the connection:

```bash
# Test connection with psql
psql -h localhost -U username -d mydb -c "SELECT 1"

# Or with mysql
mysql -h localhost -u username -p mydb -e "SELECT 1"
```

Expected output:

```
 ?column?
----------
        1
(1 row)
```

---

### Issue 2: Slow Database Queries

**Symptoms**:
- Queries take longer than expected
- Application is slow
- High CPU usage on database server
- Timeout errors

**Possible Causes**:
- Missing database indexes
- Inefficient query
- Too many connections
- Insufficient server resources

**Diagnosis Steps**:

1. Check query execution time
   ```bash
   # Enable query logging
   psql -h localhost -U username -d mydb
   
   # In psql:
   \timing on
   SELECT * FROM large_table WHERE id = 1;
   ```

2. Check for missing indexes
   ```sql
   -- Find queries without indexes
   SELECT * FROM pg_stat_statements 
   WHERE query LIKE '%WHERE%' 
   ORDER BY mean_exec_time DESC 
   LIMIT 10;
   ```

3. Check connection count
   ```sql
   -- PostgreSQL
   SELECT count(*) FROM pg_stat_activity;
   
   -- MySQL
   SHOW PROCESSLIST;
   ```

**Solutions**:

**Solution A**: Add missing indexes

Create indexes on frequently queried columns:

```sql
-- Create index on user_id column
CREATE INDEX idx_orders_user_id ON orders(user_id);

-- Create composite index
CREATE INDEX idx_orders_user_date ON orders(user_id, created_at);

-- Verify index was created
\d orders
```

**Verification**:

```bash
# Run the slow query again
psql -h localhost -U username -d mydb
\timing on
SELECT * FROM orders WHERE user_id = 123;
```

---

### Issue 3: Permission Denied Error

**Symptoms**:
- "Permission denied" error
- "Access denied for user" error
- Cannot create tables or insert data
- Cannot drop tables

**Possible Causes**:
- User doesn't have required permissions
- Wrong user credentials
- Database user not created
- Role not granted

**Diagnosis Steps**:

1. Check current user
   ```bash
   # PostgreSQL
   psql -h localhost -U username -d mydb -c "SELECT current_user;"
   
   # MySQL
   mysql -h localhost -u username -p mydb -e "SELECT USER();"
   ```

2. Check user permissions
   ```sql
   -- PostgreSQL
   SELECT grantee, privilege_type 
   FROM information_schema.role_table_grants 
   WHERE table_name='orders';
   
   -- MySQL
   SHOW GRANTS FOR 'username'@'localhost';
   ```

**Solutions**:

**Solution A**: Grant required permissions

Grant the necessary permissions to the user:

```sql
-- PostgreSQL
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO username;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO username;

-- MySQL
GRANT SELECT, INSERT, UPDATE, DELETE ON mydb.* TO 'username'@'localhost';
FLUSH PRIVILEGES;
```

---

## Error Messages

### Error: "FATAL: Ident authentication failed for user"

**What it means**: The database server couldn't verify your identity using ident authentication

**Common causes**:
- Wrong username
- Ident service not running
- pg_hba.conf misconfigured

**How to fix**:

1. Check pg_hba.conf configuration
   ```bash
   sudo cat /etc/postgresql/*/main/pg_hba.conf | grep -v "^#"
   ```

2. Change authentication method to md5 or password
   ```bash
   # Edit pg_hba.conf
   sudo nano /etc/postgresql/*/main/pg_hba.conf
   
   # Change this line:
   # local   all             all                                     ident
   # To:
   # local   all             all                                     md5
   ```

3. Restart PostgreSQL
   ```bash
   sudo systemctl restart postgresql
   ```

**Example**:

```
FATAL: Ident authentication failed for user "postgres"
```

**Solution**:

```bash
# Use password authentication instead
psql -h localhost -U postgres -W mydb
```

---

### Error: "Too many connections"

**What it means**: The database has reached its maximum connection limit

**Common causes**:
- Application not closing connections
- Connection pool misconfigured
- Too many idle connections

**How to fix**:

1. Check current connections
   ```sql
   -- PostgreSQL
   SELECT count(*) FROM pg_stat_activity;
   
   -- MySQL
   SHOW PROCESSLIST;
   ```

2. Kill idle connections
   ```sql
   -- PostgreSQL
   SELECT pg_terminate_backend(pid) 
   FROM pg_stat_activity 
   WHERE state = 'idle' 
   AND query_start < now() - interval '10 minutes';
   ```

3. Increase max connections
   ```bash
   # Edit postgresql.conf
   sudo nano /etc/postgresql/*/main/postgresql.conf
   
   # Change:
   # max_connections = 100
   # To:
   # max_connections = 200
   
   # Restart PostgreSQL
   sudo systemctl restart postgresql
   ```

---

### Error: "Disk space full"

**What it means**: The database server has run out of disk space

**Common causes**:
- Large tables consuming disk space
- Log files not being rotated
- Temporary files not being cleaned up

**How to fix**:

1. Check disk usage
   ```bash
   df -h
   du -sh /var/lib/postgresql/*
   ```

2. Clean up old logs
   ```bash
   sudo rm /var/log/postgresql/postgresql-*.log
   ```

3. Expand disk space
   ```bash
   # Add more disk space to the partition
   # (depends on your infrastructure)
   ```

---

## Diagnosis Steps

### Step 1: Check Logs

Review database logs for error messages:

```bash
# PostgreSQL logs
sudo tail -f /var/log/postgresql/postgresql.log

# MySQL logs
sudo tail -f /var/log/mysql/error.log

# MongoDB logs
sudo tail -f /var/log/mongodb/mongod.log
```

**What to look for**:
- Connection errors
- Authentication failures
- Out of memory errors
- Disk space errors

### Step 2: Verify Configuration

Check database configuration:

```bash
# PostgreSQL
sudo cat /etc/postgresql/*/main/postgresql.conf | grep -v "^#" | grep -v "^$"

# MySQL
sudo cat /etc/mysql/mysql.conf.d/mysqld.cnf | grep -v "^#" | grep -v "^$"
```

**Common configuration issues**:
- Wrong port number
- Bind address not set correctly
- Max connections too low

### Step 3: Check Dependencies

Verify required packages are installed:

```bash
# Check PostgreSQL version
psql --version

# Check MySQL version
mysql --version

# Check MongoDB version
mongod --version
```

**Required versions**:
- PostgreSQL: 12+
- MySQL: 5.7+
- MongoDB: 4.0+

### Step 4: Test Connectivity

Test network connectivity to database:

```bash
# Test DNS resolution
nslookup database.example.com

# Test port connectivity
nc -zv database.example.com 5432

# Test with telnet
telnet database.example.com 5432
```

### Step 5: Review Recent Changes

Check what changed recently:

```bash
# Check recent configuration changes
sudo git log /etc/postgresql/ -p

# Check recent package updates
sudo apt list --upgradable

# Check system logs
sudo journalctl -n 50
```

## Solutions

### Solution 1: Restart Database Service

Restart the database service to clear connections and reset state:

**Steps**:

1. Stop the service
   ```bash
   sudo systemctl stop postgresql
   ```

2. Wait a few seconds
   ```bash
   sleep 5
   ```

3. Start the service
   ```bash
   sudo systemctl start postgresql
   ```

**Verification**:

```bash
sudo systemctl status postgresql
```

**Rollback** (if needed):

```bash
# If service won't start, check logs
sudo journalctl -u postgresql -n 50
```

---

### Solution 2: Update Connection Pool Configuration

Configure connection pooling to prevent connection exhaustion:

**Steps**:

1. Install pgBouncer (for PostgreSQL)
   ```bash
   sudo apt-get install pgbouncer
   ```

2. Configure pgBouncer
   ```bash
   sudo nano /etc/pgbouncer/pgbouncer.ini
   
   # Add:
   # [databases]
   # mydb = host=localhost port=5432 dbname=mydb
   # 
   # [pgbouncer]
   # pool_mode = transaction
   # max_client_conn = 1000
   # default_pool_size = 25
   ```

3. Start pgBouncer
   ```bash
   sudo systemctl start pgbouncer
   ```

**Verification**:

```bash
# Connect through pgBouncer
psql -h localhost -p 6432 -U username -d mydb
```

---

### Solution 3: Optimize Queries

Optimize slow queries using indexes and query rewriting:

**Steps**:

1. Identify slow queries
   ```sql
   -- PostgreSQL
   SELECT query, mean_exec_time 
   FROM pg_stat_statements 
   ORDER BY mean_exec_time DESC 
   LIMIT 10;
   ```

2. Analyze query execution plan
   ```sql
   EXPLAIN ANALYZE 
   SELECT * FROM orders 
   WHERE user_id = 123 
   AND created_at > '2024-01-01';
   ```

3. Add indexes
   ```sql
   CREATE INDEX idx_orders_user_date 
   ON orders(user_id, created_at);
   ```

---

## Prevention

### Best Practices

1. **Use Connection Pooling**

   Implement connection pooling to reuse connections:

   ```python
   from sqlalchemy import create_engine
   
   engine = create_engine(
       'postgresql://user:password@localhost/mydb',
       pool_size=20,
       max_overflow=40,
       pool_pre_ping=True
   )
   ```

2. **Monitor Connection Count**

   Set up alerts for high connection counts:

   ```sql
   -- Create monitoring query
   SELECT count(*) as connection_count 
   FROM pg_stat_activity;
   ```

3. **Regular Maintenance**

   Perform regular database maintenance:

   ```bash
   # Vacuum and analyze (PostgreSQL)
   sudo -u postgres vacuumdb -d mydb -z
   
   # Optimize tables (MySQL)
   mysql -u root -p mydb -e "OPTIMIZE TABLE orders;"
   ```

### Monitoring and Alerts

Set up monitoring to catch issues early:

```python
import psycopg2
import time

def monitor_connections():
    conn = psycopg2.connect("dbname=mydb user=postgres")
    cur = conn.cursor()
    
    while True:
        cur.execute("SELECT count(*) FROM pg_stat_activity")
        count = cur.fetchone()[0]
        
        if count > 80:  # Alert threshold
            print(f"WARNING: {count} connections active")
        
        time.sleep(60)
```

**Recommended alerts**:
- Connection count > 80% of max
- Query execution time > 5 seconds
- Disk usage > 80%

### Regular Maintenance

Perform these tasks regularly:

- Check disk space (daily)
- Review slow query logs (weekly)
- Vacuum and analyze (weekly)
- Backup database (daily)

## Getting Help

### Before Contacting Support

1. **Check this guide** - Your issue might be covered here
2. **Search the FAQ** - Common questions are answered there
3. **Review logs** - Check database logs for clues
4. **Try the solutions** - Follow the diagnosis and solution steps
5. **Search existing issues** - Check if others have reported this

### Contacting Support

If you still need help:

1. **Gather information**:
   - Error message (exact text)
   - Steps to reproduce
   - Your environment (OS, database version, etc.)
   - Relevant logs
   - Connection string (without password)

2. **Create a support ticket**:
   - Go to https://support.example.com
   - Include all gathered information
   - Be as detailed as possible

3. **Provide contact information**:
   - Email: support@example.com
   - Phone: +1-555-0123
   - Chat: https://chat.example.com

### Community Support

Get help from the community:

- **Forum**: https://forum.example.com
- **Slack**: https://slack.example.com
- **Discord**: https://discord.example.com
- **Stack Overflow**: Tag: `postgresql`

### Emergency Support

For critical issues:

- **Hotline**: +1-555-0999
- **Email**: emergency@example.com
- **Status Page**: https://status.example.com

## FAQ

### Q: How do I reset a forgotten database password?

A: Use the `ALTER USER` command:

```sql
ALTER USER username WITH PASSWORD 'newpassword';
```

### Q: How do I backup my database?

A: Use the backup command:

```bash
# PostgreSQL
pg_dump -h localhost -U username mydb > backup.sql

# MySQL
mysqldump -h localhost -u username -p mydb > backup.sql
```

### Q: How do I restore from a backup?

A: Use the restore command:

```bash
# PostgreSQL
psql -h localhost -U username mydb < backup.sql

# MySQL
mysql -h localhost -u username -p mydb < backup.sql
```

## Related Documentation

- [Database Setup Guide](https://docs.example.com/setup)
- [Performance Tuning](https://docs.example.com/performance)
- [Backup and Recovery](https://docs.example.com/backup)
- [Security Guide](https://docs.example.com/security)

## Changelog

### Recent Updates

- **2024-11-29**: Added connection pooling section
- **2024-11-15**: Added performance optimization tips
- **2024-11-01**: Initial version

See [full changelog](https://docs.example.com/changelog) for more details.

---

**Last Updated**: 2024-11-29

**Version**: 1.0.0

**Maintained By**: Database Team

**Next Review**: 2024-12-29
