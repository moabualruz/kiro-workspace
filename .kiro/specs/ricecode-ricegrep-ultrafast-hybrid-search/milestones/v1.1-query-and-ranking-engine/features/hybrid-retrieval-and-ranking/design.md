# Feature Design — hybrid-retrieval-and-ranking

## Overview

This feature implements hybrid retrieval and ranking using Reciprocal Rank Fusion (RRF) to combine BM25 lexical and ANN semantic search results. It provides configurable fusion algorithms with performance monitoring and quality validation.

## Architecture

The hybrid ranking follows a fusion pipeline:

```
BM25 Results + ANN Results → Candidate Selection → Score Fusion → Result Ranking → Quality Validation
```

### Key Components
- **FusionEngine**: Combines and ranks search results
- **CandidateSelector**: Selects top candidates from multiple sources
- **ScoreNormalizer**: Normalizes scores across different retrieval methods
- **QualityValidator**: Monitors and validates ranking quality

## Components

### FusionEngine
```rust
pub struct FusionEngine {
    fusion_method: FusionMethod,
    weights: HybridWeights,
    candidate_limit: usize,
    quality_threshold: f32,
}

impl FusionEngine {
    pub async fn fuse_results(
        &self,
        bm25_results: Vec<ScoredChunk>,
        ann_results: Vec<ScoredChunk>,
    ) -> Result<FusedResults, FusionError> {
        // Select candidate set from both result lists
        // Apply fusion algorithm (RRF, weighted, etc.)
        // Return ranked results with quality metrics
    }

    pub async fn adaptive_fusion(
        &self,
        results: RetrievalResults,
        query_context: &QueryContext,
    ) -> Result<FusedResults, FusionError> {
        // Adapt fusion strategy based on query characteristics
        // Use historical performance data for optimization
    }
}
```

### CandidateSelector
```rust
pub struct CandidateSelector {
    max_candidates: usize,
    deduplication: bool,
    diversity_filter: Option<DiversityConfig>,
}

impl CandidateSelector {
    pub fn select_candidates(
        &self,
        bm25_results: &[ScoredChunk],
        ann_results: &[ScoredChunk],
    ) -> Vec<CandidateChunk> {
        // Combine results from both sources
        // Remove duplicates and apply diversity filtering
        // Return unified candidate set
    }

    pub fn apply_diversity(&self, candidates: Vec<CandidateChunk>) -> Vec<CandidateChunk> {
        // Ensure diverse results across languages/files
        // Prevent over-representation of single sources
    }
}
```

### ScoreNormalizer
```rust
pub struct ScoreNormalizer {
    normalization_method: NormalizationMethod,
    calibration_data: Option<CalibrationData>,
}

impl ScoreNormalizer {
    pub fn normalize_scores(&self, candidates: &mut [CandidateChunk]) {
        // Apply score normalization (min-max, z-score, etc.)
        // Ensure comparable score ranges across methods
    }

    pub fn calibrate(&mut self, historical_data: &[FusionResult]) {
        // Learn optimal normalization parameters
        // Improve fusion quality over time
    }
}
```

### QualityValidator
```rust
pub struct QualityValidator {
    metrics_calculator: MetricsCalculator,
    quality_thresholds: QualityThresholds,
    alert_manager: Option<AlertManager>,
}

impl QualityValidator {
    pub async fn validate_quality(&self, results: &FusedResults) -> Result<QualityReport, ValidationError> {
        // Calculate NDCG, precision@k, and other metrics
        // Compare against historical baselines
        // Trigger alerts if quality degrades
    }

    pub async fn update_baselines(&mut self, new_results: &[FusedResults]) {
        // Update quality baselines with new data
        // Adjust thresholds based on performance trends
    }
}
```

## Interfaces

### Core Fusion Interface
```rust
#[async_trait]
pub trait FusionEngineTrait: Send + Sync {
    async fn fuse_results(
        &self,
        bm25_results: Vec<ScoredChunk>,
        ann_results: Vec<ScoredChunk>,
    ) -> Result<FusedResults, FusionError>;

    async fn get_quality_metrics(&self) -> Result<QualityMetrics, FusionError>;
}

#[async_trait]
pub trait RankingStrategy: Send + Sync {
    async fn rank_candidates(&self, candidates: Vec<CandidateChunk>) -> Result<Vec<ScoredChunk>, RankingError>;
    fn name(&self) -> &str;
}
```

### Configuration Interface
```rust
#[derive(Serialize, Deserialize)]
pub struct HybridWeights {
    pub lexical_weight: f32,    // BM25 contribution (0.0-1.0)
    pub semantic_weight: f32,   // ANN contribution (0.0-1.0)
    pub rrf_k: usize,          // RRF parameter (default: 60)
    pub adaptive_weighting: bool, // Use query-adaptive weighting
}

#[derive(Serialize, Deserialize)]
pub enum FusionMethod {
    ReciprocalRankFusion { k: usize },
    WeightedInterpolation { weights: HybridWeights },
    LearnedFusion { model_path: String },
    AdaptiveFusion,
}
```

