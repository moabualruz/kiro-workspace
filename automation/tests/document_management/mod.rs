#[cfg(test)]
pub mod test_fixtures;

#[cfg(test)]
mod integration_tests;

#[cfg(test)]
mod property_tests;

#[cfg(test)]
mod metadata_tests;

#[cfg(test)]
mod generation_integration_tests;

#[cfg(test)]
mod security_tests;

#[cfg(test)]
mod monitoring_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_type_conversion() {
        assert_eq!(DocumentType::Requirement.as_str(), "requirement");
        assert_eq!(DocumentType::Diagram.as_str(), "diagram");
        assert_eq!(DocumentType::Specification.as_str(), "specification");
        assert_eq!(DocumentType::Sample.as_str(), "sample");
        assert_eq!(DocumentType::Pattern.as_str(), "pattern");
    }

    #[test]
    fn test_document_type_from_str() {
        assert_eq!("requirement".parse::<DocumentType>().unwrap(), DocumentType::Requirement);
        assert_eq!("diagram".parse::<DocumentType>().unwrap(), DocumentType::Diagram);
        assert_eq!("SPECIFICATION".parse::<DocumentType>().unwrap(), DocumentType::Specification);
    }

    #[test]
    fn test_document_type_all() {
        let all = DocumentType::all();
        assert_eq!(all.len(), 5);
    }
}

