use rust_microservice_worker_demo::{
    ResultCollector, Task, TaskQueue, UppercaseProcessor, Worker,
};
use std::sync::Arc;
use tokio::time::Duration;

#[tokio::main]
async fn main() {
    println!("=== Microservice Worker Demo ===\n");

    // Create task queue and result collector
    let (queue, task_rx) = TaskQueue::new();
    let (result_tx, mut collector) = ResultCollector::new();

    // Create worker with processor
    let processor = Arc::new(UppercaseProcessor);
    let worker = Worker::new(processor, task_rx, result_tx);

    // Spawn worker task
    let worker_handle = tokio::spawn(worker.run());

    // Submit tasks
    println!("Submitting tasks...");
    for i in 1..=5 {
        let task = Task {
            id: i,
            name: format!("task-{}", i),
            data: format!("hello {}", i),
        };
        queue.submit(task).expect("Failed to submit task");
    }

    // Collect results
    println!("Collecting results...\n");
    for _ in 0..5 {
        match tokio::time::timeout(Duration::from_secs(2), collector.collect()).await {
            Ok(Some(result)) => {
                println!(
                    "Task {}: {} - {}",
                    result.task_id,
                    if result.success { "✓" } else { "✗" },
                    result.result
                );
            }
            Ok(None) => println!("No more results"),
            Err(_) => println!("Timeout waiting for result"),
        }
    }

    // Shutdown worker
    drop(queue);
    let _ = worker_handle.await;

    println!("\n=== Demo Complete ===");
}
