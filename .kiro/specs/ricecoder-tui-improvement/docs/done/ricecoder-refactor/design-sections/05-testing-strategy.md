## Testing Strategy

### Dual Testing Approach

The testing strategy combines unit tests for specific examples and edge cases with property-based tests for universal properties.

### Unit Testing

Unit tests verify specific examples, edge cases, and error conditions.

```rust
// crates/ricecoder-themes/src/tests.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_from_hex_valid() {
        let color = Color::from_hex("#FF5733").unwrap();
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 87);
        assert_eq!(color.b, 51);
    }

    #[test]
    fn test_color_from_hex_invalid() {
        assert!(Color::from_hex("invalid").is_err());
        assert!(Color::from_hex("#GGG").is_err());
        assert!(Color::from_hex("#12345").is_err());
    }

    #[test]
    fn test_theme_manager_load_builtin() {
        let manager = ThemeManager::new(PathBuf::from("/tmp"));
        manager.load_builtin_themes();
        
        assert!(manager.list_themes().contains(&"tokyo-night"));
        assert!(manager.list_themes().contains(&"dracula"));
        assert!(manager.list_themes().len() >= 30);
    }

    #[test]
    fn test_theme_switch() {
        let mut manager = ThemeManager::new(PathBuf::from("/tmp"));
        manager.load_builtin_themes();
        
        manager.set_theme("dracula").unwrap();
        assert_eq!(manager.get_theme().name, "dracula");
        
        manager.set_theme("nord").unwrap();
        assert_eq!(manager.get_theme().name, "nord");
    }

    #[test]
    fn test_theme_not_found() {
        let manager = ThemeManager::new(PathBuf::from("/tmp"));
        let result = manager.set_theme("nonexistent");
        assert!(matches!(result, Err(ThemeError::NotFound(_))));
    }
}
```

```rust
// crates/ricecoder-tools/src/edit/tests.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_strategy_exact_match() {
        let strategy = SimpleStrategy;
        let content = "hello world";
        let result = strategy.try_apply(content, "world", "rust");
        assert_eq!(result, Some("hello rust".to_string()));
    }

    #[test]
    fn test_simple_strategy_no_match() {
        let strategy = SimpleStrategy;
        let content = "hello world";
        let result = strategy.try_apply(content, "foo", "bar");
        assert_eq!(result, None);
    }

    #[test]
    fn test_levenshtein_strategy_fuzzy_match() {
        let strategy = LevenshteinStrategy { threshold: 0.2 };
        let content = "function hello() {}";
        // "helo" is close to "hello" (1 edit distance)
        let result = strategy.try_apply(content, "helo", "world");
        assert!(result.is_some());
    }

    #[test]
    fn test_edit_tool_tries_all_strategies() {
        let tool = FileEditTool::new();
        let content = "  hello world  "; // with whitespace
        let result = tool.apply(content, "hello world", "hello rust");
        
        assert!(result.is_ok());
        let edit_result = result.unwrap();
        // Should use line-trimmed or whitespace-normalized strategy
        assert!(edit_result.content.contains("hello rust"));
    }
}
```

### Property-Based Testing

Property-based tests verify universal properties using the `proptest` crate.

