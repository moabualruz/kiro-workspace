#[cfg(test)]
pub fn create_test_pattern_storage() -> crate::learning::pattern_extraction::InMemoryPatternStorage {
    use crate::learning::pattern_extraction::InMemoryPatternStorage;
    InMemoryPatternStorage::new()
}

#[cfg(test)]
pub async fn create_test_pattern_extractor() -> crate::learning::pattern_extraction::PatternExtractor {
    use crate::learning::pattern_extraction::{
        DefaultNamingPatternExtractor, DefaultArchitecturalPatternExtractor,
        DefaultDomainPatternExtractor, DefaultCodeStylePatternExtractor,
        DefaultMetadataCalculator, InMemoryPatternStorage,
    };
    use crate::learning::pattern_extraction::parsers::GenericCodeParser;
    use std::sync::Arc;

    let code_parser = Arc::new(GenericCodeParser::new());
    let naming_extractor = Arc::new(DefaultNamingPatternExtractor::new());
    let architectural_extractor = Arc::new(DefaultArchitecturalPatternExtractor::new());
    let domain_extractor = Arc::new(DefaultDomainPatternExtractor::new());
    let style_extractor = Arc::new(DefaultCodeStylePatternExtractor::new());
    let metadata_calculator = Arc::new(DefaultMetadataCalculator);
    let pattern_storage = Arc::new(InMemoryPatternStorage::new());

    crate::learning::pattern_extraction::PatternExtractor::new(
        code_parser,
        naming_extractor,
        architectural_extractor,
        domain_extractor,
        style_extractor,
        metadata_calculator,
        pattern_storage,
    )
}

