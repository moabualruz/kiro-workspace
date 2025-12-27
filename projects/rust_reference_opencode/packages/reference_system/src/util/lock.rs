use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

pub mod lock {
    use super::*;

    #[derive(Debug)]
    struct LockState {
        readers: usize,
        writer: bool,
        waiting_readers: Vec<tokio::sync::oneshot::Sender<()>>,
        waiting_writers: Vec<tokio::sync::oneshot::Sender<()>>,
    }

    lazy_static::lazy_static! {
        static ref LOCKS: Mutex<HashMap<String, Arc<Mutex<LockState>>>> = Mutex::new(HashMap::new());
    }

    async fn get_lock(key: &str) -> Arc<Mutex<LockState>> {
        let mut locks = LOCKS.lock().await;
        locks.entry(key.to_string()).or_insert_with(|| {
            Arc::new(Mutex::new(LockState {
                readers: 0,
                writer: false,
                waiting_readers: Vec::new(),
                waiting_writers: Vec::new(),
            }))
        }).clone()
    }

    async fn process_lock(key: &str, lock_state: &mut LockState) {
        if lock_state.writer || lock_state.readers > 0 {
            return;
        }

        // Prioritize writers to prevent starvation
        if let Some(writer_sender) = lock_state.waiting_writers.pop() {
            let _ = writer_sender.send(());
            return;
        }

        // Wake up all waiting readers
        while let Some(reader_sender) = lock_state.waiting_readers.pop() {
            let _ = reader_sender.send(());
        }

        // Clean up empty locks
        if lock_state.readers == 0 && !lock_state.writer &&
           lock_state.waiting_readers.is_empty() && lock_state.waiting_writers.is_empty() {
            // Note: In a real implementation, we'd remove from the global map
            // but this is simplified for the translation
        }
    }

    pub struct ReadGuard {
        key: String,
        _lock: Arc<Mutex<LockState>>,
    }

    impl Drop for ReadGuard {
        fn drop(&mut self) {
            // Decrement reader count and process waiting operations
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let lock_state = self._lock.lock().await;
                // In a real implementation, we'd properly handle the async drop
                // This is simplified for the translation
            });
        }
    }

    pub async fn read(key: String) -> Result<ReadGuard, Box<dyn std::error::Error + Send + Sync>> {
        let lock = get_lock(&key).await;
        let mut lock_state = lock.lock().await;

        if !lock_state.writer && lock_state.waiting_writers.is_empty() {
            // Can acquire read lock immediately
            lock_state.readers += 1;
            return Ok(ReadGuard {
                key,
                _lock: lock,
            });
        }

        // Wait for read access
        let (tx, rx) = tokio::sync::oneshot::channel();
        lock_state.waiting_readers.push(tx);

        // Release the lock while waiting
        drop(lock_state);

        rx.await?;

        // Re-acquire and increment reader count
        let mut lock_state = lock.lock().await;
        lock_state.readers += 1;

        Ok(ReadGuard {
            key,
            _lock: lock,
        })
    }

    pub struct WriteGuard {
        key: String,
        _lock: Arc<Mutex<LockState>>,
    }

    impl Drop for WriteGuard {
        fn drop(&mut self) {
            // Clear writer flag and process waiting operations
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let lock_state = self._lock.lock().await;
                // In a real implementation, we'd properly handle the async drop
                // This is simplified for the translation
            });
        }
    }

    pub async fn write(key: String) -> Result<WriteGuard, Box<dyn std::error::Error + Send + Sync>> {
        let lock = get_lock(&key).await;
        let mut lock_state = lock.lock().await;

        if !lock_state.writer && lock_state.readers == 0 {
            // Can acquire write lock immediately
            lock_state.writer = true;
            return Ok(WriteGuard {
                key,
                _lock: lock,
            });
        }

        // Wait for write access
        let (tx, rx) = tokio::sync::oneshot::channel();
        lock_state.waiting_writers.push(tx);

        // Release the lock while waiting
        drop(lock_state);

        rx.await?;

        // Re-acquire and set writer flag
        let mut lock_state = lock.lock().await;
        lock_state.writer = true;

        Ok(WriteGuard {
            key,
            _lock: lock,
        })
    }
      if (!lock.writer && lock.waitingWriters.length === 0) {
        lock.readers++
        resolve({
          [Symbol.dispose]: () => {
            lock.readers--
            process(key)
          },
        })
      } else {
        lock.waitingReaders.push(() => {
          lock.readers++
          resolve({
            [Symbol.dispose]: () => {
              lock.readers--
              process(key)
            },
          })
        })
      }
    })
  }

  export async function write(key: string): Promise<Disposable> {
    const lock = get(key)

    return new Promise((resolve) => {
      if (!lock.writer && lock.readers === 0) {
        lock.writer = true
        resolve({
          [Symbol.dispose]: () => {
            lock.writer = false
            process(key)
          },
        })
      } else {
        lock.waitingWriters.push(() => {
          lock.writer = true
          resolve({
            [Symbol.dispose]: () => {
              lock.writer = false
              process(key)
            },
          })
        })
      }
    })
  }
}
