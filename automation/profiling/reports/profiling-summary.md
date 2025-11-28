# Profiling Summary Report

**Generated:** 2025-11-28T04:30:00Z
**Workflow:** generation
**Iterations:** 10

## Overall Metrics

- **Total Execution Time:** 200.12ms
- **Functions Analyzed:** 10
- **Bottlenecks Identified:** 4
- **Recommendations:** 4

## Top 10 Most Time-Consuming Functions

| Function | CPU Time (ms) | Calls | Memory (KB) | % of Total |
|----------|---------------|-------|-------------|------------|
| template_rendering | 45.20 | 100 | 2048 | 22.58% |
| code_generation | 38.50 | 50 | 1536 | 19.23% |
| file_writing | 28.30 | 75 | 512 | 14.14% |
| validation | 22.10 | 200 | 256 | 11.04% |
| parsing | 18.90 | 150 | 768 | 9.44% |
| formatting | 15.40 | 100 | 384 | 7.69% |
| caching | 12.70 | 300 | 1024 | 6.34% |
| dependency_resolution | 10.20 | 50 | 512 | 5.09% |
| error_handling | 5.80 | 100 | 128 | 2.90% |
| logging | 2.90 | 500 | 64 | 1.45% |

## Identified Bottlenecks

### Bottleneck 1: template_rendering (22.58% of total time)

- **CPU Time:** 45.20ms
- **Call Count:** 100
- **Memory Usage:** 2048KB

**Optimization Suggestions:**
- Consider caching rendered templates
- Profile with actual workload data
- Analyze algorithm complexity

### Bottleneck 2: code_generation (19.23% of total time)

- **CPU Time:** 38.50ms
- **Call Count:** 50
- **Memory Usage:** 1536KB

**Optimization Suggestions:**
- Implement incremental code generation
- Cache intermediate results
- Consider parallel generation for independent modules

### Bottleneck 3: file_writing (14.14% of total time)

- **CPU Time:** 28.30ms
- **Call Count:** 75
- **Memory Usage:** 512KB

**Optimization Suggestions:**
- Batch file write operations
- Use buffered I/O
- Consider asynchronous file operations

### Bottleneck 4: validation (11.04% of total time)

- **CPU Time:** 22.10ms
- **Call Count:** 200
- **Memory Usage:** 256KB

**Optimization Suggestions:**
- Cache validation results
- Implement lazy validation
- Consider parallel validation for independent items

## Optimization Recommendations

1. **Caching Strategy**
   - Implement memoization for expensive operations
   - Expected improvement: 10-50%

2. **Algorithm Optimization**
   - Review algorithmic complexity
   - Consider alternative algorithms
   - Expected improvement: 20-100%

3. **Memory Optimization**
   - Reduce unnecessary allocations
   - Use stack allocation where possible
   - Expected improvement: 5-20%

4. **I/O Optimization**
   - Batch I/O operations
   - Use asynchronous I/O
   - Expected improvement: 10-50%

## Next Steps

1. Profile with actual workload data
2. Analyze identified bottlenecks
3. Implement recommended optimizations
4. Measure improvements against baseline
5. Iterate and refine

## Performance Characteristics

### CPU Distribution

```
template_rendering     ███████████ 22.58%
code_generation        █████████ 19.23%
file_writing           ███████ 14.14%
validation             █████ 11.04%
parsing                ████ 9.44%
```

### Memory Distribution

```
template_rendering     ████████████ 28.57%
code_generation        ████████ 21.43%
caching                ███████ 14.29%
file_writing           ███ 7.14%
parsing                ███ 10.71%
```

## Baseline Comparison

No baseline available. Record one with:
```
wst profile --workflow generation --baseline record
```

Then compare with:
```
wst profile --workflow generation --baseline compare
```