## Data Models

### Core Data Structures
```rust
#[derive(Debug, Clone)]
pub struct CandidateChunk {
    pub chunk: ScoredChunk,
    pub source: RetrievalSource,
    pub original_rank: usize,
    pub normalized_score: f32,
}

#[derive(Debug)]
pub enum RetrievalSource {
    BM25,
    ANN,
    Hybrid,
}

#[derive(Debug)]
pub struct FusedResults {
    pub results: Vec<ScoredChunk>,
    pub fusion_method: FusionMethod,
    pub quality_metrics: QualityMetrics,
    pub processing_time_ms: f64,
}

#[derive(Debug)]
pub struct QualityMetrics {
    pub ndcg_at_10: f32,
    pub precision_at_5: f32,
    pub mrr: f32,  // Mean Reciprocal Rank
    pub fusion_confidence: f32,
}
```

### Fusion Configuration
```rust
#[derive(Serialize, Deserialize)]
pub struct FusionConfig {
    pub method: FusionMethod,
    pub candidate_limit: usize,
    pub quality_threshold: f32,
    pub enable_diversity: bool,
    pub normalization_method: NormalizationMethod,
}

#[derive(Serialize, Deserialize)]
pub enum NormalizationMethod {
    MinMax,
    ZScore,
    RobustZScore,
    NoNormalization,
}
```

## Error Handling

### Error Types
```rust
#[derive(Error, Debug)]
pub enum FusionError {
    #[error("No candidates available for fusion")]
    NoCandidates,
    #[error("Fusion method not supported: {0}")]
    UnsupportedMethod(String),
    #[error("Quality validation failed: {0}")]
    QualityValidation(String),
    #[error("Score normalization error: {0}")]
    Normalization(String),
    #[error("Fusion timeout exceeded")]
    Timeout,
}

#[derive(Error, Debug)]
pub enum RankingError {
    #[error("Invalid candidate data: {0}")]
    InvalidCandidate(String),
    #[error("Ranking algorithm error: {0}")]
    Algorithm(String),
    #[error("Resource limit exceeded")]
    ResourceLimit,
}
```

### Recovery Strategies
- Empty result sets: Fallback to single-method retrieval
- Quality degradation: Alert and potentially switch fusion methods
- Timeout issues: Reduce candidate set size or simplify algorithm
- Resource limits: Implement circuit breakers and backpressure

## Performance Optimizations

### Fusion Optimization
- Early termination for top-k results
- Parallel score computation
- Memory-efficient candidate storage
- Caching of normalization parameters

### Quality Monitoring
- Lightweight metric calculation
- Asynchronous quality validation
- Statistical outlier detection
- Trend analysis for gradual degradation

## Testing Strategy

### Unit Tests
- Fusion algorithm correctness
- Score normalization accuracy
- Quality metric calculations
- Error handling edge cases

### Integration Tests
- End-to-end fusion pipeline
- Multi-method result combination
- Quality validation accuracy
- Performance benchmarking

### Quality Assurance
- Regression testing against known datasets
- A/B testing of fusion methods
- User feedback integration
- Continuous quality monitoring

## Deployment Considerations

### Configuration Management
- Runtime fusion method switching
- Parameter tuning without restart
- A/B testing infrastructure
- Gradual rollout of improvements

### Monitoring Integration
- Fusion performance metrics
- Quality degradation alerts
- Method comparison dashboards
- Automated parameter optimization

## Security Architecture

### Input Validation
- Candidate result validation
- Score range checking
- Source authenticity verification
- Resource usage limits

### Audit Logging
- Fusion method usage tracking
- Quality metric logging
- Parameter change history
- Performance anomaly detection

## Observability Integration

### Metrics Collection
- Fusion latency and throughput
- Quality metric distributions
- Method usage statistics
- Error rates and recovery patterns

### Alerting Rules
- Quality threshold breaches
- Performance degradation detection
- Method failure patterns
- Resource usage anomalies

## Algorithm Selection

### Reciprocal Rank Fusion (RRF)
- Simple and effective for combining rankings
- No training required
- Robust to score scale differences
- Good performance on diverse datasets

### Weighted Interpolation
- Allows fine-tuned control of method contributions
- Can be query-adaptive
- Requires parameter tuning
- Better for domain-specific optimization

### Learned Fusion
- Can learn optimal combinations from training data
- Potentially highest quality
- Requires training infrastructure
- More complex to maintain
