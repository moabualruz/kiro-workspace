## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Theme Color Consistency

*For any* theme and any UI component, applying the theme colors and then reading them back should produce the same color values.

**Validates: Requirements 3.1, 3.2**

```rust
#[test]
fn theme_color_round_trip() {
    proptest!(|(theme in arb_theme())| {
        let manager = ThemeManager::new();
        manager.set_theme(&theme.name)?;
        let loaded = manager.get_theme();
        prop_assert_eq!(theme.colors, loaded.colors);
    });
}
```

### Property 2: Session Message Ordering

*For any* session with messages, the messages should always be ordered by timestamp, and adding a new message should preserve this ordering.

**Validates: Requirements 12.1, 12.2**

```rust
#[test]
fn session_message_ordering() {
    proptest!(|(messages in vec(arb_message(), 1..100))| {
        let mut session = Session::new();
        for msg in messages {
            session.add_message(msg);
        }
        let timestamps: Vec<_> = session.messages.iter().map(|m| m.timestamp).collect();
        prop_assert!(timestamps.windows(2).all(|w| w[0] <= w[1]));
    });
}
```

### Property 3: Undo/Redo Round Trip

*For any* sequence of user actions, performing undo followed by redo should restore the original state.

**Validates: Requirements 19.1, 19.2, 42.2, 42.3**

```rust
#[test]
fn undo_redo_round_trip() {
    proptest!(|(actions in vec(arb_action(), 1..50))| {
        let mut state = AppState::new();
        let mut undo_manager = UndoManager::new();
        
        for action in &actions {
            let snapshot = state.snapshot();
            state.apply(action);
            undo_manager.push(snapshot);
        }
        
        let final_state = state.clone();
        
        // Undo all
        for _ in 0..actions.len() {
            if let Some(snapshot) = undo_manager.undo() {
                state.restore(snapshot);
            }
        }
        
        // Redo all
        for _ in 0..actions.len() {
            if let Some(snapshot) = undo_manager.redo() {
                state.restore(snapshot);
            }
        }
        
        prop_assert_eq!(state, final_state);
    });
}
```

### Property 4: File Edit Strategy Correctness

*For any* file content and valid edit (old_content exists in file), at least one edit strategy should successfully apply the edit.

**Validates: Requirements 20.1, 20.2**

```rust
#[test]
fn file_edit_strategy_success() {
    proptest!(|(content in ".*", old in ".*", new in ".*")| {
        prop_assume!(content.contains(&old));
        
        let edit_tool = FileEditTool::new();
        let result = edit_tool.apply(&content, &old, &new);
        
        prop_assert!(result.is_ok());
        prop_assert!(result.unwrap().content.contains(&new));
    });
}
```

### Property 5: Command Palette Fuzzy Search

*For any* command list and search query, the filtered results should always include exact matches first, followed by fuzzy matches in decreasing relevance order.

**Validates: Requirements 9.1, 9.2**

```rust
#[test]
fn command_palette_search_ordering() {
    proptest!(|(commands in vec(arb_command(), 1..50), query in "[a-z]{1,10}")| {
        let palette = CommandPalette::new(commands);
        let results = palette.filter(&query);
        
        // Exact matches should come first
        let exact_idx = results.iter().position(|c| c.name == query);
        let fuzzy_idx = results.iter().position(|c| c.name != query && c.name.contains(&query));
        
        if let (Some(e), Some(f)) = (exact_idx, fuzzy_idx) {
            prop_assert!(e < f);
        }
    });
}
```

### Property 6: Layout Constraint Satisfaction

*For any* terminal size above minimum, the layout manager should produce non-overlapping areas that fill the available space.

**Validates: Requirements 2.1, 2.2**

```rust
#[test]
fn layout_no_overlap() {
    proptest!(|(width in 80u16..300, height in 24u16..100)| {
        let config = LayoutConfig::default();
        let mut manager = LayoutManager::new(config);
        let areas = manager.calculate(Rect::new(0, 0, width, height));
        
        let all_areas = vec![
            areas.banner,
            areas.sidebar,
            Some(areas.chat),
            Some(areas.input),
            Some(areas.status),
        ].into_iter().flatten().collect::<Vec<_>>();
        
        // Check no overlap
        for (i, a) in all_areas.iter().enumerate() {
            for (j, b) in all_areas.iter().enumerate() {
                if i != j {
                    prop_assert!(!rects_overlap(a, b));
                }
            }
        }
    });
}
```

### Property 7: Session Compaction Token Reduction

*For any* session with messages, compaction should reduce the total token count while preserving the most recent messages.

**Validates: Requirements FR-10**