```rust
// crates/ricecoder-themes/src/property_tests.rs

use proptest::prelude::*;

/// **Feature: ricecoder-tui-improvement, Property 1: Theme Color Consistency**
/// **Validates: Requirements 3.1, 3.2**
#[test]
fn prop_theme_color_round_trip() {
    proptest!(ProptestConfig::with_cases(100), |(
        r in 0u8..=255,
        g in 0u8..=255,
        b in 0u8..=255
    )| {
        let color = Color::rgb(r, g, b);
        let hex = color.to_hex();
        let parsed = Color::from_hex(&hex).unwrap();
        
        prop_assert_eq!(color.r, parsed.r);
        prop_assert_eq!(color.g, parsed.g);
        prop_assert_eq!(color.b, parsed.b);
    });
}

/// **Feature: ricecoder-tui-improvement, Property 9: Message Part Serialization Round Trip**
/// **Validates: Requirements 12.2, 12.4**
#[test]
fn prop_message_serialization_round_trip() {
    fn arb_message_part() -> impl Strategy<Value = MessagePart> {
        prop_oneof![
            any::<String>().prop_map(MessagePart::Text),
            any::<String>().prop_map(|s| MessagePart::Code(CodePart {
                language: "rust".to_string(),
                content: s,
                filename: None,
                line_numbers: true,
            })),
        ]
    }

    proptest!(ProptestConfig::with_cases(100), |(
        parts in prop::collection::vec(arb_message_part(), 1..10)
    )| {
        let message = Message {
            id: "test".to_string(),
            role: MessageRole::User,
            parts,
            timestamp: Utc::now(),
            metadata: MessageMetadata::default(),
        };
        
        let json = serde_json::to_string(&message).unwrap();
        let deserialized: Message = serde_json::from_str(&json).unwrap();
        
        prop_assert_eq!(message.parts.len(), deserialized.parts.len());
    });
}
```

```rust
// crates/ricecoder-sessions/src/property_tests.rs

/// **Feature: ricecoder-tui-improvement, Property 2: Session Message Ordering**
/// **Validates: Requirements 12.1, 12.2**
#[test]
fn prop_session_message_ordering() {
    fn arb_message() -> impl Strategy<Value = Message> {
        (any::<String>(), prop_oneof![Just(MessageRole::User), Just(MessageRole::Assistant)])
            .prop_map(|(content, role)| {
                let mut msg = Message::new(role);
                msg.add_text(content);
                msg
            })
    }

    proptest!(ProptestConfig::with_cases(100), |(
        messages in prop::collection::vec(arb_message(), 1..50)
    )| {
        let mut session = Session::new();
        for msg in messages {
            session.add_message(msg);
        }
        
        let timestamps: Vec<_> = session.messages.iter()
            .map(|m| m.timestamp)
            .collect();
        
        prop_assert!(timestamps.windows(2).all(|w| w[0] <= w[1]));
    });
}

/// **Feature: ricecoder-tui-improvement, Property 3: Undo/Redo Round Trip**
/// **Validates: Requirements 19.1, 19.2, 42.2, 42.3**
#[test]
fn prop_undo_redo_round_trip() {
    proptest!(ProptestConfig::with_cases(100), |(
        action_count in 1usize..20
    )| {
        let mut session = Session::new();
        let mut undo_manager = UndoManager::new(50);
        
        // Add messages
        for i in 0..action_count {
            let snapshot = session.snapshot();
            let mut msg = Message::new(MessageRole::User);
            msg.add_text(format!("Message {}", i));
            session.add_message(msg);
            undo_manager.push(snapshot);
        }
        
        let final_count = session.messages.len();
        
        // Undo all
        for _ in 0..action_count {
            if let Some(snapshot) = undo_manager.undo() {
                session.restore(&snapshot);
            }
        }
        
        prop_assert_eq!(session.messages.len(), 0);
        
        // Redo all
        for _ in 0..action_count {
            if let Some(snapshot) = undo_manager.redo() {
                session.restore(&snapshot);
            }
        }
        
        prop_assert_eq!(session.messages.len(), final_count);
    });
}
```

