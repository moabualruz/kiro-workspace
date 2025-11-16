# Build-Time Query Registration

## Overview

Build-time query registration extracts all GraphQL queries from client code during the build process and generates a manifest that is deployed with the application.

## Workflow

```
┌─────────────────────────────────────┐
│  1. Extract Queries from Code       │
│     (Apollo CLI, graphql-codegen)   │
└──────────────┬──────────────────────┘
               │
┌──────────────▼──────────────────────┐
│  2. Generate Query Hashes           │
│     (SHA-256 for each query)        │
└──────────────┬──────────────────────┘
               │
┌──────────────▼──────────────────────┐
│  3. Create Manifest                 │
│     (JSON with all queries)         │
└──────────────┬──────────────────────┘
               │
┌──────────────▼──────────────────────┐
│  4. Validate Manifest               │
│     (Check schema compatibility)    │
└──────────────┬──────────────────────┘
               │
┌──────────────▼──────────────────────┐
│  5. Deploy with Application         │
│     (Include manifest in build)     │
└─────────────────────────────────────┘
```

## Step 1: Extract Queries

### Using Apollo CLI

```bash
# Download schema
apollo client:download-schema \
  --endpoint=http://localhost:4000/graphql \
  --output=schema.graphql

# Generate code and extract queries
apollo client:codegen \
  --target=typescript \
  --outputTarget=typescript \
  --includes="src/**/*.graphql"
```

### Using graphql-codegen

```yaml
# codegen.yml
schema: http://localhost:4000/graphql
documents: src/**/*.graphql
generates:
  src/generated/graphql.ts:
    plugins:
      - typescript
      - typescript-operations
      - typescript-react-apollo
  persisted-queries.json:
    plugins:
      - persisted-query-manifest
```

### Using Custom Script

```bash
#!/bin/bash
# extract-queries.sh

# Find all .graphql files
find src -name "*.graphql" -type f | while read file; do
  # Extract operation name and query
  operation=$(grep -oP '(?<=^(query|mutation|subscription) )\w+' "$file" | head -1)
  query=$(cat "$file")
  hash=$(echo -n "$query" | sha256sum | cut -d' ' -f1)
  
  echo "{\"operation\": \"$operation\", \"hash\": \"$hash\", \"file\": \"$file\"}"
done
```

## Step 2: Generate Query Hashes

### SHA-256 Hash Generation

```typescript
// generate-hashes.ts
import { createHash } from 'crypto';
import * as fs from 'fs';
import * as path from 'path';

interface QueryEntry {
  operationName: string;
  query: string;
  file: string;
}

function generateHash(query: string): string {
  return createHash('sha256').update(query).digest('hex');
}

function extractQueries(dir: string): QueryEntry[] {
  const queries: QueryEntry[] = [];
  
  const files = fs.readdirSync(dir, { recursive: true });
  
  for (const file of files) {
    if (!file.toString().endsWith('.graphql')) continue;
    
    const content = fs.readFileSync(path.join(dir, file.toString()), 'utf-8');
    
    // Extract operation name
    const match = content.match(/^(query|mutation|subscription)\s+(\w+)/m);
    if (!match) continue;
    
    const operationName = match[2];
    
    queries.push({
      operationName,
      query: content,
      file: file.toString()
    });
  }
  
  return queries;
}

function generateManifest(queries: QueryEntry[]): Record<string, any> {
  const manifest: Record<string, any> = {
    version: 1,
    timestamp: new Date().toISOString(),
    queries: {}
  };
  
  for (const query of queries) {
    const hash = generateHash(query.query);
    manifest.queries[hash] = {
      query: query.query,
      operationName: query.operationName,
      file: query.file
    };
  }
  
  return manifest;
}

// Main
const queries = extractQueries('src');
const manifest = generateManifest(queries);

fs.writeFileSync(
  'persisted-queries.json',
  JSON.stringify(manifest, null, 2)
);

console.log(`Generated manifest with ${Object.keys(manifest.queries).length} queries`);
```

## Step 3: Create Manifest

### Manifest Format

```json
{
  "version": 1,
  "timestamp": "2025-01-15T10:30:00Z",
  "queries": {
    "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6": {
      "query": "query GetUser($id: ID!) {\n  user(id: $id) {\n    id\n    name\n    email\n  }\n}",
      "operationName": "GetUser",
      "file": "src/queries/user.graphql",
      "complexity": 5
    },
    "f6e5d4c3b2a1p0o9n8m7l6k5j4i3h2g1": {
      "query": "query GetPosts {\n  posts {\n    id\n    title\n    content\n  }\n}",
      "operationName": "GetPosts",
      "file": "src/queries/posts.graphql",
      "complexity": 10
    }
  }
}
```

### Manifest with Metadata

```json
{
  "version": 1,
  "timestamp": "2025-01-15T10:30:00Z",
  "schemaVersion": "1.0.0",
  "clientVersion": "1.0.0",
  "buildId": "build-12345",
  "queries": {
    "a1b2c3d4e5f6...": {
      "query": "...",
      "operationName": "GetUser",
      "file": "src/queries/user.graphql",
      "complexity": 5,
      "tags": ["user", "profile"],
      "description": "Fetch user profile by ID"
    }
  }
}
```

## Step 4: Validate Manifest

### Schema Validation

