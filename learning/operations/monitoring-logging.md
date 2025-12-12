# Monitoring and Logging Guide

## Overview

This guide covers observability setup including structured logging, log aggregation, metrics collection, distributed tracing, error tracking, and alerting strategies across different technologies.

## Table of Contents

- [Structured Logging](#structured-logging)
- [Log Aggregation](#log-aggregation)
- [Metrics Collection](#metrics-collection)
- [Distributed Tracing](#distributed-tracing)
- [Error Tracking](#error-tracking)
- [Performance Monitoring](#performance-monitoring)
- [Alerting](#alerting)
- [Best Practices](#best-practices)

## Structured Logging

### Principles

1. **Use JSON format** - Machine-readable, easy to parse
2. **Include correlation IDs** - Track requests across services
3. **Use consistent log levels** - DEBUG, INFO, WARN, ERROR, FATAL
4. **Add context** - User ID, request ID, service name
5. **Avoid sensitive data** - No passwords, tokens, PII

### Node.js / TypeScript - Winston

**Setup:**

```typescript
// logger.ts
import winston from 'winston';

const logger = winston.createLogger({
  level: process.env.LOG_LEVEL || 'info',
  format: winston.format.combine(
    winston.format.timestamp(),
    winston.format.errors({ stack: true }),
    winston.format.json()
  ),
  defaultMeta: {
    service: 'my-service',
    environment: process.env.NODE_ENV,
  },
  transports: [
    new winston.transports.Console({
      format: winston.format.combine(
        winston.format.colorize(),
        winston.format.simple()
      ),
    }),
    new winston.transports.File({
      filename: 'logs/error.log',
      level: 'error',
    }),
    new winston.transports.File({
      filename: 'logs/combined.log',
    }),
  ],
});

export default logger;
```

**Usage:**

```typescript
import logger from './logger';

// Basic logging
logger.info('User logged in', { userId: '123', email: 'user@example.com' });
logger.error('Database connection failed', { error: err.message });

// With correlation ID middleware
app.use((req, res, next) => {
  req.correlationId = req.headers['x-correlation-id'] || uuidv4();
  res.setHeader('x-correlation-id', req.correlationId);
  
  logger.info('Incoming request', {
    correlationId: req.correlationId,
    method: req.method,
    path: req.path,
    ip: req.ip,
  });
  
  next();
});

// In route handlers
app.get('/users/:id', async (req, res) => {
  logger.info('Fetching user', {
    correlationId: req.correlationId,
    userId: req.params.id,
  });
  
  try {
    const user = await userService.findById(req.params.id);
    res.json(user);
  } catch (error) {
    logger.error('Failed to fetch user', {
      correlationId: req.correlationId,
      userId: req.params.id,
      error: error.message,
      stack: error.stack,
    });
    res.status(500).json({ error: 'Internal server error' });
  }
});
```

### Python - structlog

**Setup:**

```python
# logger.py
import structlog
import logging
import sys

def configure_logging():
    structlog.configure(
        processors=[
            structlog.contextvars.merge_contextvars,
            structlog.processors.add_log_level,
            structlog.processors.StackInfoRenderer(),
            structlog.dev.set_exc_info,
            structlog.processors.TimeStamper(fmt="iso"),
            structlog.processors.JSONRenderer()
        ],
        wrapper_class=structlog.make_filtering_bound_logger(logging.INFO),
        context_class=dict,
        logger_factory=structlog.PrintLoggerFactory(file=sys.stdout),
        cache_logger_on_first_use=False,
    )

configure_logging()
logger = structlog.get_logger()
```

**Usage:**

```python
from logger import logger
import uuid

# Basic logging
logger.info("user_logged_in", user_id="123", email="user@example.com")
logger.error("database_connection_failed", error=str(err))

# With correlation ID middleware (Flask)
from flask import Flask, request, g

app = Flask(__name__)

@app.before_request
def add_correlation_id():
    g.correlation_id = request.headers.get('X-Correlation-ID', str(uuid.uuid4()))
    logger.bind(correlation_id=g.correlation_id)

@app.after_request
def add_correlation_header(response):
    response.headers['X-Correlation-ID'] = g.correlation_id
    return response

# In route handlers
@app.route('/users/<user_id>')
def get_user(user_id):
    logger.info("fetching_user", user_id=user_id)
    
    try:
        user = user_service.find_by_id(user_id)
        return jsonify(user)
    except Exception as e:
        logger.error("failed_to_fetch_user", user_id=user_id, error=str(e), exc_info=True)
        return jsonify({"error": "Internal server error"}), 500
```

### Rust - tracing

**Setup:**

```rust
// main.rs
use tracing::{info, error, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();
}

fn main() {
    init_tracing();
    
    info!(service = "my-service", "Application started");
}
```

**Usage:**

```rust
use tracing::{info, error, instrument};
use uuid::Uuid;

#[instrument(skip(db))]
async fn get_user(db: &Database, user_id: i64, correlation_id: Uuid) -> Result<User, Error> {
    info!(user_id, %correlation_id, "Fetching user");
    
    match db.find_user(user_id).await {
        Ok(user) => {
            info!(user_id, %correlation_id, "User found");
            Ok(user)
        }
        Err(e) => {
            error!(user_id, %correlation_id, error = %e, "Failed to fetch user");
            Err(e)
        }
    }
}

// Middleware for correlation ID (Axum)
use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};

async fn correlation_id_middleware(
    mut request: Request,
    next: Next,
) -> Response {
    let correlation_id = request
        .headers()
        .get("x-correlation-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| Uuid::parse_str(v).ok())
        .unwrap_or_else(Uuid::new_v4);
    
    request.extensions_mut().insert(correlation_id);
    
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        "x-correlation-id",
        correlation_id.to_string().parse().unwrap(),
    );
    
    response
}
```

### Go - zap

**Setup:**

```go
// logger.go
package logger

import (
    "go.uber.org/zap"
    "go.uber.org/zap/zapcore"
)

var Logger *zap.Logger

func Init() {
    config := zap.NewProductionConfig()
    config.EncoderConfig.TimeKey = "timestamp"
    config.EncoderConfig.EncodeTime = zapcore.ISO8601TimeEncoder
    
    var err error
    Logger, err = config.Build()
    if err != nil {
        panic(err)
    }
}

func Sync() {
    Logger.Sync()
}
```

**Usage:**

```go
package main

import (
    "github.com/google/uuid"
    "go.uber.org/zap"
    "myapp/logger"
)

func main() {
    logger.Init()
    defer logger.Sync()
    
    logger.Logger.Info("Application started",
        zap.String("service", "my-service"),
        zap.String("environment", "production"),
    )
}

// Middleware for correlation ID (Gin)
func CorrelationIDMiddleware() gin.HandlerFunc {
    return func(c *gin.Context) {
        correlationID := c.GetHeader("X-Correlation-ID")
        if correlationID == "" {
            correlationID = uuid.New().String()
        }
        
        c.Set("correlation_id", correlationID)
        c.Header("X-Correlation-ID", correlationID)
        
        logger.Logger.Info("Incoming request",
            zap.String("correlation_id", correlationID),
            zap.String("method", c.Request.Method),
            zap.String("path", c.Request.URL.Path),
            zap.String("ip", c.ClientIP()),
        )
        
        c.Next()
    }
}

// In handlers
func GetUser(c *gin.Context) {
    correlationID := c.GetString("correlation_id")
    userID := c.Param("id")
    
    logger.Logger.Info("Fetching user",
        zap.String("correlation_id", correlationID),
        zap.String("user_id", userID),
    )
    
    user, err := userService.FindByID(userID)
    if err != nil {
        logger.Logger.Error("Failed to fetch user",
            zap.String("correlation_id", correlationID),
            zap.String("user_id", userID),
            zap.Error(err),
        )
        c.JSON(500, gin.H{"error": "Internal server error"})
        return
    }
    
    c.JSON(200, user)
}
```

### Java/Kotlin - Logback with SLF4J

**Configuration (logback.xml):**

```xml
<configuration>
    <appender name="CONSOLE" class="ch.qos.logback.core.ConsoleAppender">
        <encoder class="net.logstash.logback.encoder.LogstashEncoder">
            <customFields>{"service":"my-service"}</customFields>
        </encoder>
    </appender>
    
    <appender name="FILE" class="ch.qos.logback.core.rolling.RollingFileAppender">
        <file>logs/application.log</file>
        <encoder class="net.logstash.logback.encoder.LogstashEncoder"/>
        <rollingPolicy class="ch.qos.logback.core.rolling.TimeBasedRollingPolicy">
            <fileNamePattern>logs/application-%d{yyyy-MM-dd}.log</fileNamePattern>
            <maxHistory>30</maxHistory>
        </rollingPolicy>
    </appender>
    
    <root level="INFO">
        <appender-ref ref="CONSOLE"/>
        <appender-ref ref="FILE"/>
    </root>
</configuration>
```

**Usage (Kotlin):**

```kotlin
import org.slf4j.LoggerFactory
import org.slf4j.MDC
import java.util.UUID

class UserController {
    private val logger = LoggerFactory.getLogger(UserController::class.java)
    
    fun getUser(userId: String, correlationId: String?): User {
        val corrId = correlationId ?: UUID.randomUUID().toString()
        MDC.put("correlation_id", corrId)
        
        try {
            logger.info("Fetching user", 
                kv("user_id", userId),
                kv("correlation_id", corrId)
            )
            
            val user = userService.findById(userId)
            return user
        } catch (e: Exception) {
            logger.error("Failed to fetch user",
                kv("user_id", userId),
                kv("correlation_id", corrId),
                kv("error", e.message),
                e
            )
            throw e
        } finally {
            MDC.clear()
        }
    }
}

// Extension function for structured logging
fun kv(key: String, value: Any?) = 
    net.logstash.logback.argument.StructuredArguments.keyValue(key, value)
```

### PHP - Monolog

**Setup:**

```php
<?php
// logger.php
use Monolog\Logger;
use Monolog\Handler\StreamHandler;
use Monolog\Formatter\JsonFormatter;

function createLogger(): Logger {
    $logger = new Logger('my-service');
    
    $streamHandler = new StreamHandler('php://stdout', Logger::INFO);
    $streamHandler->setFormatter(new JsonFormatter());
    $logger->pushHandler($streamHandler);
    
    $fileHandler = new StreamHandler('logs/application.log', Logger::INFO);
    $fileHandler->setFormatter(new JsonFormatter());
    $logger->pushHandler($fileHandler);
    
    return $logger;
}

$logger = createLogger();
```

**Usage:**

```php
<?php
use Ramsey\Uuid\Uuid;

// Middleware for correlation ID (Symfony)
class CorrelationIdMiddleware {
    public function __invoke(Request $request, callable $next) {
        $correlationId = $request->headers->get('X-Correlation-ID') 
            ?? Uuid::uuid4()->toString();
        
        $request->attributes->set('correlation_id', $correlationId);
        
        $response = $next($request);
        $response->headers->set('X-Correlation-ID', $correlationId);
        
        return $response;
    }
}

// In controllers
class UserController {
    private Logger $logger;
    
    public function getUser(string $userId, Request $request): JsonResponse {
        $correlationId = $request->attributes->get('correlation_id');
        
        $this->logger->info('Fetching user', [
            'correlation_id' => $correlationId,
            'user_id' => $userId,
        ]);
        
        try {
            $user = $this->userService->findById($userId);
            return new JsonResponse($user);
        } catch (\Exception $e) {
            $this->logger->error('Failed to fetch user', [
                'correlation_id' => $correlationId,
                'user_id' => $userId,
                'error' => $e->getMessage(),
                'trace' => $e->getTraceAsString(),
            ]);
            
            return new JsonResponse(['error' => 'Internal server error'], 500);
        }
    }
}
```

## Log Aggregation

### ELK Stack (Elasticsearch, Logstash, Kibana)

**Docker Compose Setup:**

```yaml
version: '3.8'

services:
  elasticsearch:
    image: docker.elastic.co/elasticsearch/elasticsearch:8.11.0
    environment:
      - discovery.type=single-node
      - "ES_JAVA_OPTS=-Xms512m -Xmx512m"
      - xpack.security.enabled=false
    ports:
      - "9200:9200"
    volumes:
      - elasticsearch-data:/usr/share/elasticsearch/data
  
  logstash:
    image: docker.elastic.co/logstash/logstash:8.11.0
    ports:
      - "5000:5000"
      - "9600:9600"
    volumes:
      - ./logstash/pipeline:/usr/share/logstash/pipeline
    depends_on:
      - elasticsearch
  
  kibana:
    image: docker.elastic.co/kibana/kibana:8.11.0
    ports:
      - "5601:5601"
    environment:
      - ELASTICSEARCH_HOSTS=http://elasticsearch:9200
    depends_on:
      - elasticsearch

volumes:
  elasticsearch-data:
```

**Logstash Configuration:**

```ruby
# logstash/pipeline/logstash.conf
input {
  tcp {
    port => 5000
    codec => json
  }
  
  file {
    path => "/var/log/app/*.log"
    codec => json
    start_position => "beginning"
  }
}

filter {
  # Parse timestamp
  date {
    match => [ "timestamp", "ISO8601" ]
    target => "@timestamp"
  }
  
  # Add tags based on log level
  if [level] == "ERROR" or [level] == "FATAL" {
    mutate {
      add_tag => [ "error" ]
    }
  }
}

output {
  elasticsearch {
    hosts => ["elasticsearch:9200"]
    index => "logs-%{+YYYY.MM.dd}"
  }
  
  stdout {
    codec => rubydebug
  }
}
```

**Shipping Logs to Logstash (Node.js):**

```typescript
import winston from 'winston';
import 'winston-logstash';

const logger = winston.createLogger({
  transports: [
    new winston.transports.Logstash({
      port: 5000,
      host: 'logstash.example.com',
      node_name: 'my-service',
    }),
  ],
});
```

### Grafana Loki

**Docker Compose Setup:**

```yaml
version: '3.8'

services:
  loki:
    image: grafana/loki:2.9.0
    ports:
      - "3100:3100"
    command: -config.file=/etc/loki/local-config.yaml
    volumes:
      - ./loki-config.yaml:/etc/loki/local-config.yaml
      - loki-data:/loki
  
  promtail:
    image: grafana/promtail:2.9.0
    volumes:
      - /var/log:/var/log
      - ./promtail-config.yaml:/etc/promtail/config.yaml
    command: -config.file=/etc/promtail/config.yaml
    depends_on:
      - loki
  
  grafana:
    image: grafana/grafana:10.2.0
    ports:
      - "3000:3000"
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
    volumes:
      - grafana-data:/var/lib/grafana
    depends_on:
      - loki

volumes:
  loki-data:
  grafana-data:
```

**Promtail Configuration:**

```yaml
# promtail-config.yaml
server:
  http_listen_port: 9080
  grpc_listen_port: 0

positions:
  filename: /tmp/positions.yaml

clients:
  - url: http://loki:3100/loki/api/v1/push

scrape_configs:
  - job_name: system
    static_configs:
      - targets:
          - localhost
        labels:
          job: varlogs
          __path__: /var/log/app/*.log
    
    pipeline_stages:
      - json:
          expressions:
            level: level
            message: message
            correlation_id: correlation_id
      
      - labels:
          level:
          correlation_id:
```

### AWS CloudWatch Logs

**Node.js Integration:**

```typescript
import winston from 'winston';
import WinstonCloudWatch from 'winston-cloudwatch';

const logger = winston.createLogger({
  transports: [
    new WinstonCloudWatch({
      logGroupName: '/aws/app/my-service',
      logStreamName: `${process.env.NODE_ENV}-${new Date().toISOString().split('T')[0]}`,
      awsRegion: 'us-east-1',
      jsonMessage: true,
    }),
  ],
});
```

**Python Integration:**

```python
import watchtower
import logging

logger = logging.getLogger(__name__)
logger.addHandler(watchtower.CloudWatchLogHandler(
    log_group='/aws/app/my-service',
    stream_name=f"{os.environ['ENV']}-{datetime.now().strftime('%Y-%m-%d')}",
    use_queues=True
))
```

## Metrics Collection

### Prometheus with Grafana

**Docker Compose Setup:**

```yaml
version: '3.8'

services:
  prometheus:
    image: prom/prometheus:v2.48.0
    ports:
      - "9090:9090"
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml
      - prometheus-data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'
  
  grafana:
    image: grafana/grafana:10.2.0
    ports:
      - "3000:3000"
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=admin
    volumes:
      - grafana-data:/var/lib/grafana
      - ./grafana/provisioning:/etc/grafana/provisioning
    depends_on:
      - prometheus

volumes:
  prometheus-data:
  grafana-data:
```

**Prometheus Configuration:**

```yaml
# prometheus.yml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

scrape_configs:
  - job_name: 'my-service'
    static_configs:
      - targets: ['app:3000']
    
  - job_name: 'node-exporter'
    static_configs:
      - targets: ['node-exporter:9100']
```

**Node.js Metrics (prom-client):**

```typescript
import express from 'express';
import promClient from 'prom-client';

const app = express();

// Create a Registry
const register = new promClient.Registry();

// Add default metrics
promClient.collectDefaultMetrics({ register });

// Custom metrics
const httpRequestDuration = new promClient.Histogram({
  name: 'http_request_duration_seconds',
  help: 'Duration of HTTP requests in seconds',
  labelNames: ['method', 'route', 'status_code'],
  buckets: [0.1, 0.5, 1, 2, 5],
});

const httpRequestTotal = new promClient.Counter({
  name: 'http_requests_total',
  help: 'Total number of HTTP requests',
  labelNames: ['method', 'route', 'status_code'],
});

const activeConnections = new promClient.Gauge({
  name: 'active_connections',
  help: 'Number of active connections',
});

register.registerMetric(httpRequestDuration);
register.registerMetric(httpRequestTotal);
register.registerMetric(activeConnections);

// Metrics middleware
app.use((req, res, next) => {
  const start = Date.now();
  
  res.on('finish', () => {
    const duration = (Date.now() - start) / 1000;
    const route = req.route?.path || req.path;
    
    httpRequestDuration.observe(
      { method: req.method, route, status_code: res.statusCode },
      duration
    );
    
    httpRequestTotal.inc({
      method: req.method,
      route,
      status_code: res.statusCode,
    });
  });
  
  next();
});

// Metrics endpoint
app.get('/metrics', async (req, res) => {
  res.set('Content-Type', register.contentType);
  res.end(await register.metrics());
});
```

**Python Metrics (prometheus-client):**

```python
from prometheus_client import Counter, Histogram, Gauge, generate_latest, REGISTRY
from flask import Flask, Response
import time

app = Flask(__name__)

# Metrics
http_requests_total = Counter(
    'http_requests_total',
    'Total HTTP requests',
    ['method', 'endpoint', 'status']
)

http_request_duration_seconds = Histogram(
    'http_request_duration_seconds',
    'HTTP request duration',
    ['method', 'endpoint']
)

active_connections = Gauge(
    'active_connections',
    'Number of active connections'
)

# Middleware
@app.before_request
def before_request():
    request.start_time = time.time()
    active_connections.inc()

@app.after_request
def after_request(response):
    duration = time.time() - request.start_time
    
    http_request_duration_seconds.labels(
        method=request.method,
        endpoint=request.endpoint or 'unknown'
    ).observe(duration)
    
    http_requests_total.labels(
        method=request.method,
        endpoint=request.endpoint or 'unknown',
        status=response.status_code
    ).inc()
    
    active_connections.dec()
    
    return response

# Metrics endpoint
@app.route('/metrics')
def metrics():
    return Response(generate_latest(REGISTRY), mimetype='text/plain')
```

**Rust Metrics (prometheus crate):**

```rust
use prometheus::{Encoder, TextEncoder, Counter, Histogram, Gauge, Registry};
use axum::{routing::get, Router, response::IntoResponse};
use std::sync::Arc;

#[derive(Clone)]
struct Metrics {
    http_requests_total: Counter,
    http_request_duration: Histogram,
    active_connections: Gauge,
}

impl Metrics {
    fn new(registry: &Registry) -> Self {
        let http_requests_total = Counter::new(
            "http_requests_total",
            "Total HTTP requests"
        ).unwrap();
        
        let http_request_duration = Histogram::new(
            "http_request_duration_seconds",
            "HTTP request duration"
        ).unwrap();
        
        let active_connections = Gauge::new(
            "active_connections",
            "Active connections"
        ).unwrap();
        
        registry.register(Box::new(http_requests_total.clone())).unwrap();
        registry.register(Box::new(http_request_duration.clone())).unwrap();
        registry.register(Box::new(active_connections.clone())).unwrap();
        
        Self {
            http_requests_total,
            http_request_duration,
            active_connections,
        }
    }
}

async fn metrics_handler(registry: Arc<Registry>) -> impl IntoResponse {
    let encoder = TextEncoder::new();
    let metric_families = registry.gather();
    let mut buffer = vec![];
    encoder.encode(&metric_families, &mut buffer).unwrap();
    
    (
        [(axum::http::header::CONTENT_TYPE, encoder.format_type())],
        buffer
    )
}
```

### StatsD

**Node.js Integration:**

```typescript
import StatsD from 'node-statsd';

const statsd = new StatsD({
  host: 'statsd.example.com',
  port: 8125,
  prefix: 'myapp.',
});

// Increment counter
statsd.increment('api.requests');

// Timing
const start = Date.now();
// ... do work ...
statsd.timing('api.response_time', Date.now() - start);

// Gauge
statsd.gauge('users.active', activeUserCount);
```

### AWS CloudWatch Metrics

**Node.js Integration:**

```typescript
import { CloudWatchClient, PutMetricDataCommand } from '@aws-sdk/client-cloudwatch';

const cloudwatch = new CloudWatchClient({ region: 'us-east-1' });

async function publishMetric(metricName: string, value: number) {
  const command = new PutMetricDataCommand({
    Namespace: 'MyApp',
    MetricData: [
      {
        MetricName: metricName,
        Value: value,
        Unit: 'Count',
        Timestamp: new Date(),
      },
    ],
  });
  
  await cloudwatch.send(command);
}

// Usage
await publishMetric('APIRequests', 1);
```

## Distributed Tracing

### OpenTelemetry

**Node.js Setup:**

```typescript
import { NodeSDK } from '@opentelemetry/sdk-node';
import { getNodeAutoInstrumentations } from '@opentelemetry/auto-instrumentations-node';
import { JaegerExporter } from '@opentelemetry/exporter-jaeger';
import { Resource } from '@opentelemetry/resources';
import { SemanticResourceAttributes } from '@opentelemetry/semantic-conventions';

const sdk = new NodeSDK({
  resource: new Resource({
    [SemanticResourceAttributes.SERVICE_NAME]: 'my-service',
  }),
  traceExporter: new JaegerExporter({
    endpoint: 'http://jaeger:14268/api/traces',
  }),
  instrumentations: [getNodeAutoInstrumentations()],
});

sdk.start();

// Graceful shutdown
process.on('SIGTERM', () => {
  sdk.shutdown()
    .then(() => console.log('Tracing terminated'))
    .catch((error) => console.log('Error terminating tracing', error))
    .finally(() => process.exit(0));
});
```

**Custom Spans:**

```typescript
import { trace } from '@opentelemetry/api';

const tracer = trace.getTracer('my-service');

async function processOrder(orderId: string) {
  const span = tracer.startSpan('process_order');
  span.setAttribute('order.id', orderId);
  
  try {
    // Do work
    const order = await fetchOrder(orderId);
    span.setAttribute('order.total', order.total);
    
    await validateOrder(order);
    await chargeCustomer(order);
    await shipOrder(order);
    
    span.setStatus({ code: SpanStatusCode.OK });
  } catch (error) {
    span.setStatus({
      code: SpanStatusCode.ERROR,
      message: error.message,
    });
    span.recordException(error);
    throw error;
  } finally {
    span.end();
  }
}
```

### Jaeger

**Docker Compose Setup:**

```yaml
version: '3.8'

services:
  jaeger:
    image: jaegertracing/all-in-one:1.51
    ports:
      - "5775:5775/udp"
      - "6831:6831/udp"
      - "6832:6832/udp"
      - "5778:5778"
      - "16686:16686"  # UI
      - "14268:14268"  # Collector
      - "14250:14250"
      - "9411:9411"
    environment:
      - COLLECTOR_ZIPKIN_HOST_PORT=:9411
```

### Zipkin

**Docker Compose Setup:**

```yaml
version: '3.8'

services:
  zipkin:
    image: openzipkin/zipkin:2.24
    ports:
      - "9411:9411"
```

## Error Tracking

### Sentry

**Node.js Integration:**

```typescript
import * as Sentry from '@sentry/node';
import * as Tracing from '@sentry/tracing';
import express from 'express';

const app = express();

Sentry.init({
  dsn: process.env.SENTRY_DSN,
  environment: process.env.NODE_ENV,
  tracesSampleRate: 1.0,
  integrations: [
    new Sentry.Integrations.Http({ tracing: true }),
    new Tracing.Integrations.Express({ app }),
  ],
});

// Request handler must be first
app.use(Sentry.Handlers.requestHandler());
app.use(Sentry.Handlers.tracingHandler());

// Your routes here
app.get('/users/:id', async (req, res) => {
  try {
    const user = await userService.findById(req.params.id);
    res.json(user);
  } catch (error) {
    Sentry.captureException(error, {
      tags: {
        endpoint: '/users/:id',
      },
      extra: {
        userId: req.params.id,
      },
    });
    res.status(500).json({ error: 'Internal server error' });
  }
});

// Error handler must be last
app.use(Sentry.Handlers.errorHandler());
```

**Python Integration:**

```python
import sentry_sdk
from sentry_sdk.integrations.flask import FlaskIntegration

sentry_sdk.init(
    dsn=os.environ['SENTRY_DSN'],
    environment=os.environ['ENV'],
    traces_sample_rate=1.0,
    integrations=[FlaskIntegration()],
)

# Errors are automatically captured
# Manual capture:
try:
    user = user_service.find_by_id(user_id)
except Exception as e:
    sentry_sdk.capture_exception(e)
    sentry_sdk.set_context("user", {"id": user_id})
    raise
```

**Rust Integration:**

```rust
use sentry::{ClientOptions, IntoDsn};

fn main() {
    let _guard = sentry::init((
        std::env::var("SENTRY_DSN").unwrap().into_dsn().unwrap(),
        ClientOptions {
            release: sentry::release_name!(),
            environment: Some(std::env::var("ENV").unwrap().into()),
            ..Default::default()
        },
    ));
    
    // Errors are automatically captured with panic handler
    // Manual capture:
    sentry::capture_message("Something went wrong", sentry::Level::Error);
}
```

### Rollbar

**Node.js Integration:**

```typescript
import Rollbar from 'rollbar';

const rollbar = new Rollbar({
  accessToken: process.env.ROLLBAR_ACCESS_TOKEN,
  environment: process.env.NODE_ENV,
  captureUncaught: true,
  captureUnhandledRejections: true,
});

// Use as Express middleware
app.use(rollbar.errorHandler());

// Manual error reporting
try {
  // code
} catch (error) {
  rollbar.error(error, { userId: '123' });
}
```

### Bugsnag

**Node.js Integration:**

```typescript
import Bugsnag from '@bugsnag/js';
import BugsnagPluginExpress from '@bugsnag/plugin-express';

Bugsnag.start({
  apiKey: process.env.BUGSNAG_API_KEY,
  plugins: [BugsnagPluginExpress],
  releaseStage: process.env.NODE_ENV,
});

const middleware = Bugsnag.getPlugin('express');

app.use(middleware.requestHandler);

// Your routes

app.use(middleware.errorHandler);
```

## Performance Monitoring

### New Relic

**Node.js Integration:**

```javascript
// newrelic.js (must be first require)
'use strict';

exports.config = {
  app_name: ['My Application'],
  license_key: process.env.NEW_RELIC_LICENSE_KEY,
  logging: {
    level: 'info',
  },
  distributed_tracing: {
    enabled: true,
  },
};

// In your main file
require('newrelic');
// ... rest of your application
```

### Datadog APM

**Node.js Integration:**

```typescript
// tracer.ts
import tracer from 'dd-trace';

tracer.init({
  service: 'my-service',
  env: process.env.NODE_ENV,
  version: process.env.APP_VERSION,
  logInjection: true,
});

export default tracer;

// In main file
import './tracer'; // Must be first
import express from 'express';
// ... rest of application
```

### Application Insights (Azure)

**Node.js Integration:**

```typescript
import * as appInsights from 'applicationinsights';

appInsights.setup(process.env.APPLICATIONINSIGHTS_CONNECTION_STRING)
  .setAutoDependencyCorrelation(true)
  .setAutoCollectRequests(true)
  .setAutoCollectPerformance(true, true)
  .setAutoCollectExceptions(true)
  .setAutoCollectDependencies(true)
  .setAutoCollectConsole(true)
  .setUseDiskRetryCaching(true)
  .setSendLiveMetrics(true)
  .start();

const client = appInsights.defaultClient;

// Custom tracking
client.trackEvent({ name: 'UserLoggedIn', properties: { userId: '123' } });
client.trackMetric({ name: 'ActiveUsers', value: 42 });
```

## Alerting

### Prometheus Alertmanager

**Alert Rules (prometheus-rules.yml):**

```yaml
groups:
  - name: application_alerts
    interval: 30s
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{status_code=~"5.."}[5m]) > 0.05
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High error rate detected"
          description: "Error rate is {{ $value }} errors/sec"
      
      - alert: HighResponseTime
        expr: histogram_quantile(0.95, rate(http_request_duration_seconds_bucket[5m])) > 2
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "High response time"
          description: "95th percentile response time is {{ $value }}s"
      
      - alert: ServiceDown
        expr: up == 0
        for: 1m
        labels:
          severity: critical
        annotations:
          summary: "Service is down"
          description: "{{ $labels.instance }} is down"
```

**Alertmanager Configuration:**

```yaml
# alertmanager.yml
global:
  resolve_timeout: 5m

route:
  group_by: ['alertname', 'cluster']
  group_wait: 10s
  group_interval: 10s
  repeat_interval: 12h
  receiver: 'team-notifications'
  
  routes:
    - match:
        severity: critical
      receiver: 'pagerduty'
    
    - match:
        severity: warning
      receiver: 'slack'

receivers:
  - name: 'team-notifications'
    email_configs:
      - to: 'team@example.com'
  
  - name: 'slack'
    slack_configs:
      - api_url: 'https://hooks.slack.com/services/YOUR/WEBHOOK/URL'
        channel: '#alerts'
        title: '{{ .GroupLabels.alertname }}'
        text: '{{ range .Alerts }}{{ .Annotations.description }}{{ end }}'
  
  - name: 'pagerduty'
    pagerduty_configs:
      - service_key: 'YOUR_PAGERDUTY_KEY'
```

### PagerDuty Integration

**Direct Integration:**

```typescript
import axios from 'axios';

async function triggerPagerDutyAlert(message: string, severity: string) {
  await axios.post('https://events.pagerduty.com/v2/enqueue', {
    routing_key: process.env.PAGERDUTY_ROUTING_KEY,
    event_action: 'trigger',
    payload: {
      summary: message,
      severity: severity,
      source: 'my-service',
      timestamp: new Date().toISOString(),
    },
  });
}
```

### Opsgenie Integration

**Direct Integration:**

```typescript
import axios from 'axios';

async function createOpsgenieAlert(message: string, priority: string) {
  await axios.post('https://api.opsgenie.com/v2/alerts', {
    message: message,
    priority: priority,
    tags: ['production', 'my-service'],
  }, {
    headers: {
      'Authorization': `GenieKey ${process.env.OPSGENIE_API_KEY}`,
    },
  });
}
```

### Slack Notifications

**Webhook Integration:**

```typescript
import axios from 'axios';

async function sendSlackNotification(message: string, channel: string) {
  await axios.post(process.env.SLACK_WEBHOOK_URL, {
    channel: channel,
    username: 'Alert Bot',
    icon_emoji: ':warning:',
    text: message,
    attachments: [
      {
        color: 'danger',
        fields: [
          {
            title: 'Service',
            value: 'my-service',
            short: true,
          },
          {
            title: 'Environment',
            value: process.env.NODE_ENV,
            short: true,
          },
        ],
        footer: 'Monitoring System',
        ts: Math.floor(Date.now() / 1000),
      },
    ],
  });
}
```

## Best Practices

### Logging Best Practices

1. **Use structured logging** - JSON format for machine parsing
2. **Include correlation IDs** - Track requests across services
3. **Log at appropriate levels** - DEBUG, INFO, WARN, ERROR, FATAL
4. **Avoid logging sensitive data** - PII, passwords, tokens
5. **Add context** - User ID, request ID, service name
6. **Use log sampling** - For high-volume logs
7. **Rotate logs** - Prevent disk space issues
8. **Centralize logs** - Use log aggregation tools

### Metrics Best Practices

1. **Use meaningful metric names** - Clear and descriptive
2. **Add labels wisely** - Don't create too many combinations
3. **Monitor the four golden signals** - Latency, traffic, errors, saturation
4. **Set up SLIs and SLOs** - Define service level objectives
5. **Use histograms for latency** - Not averages
6. **Monitor business metrics** - Not just technical metrics
7. **Set up dashboards** - For quick visibility
8. **Alert on symptoms, not causes** - Focus on user impact

### Tracing Best Practices

1. **Sample traces** - Don't trace everything in production
2. **Add meaningful span names** - Describe the operation
3. **Include relevant attributes** - User ID, order ID, etc.
4. **Propagate context** - Across service boundaries
5. **Use automatic instrumentation** - When available
6. **Monitor trace latency** - Identify bottlenecks
7. **Set up trace sampling rules** - Based on error rate or latency

### Alerting Best Practices

1. **Alert on symptoms** - Not on causes
2. **Make alerts actionable** - Include remediation steps
3. **Avoid alert fatigue** - Don't alert on everything
4. **Use appropriate severity levels** - Critical, warning, info
5. **Set up escalation policies** - For critical alerts
6. **Test alerts regularly** - Ensure they work
7. **Document runbooks** - For common alerts
8. **Review and tune alerts** - Reduce false positives

## Troubleshooting

### High Log Volume

- Enable log sampling
- Increase log level (INFO instead of DEBUG)
- Use log aggregation with filtering
- Implement rate limiting on logs

### Missing Traces

- Check trace sampling rate
- Verify context propagation
- Ensure instrumentation is enabled
- Check network connectivity to collector

### High Cardinality Metrics

- Reduce number of label combinations
- Use aggregation
- Sample metrics
- Review metric design

### Alert Fatigue

- Increase alert thresholds
- Add more context to alerts
- Group related alerts
- Review and remove noisy alerts

## Resources

- [OpenTelemetry Documentation](https://opentelemetry.io/docs/)
- [Prometheus Best Practices](https://prometheus.io/docs/practices/)
- [ELK Stack Documentation](https://www.elastic.co/guide/index.html)
- [Grafana Documentation](https://grafana.com/docs/)
- [Sentry Documentation](https://docs.sentry.io/)
- [The Twelve-Factor App - Logs](https://12factor.net/logs)
