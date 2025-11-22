#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_name_detection() {
        let wst = CommandName::Wst;
        assert!(wst.is_legacy());
        assert_eq!(wst.canonical(), "autohelper");

        let autohelper = CommandName::AutoHelper;
        assert!(!autohelper.is_legacy());
        assert_eq!(autohelper.canonical(), "autohelper");
    }

    #[test]
    fn test_deprecation_config_default() {
        let config = DeprecationConfig::default();
        assert!(config.show_warnings);
        assert!(!config.require_flag);
        assert_eq!(config.migration_url, "https://docs.workspace.dev/migration");
    }
}

