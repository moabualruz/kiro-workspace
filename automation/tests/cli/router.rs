#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_router_creation() {
        let router = CommandRouter::new();
        assert_eq!(std::mem::size_of_val(&router), 0); // Zero-sized type
    }
}

