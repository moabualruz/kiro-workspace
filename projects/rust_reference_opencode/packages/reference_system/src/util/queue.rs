use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::{Mutex, Notify};

pub struct AsyncQueue<T> {
    queue: Arc<Mutex<VecDeque<T>>>,
    notify: Arc<Notify>,
}

impl<T> AsyncQueue<T>
where
    T: Send + 'static,
{
    pub fn new() -> Self {
        AsyncQueue {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            notify: Arc::new(Notify::new()),
        }
    }

    pub async fn push(&self, item: T) {
        let mut queue = self.queue.lock().await;
        queue.push_back(item);
        drop(queue);
        self.notify.notify_one();
    }

    pub async fn next(&self) -> T {
        loop {
            let mut queue = self.queue.lock().await;
            if let Some(item) = queue.pop_front() {
                return item;
            }
            drop(queue);

            self.notify.notified().await;
        }
    }

    pub fn iter(&self) -> AsyncQueueIter<T> {
        AsyncQueueIter {
            queue: Arc::clone(&self.queue),
            notify: Arc::clone(&self.notify),
        }
    }
}

pub struct AsyncQueueIter<T> {
    queue: Arc<Mutex<VecDeque<T>>>,
    notify: Arc<Notify>,
}

impl<T> AsyncQueueIter<T>
where
    T: Send + 'static,
{
    pub async fn next(&mut self) -> Option<T> {
        loop {
            let mut queue = self.queue.lock().await;
            if let Some(item) = queue.pop_front() {
                return Some(item);
            }
            drop(queue);

            self.notify.notified().await;
        }
    }
}

pub async fn work<T, F, Fut>(
    concurrency: usize,
    items: Vec<T>,
    func: F,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
where
    T: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + Clone + 'static,
    Fut: std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send,
{
    let pending = Arc::new(Mutex::new(items));
    let mut handles = vec![];

    for _ in 0..concurrency {
        let pending_clone = Arc::clone(&pending);
        let func_clone = func.clone();

        let handle = tokio::spawn(async move {
            loop {
                let item = {
                    let mut pending_lock = pending_clone.lock().await;
                    pending_lock.pop()
                };

                match item {
                    Some(item) => {
                        if let Err(e) = func_clone(item).await {
                            eprintln!("Error in work function: {}", e);
                        }
                    }
                    None => break,
                }
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.await?;
    }

    Ok(())
}
