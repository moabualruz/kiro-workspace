#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_archival_reason_deprecated() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("deprecated").unwrap();
        assert!(matches!(reason, ArchivalReason::Deprecated { .. }));
    }

    #[test]
    fn test_parse_archival_reason_no_longer_needed() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("no_longer_needed").unwrap();
        assert_eq!(reason, ArchivalReason::NoLongerNeeded);
    }

    #[test]
    fn test_parse_archival_reason_eol() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("eol").unwrap();
        assert_eq!(reason, ArchivalReason::EndOfLife);
    }

    #[test]
    fn test_parse_archival_reason_custom() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("custom reason").unwrap();
        assert!(matches!(reason, ArchivalReason::Custom(_)));
    }
}

