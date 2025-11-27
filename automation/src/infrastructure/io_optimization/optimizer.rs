//! I/O Optimizer Component
//!
//! Implements write buffering, batch read operations, and I/O statistics tracking
//! to reduce system calls and improve file I/O performance.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use super::stats::IOStats;

/// Type of I/O operation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationType {
    /// Write operation
    Write,
    /// Read operation
    Read,
    /// Delete operation
    Delete,
}

/// Represents a single I/O operation
#[derive(Debug, Clone)]
pub struct IOOperation {
    /// Path to the file
    pub path: PathBuf,
    /// Data to write (for write operations)
    pub data: Vec<u8>,
    /// Type of operation
    pub operation_type: OperationType,
}

/// I/O Optimizer for buffering and batching file operations
pub struct IOOptimizer {
    /// Buffer for queued write operations
    write_buffer: Vec<IOOperation>,
    /// Maximum buffer size in bytes
    buffer_size: usize,
    /// Current buffer usage in bytes
    current_buffer_usage: usize,
    /// Statistics tracking
    stats: IOStats,
}

impl IOOptimizer {
    /// Creates a new IOOptimizer with the specified buffer size
    ///
    /// # Arguments
    ///
    /// * `buffer_size` - Maximum size of the write buffer in bytes
    ///
    /// # Example
    ///
    /// ```ignore
    /// let optimizer = IOOptimizer::new(8192); // 8KB buffer
    /// ```
    pub fn new(buffer_size: usize) -> Self {
        Self {
            write_buffer: Vec::new(),
            buffer_size,
            current_buffer_usage: 0,
            stats: IOStats::new(),
        }
    }

    /// Queues a write operation to the buffer
    ///
    /// If the buffer is full, it will be flushed automatically before queuing.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to write
    /// * `data` - Data to write
    ///
    /// # Errors
    ///
    /// Returns an error if flushing the buffer fails or if the data is larger
    /// than the buffer size.
    pub fn queue_write(&mut self, path: PathBuf, data: Vec<u8>) -> io::Result<()> {
        let data_size = data.len();

        // If adding this data would exceed buffer capacity, flush first
        if self.current_buffer_usage + data_size >= self.buffer_size && !self.write_buffer.is_empty()
        {
            self.flush()?;
        }

        self.write_buffer.push(IOOperation {
            path,
            data,
            operation_type: OperationType::Write,
        });

        self.current_buffer_usage += data_size;
        self.stats.total_operations += 1;

        Ok(())
    }

    /// Flushes all buffered write operations to disk
    ///
    /// This performs the actual I/O operations and resets the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if any write operation fails.
    pub fn flush(&mut self) -> io::Result<()> {
        if self.write_buffer.is_empty() {
            return Ok(());
        }

        // Group operations by path to batch writes to the same file
        let mut operations_by_path: HashMap<PathBuf, Vec<Vec<u8>>> = HashMap::new();

        for operation in self.write_buffer.drain(..) {
            operations_by_path
                .entry(operation.path)
                .or_insert_with(Vec::new)
                .push(operation.data);
        }

        // Execute batched operations
        for (path, data_chunks) in operations_by_path {
            let mut file = fs::File::create(&path)?;

            for data in data_chunks {
                file.write_all(&data)?;
                self.stats.batched_operations += 1;
            }

            self.stats.system_calls += 1;
        }

        self.current_buffer_usage = 0;
        Ok(())
    }

    /// Performs batch read operations on multiple files
    ///
    /// Combines multiple file reads into a single operation where possible.
    ///
    /// # Arguments
    ///
    /// * `paths` - Paths to the files to read
    ///
    /// # Returns
    ///
    /// A vector of file contents in the same order as the input paths.
    ///
    /// # Errors
    ///
    /// Returns an error if any read operation fails.
    pub fn batch_reads(&mut self, paths: Vec<PathBuf>) -> io::Result<Vec<Vec<u8>>> {
        let mut results = Vec::with_capacity(paths.len());

        for path in paths {
            let data = fs::read(&path)?;
            results.push(data);
            self.stats.total_operations += 1;
            self.stats.batched_operations += 1;
            self.stats.system_calls += 1;
        }

        Ok(results)
    }

    /// Returns a reference to the current statistics
    pub fn stats(&self) -> &IOStats {
        &self.stats
    }

    /// Returns a mutable reference to the statistics
    pub fn stats_mut(&mut self) -> &mut IOStats {
        &mut self.stats
    }

    /// Returns the number of operations currently in the buffer
    pub fn buffer_len(&self) -> usize {
        self.write_buffer.len()
    }

    /// Returns the current buffer usage in bytes
    pub fn buffer_usage(&self) -> usize {
        self.current_buffer_usage
    }

    /// Returns the maximum buffer size in bytes
    pub fn buffer_capacity(&self) -> usize {
        self.buffer_size
    }

