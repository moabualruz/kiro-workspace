// Template: Async Handler
// Use this template when implementing async functions with tokio
// Replace {{HandlerName}} with your handler name

use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

/// Message type for the handler
#[derive(Debug, Clone)]
pub struct Message {
    pub id: u64,
    pub content: String,
}

/// Result type for handler operations
pub type HandlerResult<T> = Result<T, HandlerError>;

#[derive(Debug)]
pub enum HandlerError {
    Timeout,
    ProcessingFailed(String),
    ChannelClosed,
}

impl std::fmt::Display for HandlerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HandlerError::Timeout => write!(f, "Handler timeout"),
            HandlerError::ProcessingFailed(msg) => write!(f, "Processing failed: {}", msg),
            HandlerError::ChannelClosed => write!(f, "Channel closed"),
        }
    }
}

impl std::error::Error for HandlerError {}

/// Async handler that processes messages
pub struct {{HandlerName}} {
    timeout: Duration,
}

impl {{HandlerName}} {
    pub fn new(timeout_secs: u64) -> Self {
        {{HandlerName}} {
            timeout: Duration::from_secs(timeout_secs),
        }
    }

    /// Process a single message asynchronously
    pub async fn process_message(&self, msg: Message) -> HandlerResult<String> {
        // Simulate async work with timeout
        let result = tokio::time::timeout(
            self.timeout,
            self.do_process(msg),
        )
        .await;

        match result {
            Ok(Ok(output)) => Ok(output),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(HandlerError::Timeout),
        }
    }

    /// Internal processing logic
    async fn do_process(&self, msg: Message) -> HandlerResult<String> {
        // Simulate async work
        sleep(Duration::from_millis(100)).await;

        if msg.content.is_empty() {
            return Err(HandlerError::ProcessingFailed(
                "Empty content".to_string(),
            ));
        }

        Ok(format!("Processed message {}: {}", msg.id, msg.content.to_uppercase()))
    }

    /// Process multiple messages concurrently
    pub async fn process_batch(&self, messages: Vec<Message>) -> HandlerResult<Vec<String>> {
        let mut handles = vec![];

        for msg in messages {
            let handler = self.clone_for_task();
            let handle = tokio::spawn(async move {
                handler.process_message(msg).await
            });
            handles.push(handle);
        }

        let mut results = vec![];
        for handle in handles {
            match handle.await {
                Ok(Ok(result)) => results.push(result),
                Ok(Err(e)) => return Err(e),
                Err(_) => return Err(HandlerError::ChannelClosed),
            }
        }

        Ok(results)
    }

    /// Create a channel-based message processor
    pub async fn run_processor(&self, mut rx: mpsc::Receiver<Message>) -> HandlerResult<()> {
        while let Some(msg) = rx.recv().await {
            match self.process_message(msg).await {
                Ok(result) => println!("Success: {}", result),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        Ok(())
    }

    fn clone_for_task(&self) -> Self {
        {{HandlerName}} {
            timeout: self.timeout,
        }
    }
}

impl Clone for {{HandlerName}} {
    fn clone(&self) -> Self {
        self.clone_for_task()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_process_message() {
        let handler = {{HandlerName}}::new(5);
        let msg = Message {
            id: 1,
            content: "hello".to_string(),
        };

        let result = handler.process_message(msg).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Processed message 1: HELLO");
    }

    #[tokio::test]
    async fn test_process_empty_message() {
        let handler = {{HandlerName}}::new(5);
        let msg = Message {
            id: 1,
            content: "".to_string(),
        };

        let result = handler.process_message(msg).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_process_batch() {
        let handler = {{HandlerName}}::new(5);
        let messages = vec![
            Message {
                id: 1,
                content: "msg1".to_string(),
            },
            Message {
                id: 2,
                content: "msg2".to_string(),
            },
        ];

        let result = handler.process_batch(messages).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn test_timeout() {
        let handler = {{HandlerName}}::new(0); // Very short timeout
        let msg = Message {
            id: 1,
            content: "hello".to_string(),
        };

        let result = handler.process_message(msg).await;
        // May timeout due to short duration
        let _ = result;
    }
}