```rust
#[test]
fn session_compaction_reduces_tokens() {
    proptest!(|(messages in vec(arb_message(), 10..100))| {
        let mut session = Session::new();
        for msg in messages {
            session.add_message(msg);
        }
        
        let original_tokens = session.metadata.token_count;
        let result = session.compact().await?;
        
        prop_assert!(result.compacted_tokens < original_tokens);
        prop_assert!(session.messages.last() == messages.last());
    });
}
```

### Property 8: Keybinding Context Isolation

*For any* keybinding registered in a specific context, it should only trigger when that context is active.

**Validates: Requirements 50.1, 50.2**

```rust
#[test]
fn keybinding_context_isolation() {
    proptest!(|(
        binding in arb_keybind(),
        context in arb_context(),
        active_context in arb_context()
    )| {
        let mut manager = KeybindManager::new();
        manager.register(binding.clone(), context);
        
        let matched = manager.match_key(&binding.key, active_context);
        
        if context == active_context {
            prop_assert!(matched.is_some());
        } else if context != KeybindContext::Global {
            prop_assert!(matched.is_none());
        }
    });
}
```

### Property 9: Message Part Serialization Round Trip

*For any* message with any combination of parts, serializing to JSON and deserializing should produce an equivalent message.

**Validates: Requirements 12.2, 12.4**

```rust
#[test]
fn message_serialization_round_trip() {
    proptest!(|(message in arb_message())| {
        let json = serde_json::to_string(&message)?;
        let deserialized: Message = serde_json::from_str(&json)?;
        
        prop_assert_eq!(message.id, deserialized.id);
        prop_assert_eq!(message.role, deserialized.role);
        prop_assert_eq!(message.parts.len(), deserialized.parts.len());
    });
}
```

### Property 10: Scroll Position Preservation

*For any* scroll position and terminal resize, the relative scroll position should be preserved within a reasonable tolerance.

**Validates: Requirements 8.4**

```rust
#[test]
fn scroll_position_preservation() {
    proptest!(|(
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
        
        prop_assert!((relative_pos - new_relative).abs() < 0.1);
    });
}
```

### Property 11: Tool Execution Timeout

*For any* tool execution, if a timeout is configured, the execution should complete or be cancelled within the timeout period plus a small tolerance.

**Validates: Requirements 14.4, FR-5**

```rust
#[test]
fn tool_execution_timeout() {
    proptest!(|(timeout_ms in 100u64..5000)| {
        let config = BashToolConfig {
            timeout_ms,
            ..Default::default()
        };
        
        let tool = BashTool::new(config);
        let start = Instant::now();
        
        // Execute a command that would run forever
        let result = tool.execute("sleep 3600").await;
        
        let elapsed = start.elapsed();
        
        // Should complete within timeout + 100ms tolerance
        prop_assert!(elapsed.as_millis() <= timeout_ms as u128 + 100);
        prop_assert!(result.is_err() || result.unwrap().status == ToolStatus::Cancelled);
    });
}
```

### Property 12: Configuration Merge Priority

*For any* configuration values at different levels (CLI, env, project, user, default), the merge should respect priority order with CLI having highest priority.

**Validates: Requirements 39.1, FR-23**

```rust
#[test]
fn config_merge_priority() {
    proptest!(|(
        cli_value in option::of("[a-z]+"),
        env_value in option::of("[a-z]+"),
        project_value in option::of("[a-z]+"),
        user_value in option::of("[a-z]+"),
        default_value in "[a-z]+"
    )| {
        let config = ConfigLoader::new()
            .with_cli(cli_value.clone())
            .with_env(env_value.clone())
            .with_project(project_value.clone())
            .with_user(user_value.clone())
            .with_default(default_value.clone())
            .load()?;
        
        let expected = cli_value
            .or(env_value)
            .or(project_value)
            .or(user_value)
            .unwrap_or(default_value);
        
        prop_assert_eq!(config.value, expected);
    });
}
```

### Property 13: Provider Connection State Consistency

*For any* sequence of connect/disconnect operations, the connection state should accurately reflect the actual connection status.

**Validates: Requirements 27.1, FR-13**

```rust
#[test]
fn provider_connection_state() {
    proptest!(|(operations in vec(arb_connection_op(), 1..20))| {
        let mut provider = ProviderManager::new();
        let mut expected_connected = false;
        
        for op in operations {
            match op {
                ConnectionOp::Connect => {
                    provider.connect().await?;
                    expected_connected = true;
                }
                ConnectionOp::Disconnect => {
                    provider.disconnect().await?;
                    expected_connected = false;
                }
            }
            
            prop_assert_eq!(provider.is_connected(), expected_connected);
        }
    });
}
```

---