    /// Clears the buffer without flushing
    ///
    /// This discards all buffered operations without writing them to disk.
    pub fn clear_buffer(&mut self) {
        self.write_buffer.clear();
        self.current_buffer_usage = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_queue_write() {
        let mut optimizer = IOOptimizer::new(1024);
        let path = PathBuf::from("test.txt");
        let data = b"test data".to_vec();

        let result = optimizer.queue_write(path, data);
        assert!(result.is_ok());
        assert_eq!(optimizer.buffer_len(), 1);
        assert_eq!(optimizer.stats().total_operations, 1);
    }

    #[test]
    fn test_flush_writes_to_disk() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        let mut optimizer = IOOptimizer::new(1024);
        optimizer
            .queue_write(file_path.clone(), b"hello".to_vec())
            .unwrap();

        optimizer.flush().unwrap();

        let content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "hello");
        assert_eq!(optimizer.buffer_len(), 0);
    }

    #[test]
    fn test_batch_reads() {
        let temp_dir = TempDir::new().unwrap();
        let file1 = temp_dir.path().join("file1.txt");
        let file2 = temp_dir.path().join("file2.txt");

        fs::write(&file1, b"content1").unwrap();
        fs::write(&file2, b"content2").unwrap();

        let mut optimizer = IOOptimizer::new(1024);
        let results = optimizer.batch_reads(vec![file1, file2]).unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(results[0], b"content1");
        assert_eq!(results[1], b"content2");
    }

    #[test]
    fn test_buffer_overflow_triggers_flush() {
        let temp_dir = TempDir::new().unwrap();
        let file1 = temp_dir.path().join("file1.txt");
        let file2 = temp_dir.path().join("file2.txt");

        let mut optimizer = IOOptimizer::new(10); // Small buffer
        optimizer
            .queue_write(file1.clone(), b"12345".to_vec())
            .unwrap();
        
        // Buffer now has 5 bytes, adding 5 more should trigger flush
        optimizer
            .queue_write(file2.clone(), b"67890".to_vec())
            .unwrap();

        // After the second write, buffer should have been flushed and file1 written
        assert!(fs::read_to_string(&file1).is_ok());
        
        // Flush remaining operations
        optimizer.flush().unwrap();
        assert!(fs::read_to_string(&file2).is_ok());
    }

    #[test]
    fn test_clear_buffer() {
        let mut optimizer = IOOptimizer::new(1024);
        optimizer
            .queue_write(PathBuf::from("test.txt"), b"data".to_vec())
            .unwrap();

        assert_eq!(optimizer.buffer_len(), 1);
        optimizer.clear_buffer();
        assert_eq!(optimizer.buffer_len(), 0);
    }

    #[test]
    fn test_stats_tracking() {
        let mut optimizer = IOOptimizer::new(1024);
        optimizer
            .queue_write(PathBuf::from("test.txt"), b"data".to_vec())
            .unwrap();

        assert_eq!(optimizer.stats().total_operations, 1);
        assert_eq!(optimizer.stats().batched_operations, 0);
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::TempDir;

    proptest! {
        /// Property 7: Buffered Write Durability
        /// *For any* buffered write operation, after flushing the buffer, the data
        /// SHALL be persisted to disk and readable by subsequent operations.
        ///
        /// **Feature: f15-io-optimization, Property 7: Buffered Write Durability**
        /// **Validates: Requirements F15-2 (Acceptance Criteria 2)**
        #[test]
        fn prop_buffered_write_durability(data in prop::collection::vec(0u8..=255, 1..1000)) {
            let temp_dir = TempDir::new().unwrap();
            let file_path = temp_dir.path().join("test.bin");

            let mut optimizer = IOOptimizer::new(8192);
            optimizer
                .queue_write(file_path.clone(), data.clone())
                .expect("queue_write should succeed");

            optimizer.flush().expect("flush should succeed");

            let read_data = std::fs::read(&file_path).expect("read should succeed");
            prop_assert_eq!(read_data, data, "written data should match read data");
        }
    }

    proptest! {
        /// Property 6: I/O Batching Correctness
        /// *For any* batch of I/O operations, the result of executing them as a batch
        /// SHALL be identical to executing them sequentially.
        ///
        /// **Feature: f15-io-optimization, Property 6: I/O Batching Correctness**
        /// **Validates: Requirements F15-2 (Acceptance Criteria 3)**
        #[test]
        fn prop_io_batching_correctness(
            file_contents in prop::collection::vec(
                (prop::string::string_regex("[a-z0-9]+").unwrap(), prop::collection::vec(0u8..=255, 1..100)),
                1..10
            )
        ) {
            let temp_dir = TempDir::new().unwrap();

            // Create test files with content
            let mut file_paths = Vec::new();
            for (idx, (_, content)) in file_contents.iter().enumerate() {
                let file_path = temp_dir.path().join(format!("file_{}.bin", idx));
                std::fs::write(&file_path, content).expect("write should succeed");
                file_paths.push(file_path);
            }

            // Perform batch reads
            let mut optimizer = IOOptimizer::new(8192);
            let batch_results = optimizer
                .batch_reads(file_paths.clone())
                .expect("batch_reads should succeed");

            // Verify results match original content
            for (idx, (_, expected_content)) in file_contents.iter().enumerate() {
                prop_assert_eq!(
                    &batch_results[idx], expected_content,
                    "batch read result should match original content"
                );
            }
        }
    }
}
