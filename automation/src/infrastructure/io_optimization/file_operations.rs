//! Optimized File Operations
//!
//! Provides a wrapper around standard file operations that uses the IOOptimizer
//! for buffering and batching to reduce system calls and improve performance.

use super::optimizer::IOOptimizer;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Optimized file operations handler
pub struct OptimizedFileOperations {
    optimizer: Arc<parking_lot::Mutex<IOOptimizer>>,
}

impl OptimizedFileOperations {
    /// Creates a new optimized file operations handler
    pub fn new(optimizer: Arc<parking_lot::Mutex<IOOptimizer>>) -> Self {
        Self { optimizer }
    }

    /// Writes data to a file using the optimizer's buffering
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to write
    /// * `data` - Data to write
    ///
    /// # Errors
    ///
    /// Returns an error if the write operation fails.
    pub fn write_file<P: AsRef<Path>>(&self, path: P, data: &[u8]) -> io::Result<()> {
        let path = path.as_ref().to_path_buf();
        let data = data.to_vec();

        self.optimizer.lock().queue_write(path, data)
    }

    /// Reads data from a file
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to read
    ///
    /// # Errors
    ///
    /// Returns an error if the read operation fails.
    pub fn read_file<P: AsRef<Path>>(&self, path: P) -> io::Result<Vec<u8>> {
        let path = path.as_ref();
        std::fs::read(path)
    }

    /// Performs batch read operations on multiple files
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
    pub fn batch_read_files<P: AsRef<Path>>(&self, paths: &[P]) -> io::Result<Vec<Vec<u8>>> {
        let paths: Vec<PathBuf> = paths.iter().map(|p| p.as_ref().to_path_buf()).collect();
        self.optimizer.lock().batch_reads(paths)
    }

    /// Flushes all pending write operations to disk
    ///
    /// # Errors
    ///
    /// Returns an error if any write operation fails.
    pub fn flush(&self) -> io::Result<()> {
        self.optimizer.lock().flush()
    }

    /// Gets the current buffer usage in bytes
    pub fn buffer_usage(&self) -> usize {
        self.optimizer.lock().buffer_usage()
    }

    /// Gets the maximum buffer capacity in bytes
    pub fn buffer_capacity(&self) -> usize {
        self.optimizer.lock().buffer_capacity()
    }

    /// Gets the number of operations currently in the buffer
    pub fn buffer_len(&self) -> usize {
        self.optimizer.lock().buffer_len()
    }

    /// Clears the buffer without flushing
    pub fn clear_buffer(&self) {
        self.optimizer.lock().clear_buffer()
    }

    /// Gets the current I/O statistics
    pub fn stats(&self) -> super::IOStats {
        self.optimizer.lock().stats().clone()
    }
}

impl Clone for OptimizedFileOperations {
    fn clone(&self) -> Self {
        Self {
            optimizer: Arc::clone(&self.optimizer),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_write_file() {
        let optimizer = Arc::new(parking_lot::Mutex::new(IOOptimizer::new(8192)));
        let ops = OptimizedFileOperations::new(optimizer);

        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        let result = ops.write_file(&file_path, b"test data");
        assert!(result.is_ok());

        // Flush to ensure data is written
        let flush_result = ops.flush();
        assert!(flush_result.is_ok());

        // Verify the file was written
        let content = std::fs::read(&file_path).unwrap();
        assert_eq!(content, b"test data");
    }

    #[test]
    fn test_read_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        // Write a test file
        std::fs::write(&file_path, b"test content").unwrap();

        let optimizer = Arc::new(parking_lot::Mutex::new(IOOptimizer::new(8192)));
        let ops = OptimizedFileOperations::new(optimizer);

        let content = ops.read_file(&file_path).unwrap();
        assert_eq!(content, b"test content");
    }

    #[test]
    fn test_batch_read_files() {
        let temp_dir = TempDir::new().unwrap();

        let file1 = temp_dir.path().join("file1.txt");
        let file2 = temp_dir.path().join("file2.txt");

        std::fs::write(&file1, b"content1").unwrap();
        std::fs::write(&file2, b"content2").unwrap();

        let optimizer = Arc::new(parking_lot::Mutex::new(IOOptimizer::new(8192)));
        let ops = OptimizedFileOperations::new(optimizer);

        let results = ops.batch_read_files(&[&file1, &file2]).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0], b"content1");
        assert_eq!(results[1], b"content2");
    }

    #[test]
    fn test_buffer_management() {
        let optimizer = Arc::new(parking_lot::Mutex::new(IOOptimizer::new(8192)));
        let ops = OptimizedFileOperations::new(optimizer);

        assert_eq!(ops.buffer_len(), 0);
        assert_eq!(ops.buffer_usage(), 0);

        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        ops.write_file(&file_path, b"test data").unwrap();
        assert_eq!(ops.buffer_len(), 1);
        assert!(ops.buffer_usage() > 0);

        ops.clear_buffer();
        assert_eq!(ops.buffer_len(), 0);
        assert_eq!(ops.buffer_usage(), 0);
    }

    #[test]
    fn test_stats_tracking() {
        let optimizer = Arc::new(parking_lot::Mutex::new(IOOptimizer::new(8192)));
        let ops = OptimizedFileOperations::new(optimizer);

        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        ops.write_file(&file_path, b"test data").unwrap();
        ops.flush().unwrap();

        let stats = ops.stats();
        assert!(stats.total_operations > 0);
    }
}
