use workspace_tools::application::validation::*;

#[test]
fn test_validate_non_empty_string_valid() {
    let result = validators::validate_non_empty_string("test", "name");
    assert!(result.is_ok());
}

#[test]
fn test_validate_non_empty_string_empty() {
    let result = validators::validate_non_empty_string("", "name");
    assert!(result.is_err());
}

#[test]
fn test_validate_string_length_valid() {
    let result = validators::validate_string_length("test", 1, 10, "name");
    assert!(result.is_ok());
}

#[test]
fn test_validate_string_length_too_short() {
    let result = validators::validate_string_length("t", 2, 10, "name");
    assert!(result.is_err());
}

#[test]
fn test_validate_string_length_too_long() {
    let result = validators::validate_string_length("toolongstring", 1, 5, "name");
    assert!(result.is_err());
}

#[test]
fn test_validate_range_valid() {
    let result = validators::validate_range(5, Some(1), Some(10), "count");
    assert!(result.is_ok());
}

#[test]
fn test_validate_range_too_small() {
    let result = validators::validate_range(0, Some(1), Some(10), "count");
    assert!(result.is_err());
}

#[test]
fn test_validate_range_too_large() {
    let result = validators::validate_range(11, Some(1), Some(10), "count");
    assert!(result.is_err());
}

#[test]
fn test_validate_non_empty_collection_valid() {
    let collection = vec![1, 2, 3];
    let result = validators::validate_non_empty_collection(&collection, "items");
    assert!(result.is_ok());
}

#[test]
fn test_validate_non_empty_collection_empty() {
    let collection: Vec<i32> = vec![];
    let result = validators::validate_non_empty_collection(&collection, "items");
    assert!(result.is_err());
}
