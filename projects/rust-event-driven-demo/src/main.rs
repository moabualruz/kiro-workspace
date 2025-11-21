use rust_event_driven_demo::{
    AnalyticsHandler, EmailNotificationHandler, EventBus, EventHandler, LoggingHandler,
    OrderCreatedEvent, UserCreatedEvent,
};

fn main() {
    println!("=== Event-Driven Architecture Demo ===\n");

    let (bus, _receiver) = EventBus::new();

    // Create handlers
    let email_handler = EmailNotificationHandler;
    let logging_handler = LoggingHandler;
    let analytics_handler = AnalyticsHandler;

    // Publish events
    println!("Publishing events...\n");

    let user_event = UserCreatedEvent {
        user_id: 1,
        username: "alice".to_string(),
        email: "alice@example.com".to_string(),
    };
    bus.publish(user_event.clone()).unwrap();

    println!("--- Processing Event 1 ---");
    let _ = email_handler.handle(&user_event);
    let _ = logging_handler.handle(&user_event);
    let _ = analytics_handler.handle(&user_event);

    let order_event = OrderCreatedEvent {
        order_id: 100,
        user_id: 1,
        amount: 149.99,
    };
    bus.publish(order_event.clone()).unwrap();

    println!("\n--- Processing Event 2 ---");
    let _ = email_handler.handle(&order_event);
    let _ = logging_handler.handle(&order_event);
    let _ = analytics_handler.handle(&order_event);

    let user_event2 = UserCreatedEvent {
        user_id: 2,
        username: "bob".to_string(),
        email: "bob@example.com".to_string(),
    };
    bus.publish(user_event2.clone()).unwrap();

    println!("\n--- Processing Event 3 ---");
    let _ = email_handler.handle(&user_event2);
    let _ = logging_handler.handle(&user_event2);
    let _ = analytics_handler.handle(&user_event2);

    println!("\n=== Demo Complete ===");
}
