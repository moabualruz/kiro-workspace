#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_show_migration_status() {
        // This test would require mocking the file system
        // For now, we just verify the function exists and is callable
        let result = show_migration_status().await;
        // Result depends on system state, so we just check it doesn't panic
        let _ = result;
    }
}

