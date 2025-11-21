//! Microservice Worker Demo
//!
//! This library demonstrates async task processing patterns for microservices.

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

#[derive(Error, Debug)]
pub enum WorkerError {
    #[error("Task failed: {0}")]
    TaskFailed(String),
    #[error("Worker shutdown")]
    WorkerShutdown,
}

/// Task to be processed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub name: String,
    pub data: String,
}

/// Task result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: u64,
    pub success: bool,
    pub result: String,
}

/// Worker trait for processing tasks
#[async_trait::async_trait]
pub trait TaskProcessor: Send + Sync {
    async fn process(&self, task: &Task) -> Result<String, WorkerError>;
}

/// Example processor: uppercase
pub struct UppercaseProcessor;

#[async_trait::async_trait]
impl TaskProcessor for UppercaseProcessor {
    async fn process(&self, task: &Task) -> Result<String, WorkerError> {
        // Simulate async work
        sleep(Duration::from_millis(100)).await;
        Ok(format!("Uppercase: {}", task.data.to_uppercase()))
    }
}

/// Example processor: reverse
pub struct ReverseProcessor;

#[async_trait::async_trait]
impl TaskProcessor for ReverseProcessor {
    async fn process(&self, task: &Task) -> Result<String, WorkerError> {
        // Simulate async work
        sleep(Duration::from_millis(100)).await;
        Ok(format!(
            "Reversed: {}",
            task.data.chars().rev().collect::<String>()
        ))
    }
}

/// Worker that processes tasks from a queue
pub struct Worker {
    processor: Arc<dyn TaskProcessor>,
    rx: mpsc::UnboundedReceiver<Task>,
    tx_result: mpsc::UnboundedSender<TaskResult>,
}

impl Worker {
    pub fn new(
        processor: Arc<dyn TaskProcessor>,
        rx: mpsc::UnboundedReceiver<Task>,
        tx_result: mpsc::UnboundedSender<TaskResult>,
    ) -> Self {
        Self {
            processor,
            rx,
            tx_result,
        }
    }

    pub async fn run(mut self) {
        while let Some(task) = self.rx.recv().await {
            match self.processor.process(&task).await {
                Ok(result) => {
                    let task_result = TaskResult {
                        task_id: task.id,
                        success: true,
                        result,
                    };
                    let _ = self.tx_result.send(task_result);
                }
                Err(e) => {
                    let task_result = TaskResult {
                        task_id: task.id,
                        success: false,
                        result: e.to_string(),
                    };
                    let _ = self.tx_result.send(task_result);
                }
            }
        }
    }
}

/// Task queue for distributing work
pub struct TaskQueue {
    tx: mpsc::UnboundedSender<Task>,
}

impl TaskQueue {
    pub fn new() -> (Self, mpsc::UnboundedReceiver<Task>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (Self { tx }, rx)
    }

    pub fn submit(&self, task: Task) -> Result<(), WorkerError> {
        self.tx
            .send(task)
            .map_err(|_| WorkerError::WorkerShutdown)
    }
}

impl Default for TaskQueue {
    fn default() -> Self {
        Self::new().0
    }
}

/// Result collector
pub struct ResultCollector {
    rx: mpsc::UnboundedReceiver<TaskResult>,
}

impl ResultCollector {
    pub fn new() -> (mpsc::UnboundedSender<TaskResult>, Self) {
        let (tx, rx) = mpsc::unbounded_channel();
        (tx, Self { rx })
    }

    pub async fn collect(&mut self) -> Option<TaskResult> {
        self.rx.recv().await
    }
}

impl Default for ResultCollector {
    fn default() -> Self {
        Self::new().1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_uppercase_processor() {
        let processor = UppercaseProcessor;
        let task = Task {
            id: 1,
            name: "test".to_string(),
            data: "hello".to_string(),
        };

        let result = processor.process(&task).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains("HELLO"));
    }

    #[tokio::test]
    async fn test_task_queue() {
        let (queue, rx) = TaskQueue::new();
        let task = Task {
            id: 1,
            name: "test".to_string(),
            data: "hello".to_string(),
        };

        assert!(queue.submit(task).is_ok());

        let mut rx = rx;
        let received = rx.recv().await;
        assert!(received.is_some());
    }

    #[tokio::test]
    async fn test_worker_processing() {
        let (queue, rx) = TaskQueue::new();
        let (tx_result, mut collector) = ResultCollector::new();

        let processor = Arc::new(UppercaseProcessor);
        let worker = Worker::new(processor, rx, tx_result);

        let worker_task = tokio::spawn(worker.run());

        let task = Task {
            id: 1,
            name: "test".to_string(),
            data: "hello".to_string(),
        };

        queue.submit(task).unwrap();

        let result = tokio::time::timeout(Duration::from_secs(1), collector.collect())
            .await
            .unwrap();

        assert!(result.is_some());
        let result = result.unwrap();
        assert!(result.success);

        drop(queue);
        let _ = worker_task.await;
    }
}