```typescript
// validate-manifest.ts
import { buildSchema, validate, parse } from 'graphql';
import * as fs from 'fs';

interface Manifest {
  version: number;
  queries: Record<string, { query: string; operationName: string }>;
}

async function validateManifest(
  manifestPath: string,
  schemaPath: string
): Promise<ValidationResult> {
  const manifest: Manifest = JSON.parse(
    fs.readFileSync(manifestPath, 'utf-8')
  );
  
  const schemaContent = fs.readFileSync(schemaPath, 'utf-8');
  const schema = buildSchema(schemaContent);
  
  const errors: ValidationError[] = [];
  
  for (const [hash, entry] of Object.entries(manifest.queries)) {
    try {
      const document = parse(entry.query);
      const validationErrors = validate(schema, document);
      
      if (validationErrors.length > 0) {
        errors.push({
          hash,
          operationName: entry.operationName,
          errors: validationErrors.map(e => e.message)
        });
      }
    } catch (e) {
      errors.push({
        hash,
        operationName: entry.operationName,
        errors: [(e as Error).message]
      });
    }
  }
  
  return {
    valid: errors.length === 0,
    errors,
    queriesValidated: Object.keys(manifest.queries).length
  };
}

interface ValidationError {
  hash: string;
  operationName: string;
  errors: string[];
}

interface ValidationResult {
  valid: boolean;
  errors: ValidationError[];
  queriesValidated: number;
}

// Main
const result = await validateManifest(
  'persisted-queries.json',
  'schema.graphql'
);

if (!result.valid) {
  console.error('Manifest validation failed:');
  for (const error of result.errors) {
    console.error(`  ${error.operationName} (${error.hash})`);
    for (const msg of error.errors) {
      console.error(`    - ${msg}`);
    }
  }
  process.exit(1);
} else {
  console.log(`✓ Validated ${result.queriesValidated} queries`);
}
```

### Complexity Calculation

```typescript
// calculate-complexity.ts
import { buildSchema, parse } from 'graphql';
import { getComplexity, simpleEstimator } from 'graphql-query-complexity';

interface Manifest {
  version: number;
  queries: Record<string, { query: string; operationName: string }>;
}

function calculateComplexity(
  manifestPath: string,
  schemaPath: string
): Record<string, number> {
  const manifest: Manifest = JSON.parse(
    fs.readFileSync(manifestPath, 'utf-8')
  );
  
  const schemaContent = fs.readFileSync(schemaPath, 'utf-8');
  const schema = buildSchema(schemaContent);
  
  const complexities: Record<string, number> = {};
  
  for (const [hash, entry] of Object.entries(manifest.queries)) {
    try {
      const document = parse(entry.query);
      const complexity = getComplexity({
        schema,
        query: document,
        estimators: {
          Query: simpleEstimator(1),
          Mutation: simpleEstimator(2),
          Subscription: simpleEstimator(3)
        }
      });
      
      complexities[hash] = complexity;
    } catch (e) {
      console.warn(`Failed to calculate complexity for ${entry.operationName}`);
      complexities[hash] = 0;
    }
  }
  
  return complexities;
}
```

## Step 5: Deploy Manifest

### Include in Build

```gradle
// build.gradle.kts
tasks.register("generatePersistedQueries") {
  doLast {
    exec {
      commandLine("npm", "run", "generate:persisted-queries")
    }
  }
}

tasks.named("build") {
  dependsOn("generatePersistedQueries")
}

tasks.register("copyPersistedQueries") {
  doLast {
    copy {
      from("persisted-queries.json")
      into("src/main/resources")
    }
  }
}

tasks.named("processResources") {
  dependsOn("copyPersistedQueries")
}
```

### Load in Application

```kotlin
// PersistedQueryConfiguration.kt
@Configuration
class PersistedQueryConfiguration {
    
    @Bean
    fun persistedQueryCache(
        @Value("classpath:persisted-queries.json")
        manifestResource: Resource
    ): PersistedQueryCache {
        val manifest = loadManifest(manifestResource)
        return InMemoryPersistedQueryCache(manifest)
    }
    
    private fun loadManifest(resource: Resource): Map<String, String> {
        val content = resource.inputStream.bufferedReader().use { it.readText() }
        val json = JSONObject(content)
        val queries = mutableMapOf<String, String>()
        
        val queriesObj = json.getJSONObject("queries")
        for (hash in queriesObj.keys()) {
          val entry = queriesObj.getJSONObject(hash)
            queries[hash] = entry.getString("query")
        }
        
        return queries
    }
}
```

## CI/CD Integration

### GitHub Actions

```yaml
name: Validate Persisted Queries

on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Setup Node
        uses: actions/setup-node@v3
        with:
          node-version: '18'
      
      - name: Install dependencies
        run: npm ci
      
      - name: Download schema
        run: npm run download:schema
      
      - name: Generate persisted queries
        run: npm run generate:persisted-queries
      
      - name: Validate manifest
        run: npm run validate:persisted-queries
      
      - name: Upload manifest
        uses: actions/upload-artifact@v3
        with:
          name: persisted-queries
          path: persisted-queries.json
```

### GitLab CI

```yaml
validate_persisted_queries:
  stage: build
  image: node:18
  script:
    - npm ci
    - npm run download:schema
    - npm run generate:persisted-queries
    - npm run validate:persisted-queries
  artifacts:
    paths:
      - persisted-queries.json
```

## Best Practices

1. **Version Control**: Commit manifest to version control
2. **Validate Early**: Validate manifest in CI/CD before deployment
3. **Document Queries**: Include descriptions and tags in manifest
4. **Calculate Complexity**: Pre-calculate query complexity
5. **Monitor Changes**: Track manifest changes across versions
6. **Gradual Rollout**: Deploy manifest before enabling persisted-only mode

## References

- [Apollo Client - Persisted Queries](https://www.apollographql.com/docs/react/data/persisted-queries)
- [graphql-codegen](https://www.the-guild.dev/graphql/codegen)