```rust
// crates/ricecoder-tui/src/property_tests.rs

/// **Feature: ricecoder-tui-improvement, Property 6: Layout Constraint Satisfaction**
/// **Validates: Requirements 2.1, 2.2**
#[test]
fn prop_layout_no_overlap() {
    fn rects_overlap(a: &Rect, b: &Rect) -> bool {
        a.x < b.x + b.width && a.x + a.width > b.x &&
        a.y < b.y + b.height && a.y + a.height > b.y
    }

    proptest!(ProptestConfig::with_cases(100), |(
        width in 80u16..300,
        height in 24u16..100
    )| {
        let config = LayoutConfig::default();
        let mut manager = LayoutManager::new(config);
        let areas = manager.calculate(Rect::new(0, 0, width, height));
        
        let all_areas: Vec<Rect> = vec![
            areas.banner,
            areas.sidebar,
            Some(areas.chat),
            Some(areas.input),
            Some(areas.status),
        ].into_iter().flatten().collect();
        
        for (i, a) in all_areas.iter().enumerate() {
            for (j, b) in all_areas.iter().enumerate() {
                if i != j {
                    prop_assert!(!rects_overlap(a, b), 
                        "Areas {} and {} overlap", i, j);
                }
            }
        }
    });
}

/// **Feature: ricecoder-tui-improvement, Property 10: Scroll Position Preservation**
/// **Validates: Requirements 8.4**
#[test]
fn prop_scroll_position_preservation() {
    proptest!(ProptestConfig::with_cases(100), |(
        content_height in 100usize..1000,
        scroll_pos in 0usize..100,
        old_height in 20u16..50,
        new_height in 20u16..50
    )| {
        prop_assume!(scroll_pos < content_height);
        
        let mut scroll = ScrollState::new(content_height, old_height as usize);
        scroll.set_position(scroll_pos);
        
        let relative_pos = scroll_pos as f64 / content_height as f64;
        
        scroll.handle_resize(new_height as usize);
        
        let new_relative = scroll.position() as f64 / content_height as f64;
        
        prop_assert!((relative_pos - new_relative).abs() < 0.15,
            "Scroll position changed too much: {} -> {}", relative_pos, new_relative);
    });
}
```

### Integration Tests

Integration tests verify component interactions and end-to-end workflows.

```rust
// tests/integration/session_workflow.rs

#[tokio::test]
async fn test_session_create_edit_export() {
    let storage = Storage::new_temp().await.unwrap();
    let mut session_manager = SessionManager::new(storage);
    
    // Create session
    let session_id = session_manager.create_session().await.unwrap();
    
    // Add messages
    let mut user_msg = Message::new(MessageRole::User);
    user_msg.add_text("Hello, world!");
    session_manager.add_message(&session_id, user_msg).await.unwrap();
    
    let mut assistant_msg = Message::new(MessageRole::Assistant);
    assistant_msg.add_text("Hello! How can I help you?");
    session_manager.add_message(&session_id, assistant_msg).await.unwrap();
    
    // Export to markdown
    let markdown = session_manager.export_markdown(&session_id).await.unwrap();
    
    assert!(markdown.contains("Hello, world!"));
    assert!(markdown.contains("Hello! How can I help you?"));
}

#[tokio::test]
async fn test_theme_persistence() {
    let storage = Storage::new_temp().await.unwrap();
    let mut theme_manager = ThemeManager::new_with_storage(storage.clone());
    theme_manager.load_builtin_themes();
    
    // Set theme
    theme_manager.set_theme("dracula").unwrap();
    theme_manager.persist().await.unwrap();
    
    // Create new manager and load
    let mut new_manager = ThemeManager::new_with_storage(storage);
    new_manager.load_builtin_themes();
    new_manager.load_persisted().await.unwrap();
    
    assert_eq!(new_manager.get_theme().name, "dracula");
}
```

### Test Coverage Targets

| Component | Unit Tests | Property Tests | Integration Tests |
|-----------|------------|----------------|-------------------|
| ricecoder-tui | 80% | 20% | 10% |
| ricecoder-themes | 85% | 30% | 5% |
| ricecoder-sessions | 80% | 25% | 15% |
| ricecoder-tools | 85% | 20% | 10% |
| ricecoder-commands | 80% | 15% | 10% |
| ricecoder-keybinds | 80% | 20% | 5% |
| ricecoder-storage | 85% | 15% | 10% |

### Property-Based Testing Framework

The project uses `proptest` for property-based testing:

```toml
# Cargo.toml
[dev-dependencies]
proptest = "1.4"
```

Configuration for property tests:

```rust
// tests/proptest_config.rs

use proptest::test_runner::Config;

pub fn default_config() -> Config {
    Config {
        cases: 100,
        max_shrink_iters: 1000,
        ..Config::default()
    }
}
```

---

