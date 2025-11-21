use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

/// Event trait for all events
pub trait Event: Send + Sync + std::fmt::Debug {
    fn event_type(&self) -> &str;
}

/// Example event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreatedEvent {
    pub user_id: u64,
    pub name: String,
}

impl Event for UserCreatedEvent {
    fn event_type(&self) -> &str {
        "user.created"
    }
}

/// Event bus for publishing and subscribing to events
pub struct EventBus {
    tx: broadcast::Sender<Arc<dyn Event>>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        EventBus { tx }
    }

    pub async fn publish(&self, event: Arc<dyn Event>) -> Result<()> {
        self.tx.send(event)?;
        Ok(())
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Arc<dyn Event>> {
        self.tx.subscribe()
    }
}

/// Event handler
pub struct EventHandler {
    bus: Arc<EventBus>,
}

impl EventHandler {
    pub fn new(bus: Arc<EventBus>) -> Self {
        EventHandler { bus }
    }

    pub async fn handle_events(&self) -> Result<()> {
        let mut rx = self.bus.subscribe();

        while let Ok(event) = rx.recv().await {
            tracing::info!("Handling event: {:?}", event.event_type());
        }

        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let bus = Arc::new(EventBus::new(100));

    // Spawn event handler
    let handler_bus = Arc::clone(&bus);
    let handler = tokio::spawn(async move {
        let handler = EventHandler::new(handler_bus);
        let _ = handler.handle_events().await;
    });

    // Publish events
    let event = Arc::new(UserCreatedEvent {
        user_id: 1,
        name: "Alice".to_string(),
    }) as Arc<dyn Event>;

    bus.publish(event).await?;

    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    handler.abort();
    Ok(())
}
