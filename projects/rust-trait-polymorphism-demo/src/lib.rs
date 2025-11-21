//! Trait-Based Polymorphism Demo
//!
//! This library demonstrates trait-based design patterns in Rust, showing how to use
//! traits for polymorphism instead of inheritance. It includes examples of:
//!
//! - Generic trait implementations (compile-time polymorphism)
//! - Trait objects (runtime polymorphism)
//! - Trait bounds and associated types
//! - Strategy pattern using traits
//!
//! # Examples
//!
//! ```
//! use rust_trait_polymorphism_demo::{Logger, ConsoleLogger, FileLogger};
//!
//! let console = ConsoleLogger;
//! console.log("Hello from console");
//!
//! let file = FileLogger::new("app.log");
//! file.log("Hello from file");
//! ```

/// Core trait for logging implementations
pub trait Logger {
    /// Log a message
    fn log(&self, message: &str);
}

/// Console logger implementation
pub struct ConsoleLogger;

impl Logger for ConsoleLogger {
    fn log(&self, message: &str) {
        println!("[CONSOLE] {}", message);
    }
}

/// File logger implementation
pub struct FileLogger {
    path: String,
}

impl FileLogger {
    /// Create a new file logger
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
        }
    }
}

impl Logger for FileLogger {
    fn log(&self, message: &str) {
        println!("[FILE:{}] {}", self.path, message);
    }
}

/// Buffered logger that collects messages
pub struct BufferedLogger {
    messages: Vec<String>,
}

impl BufferedLogger {
    /// Create a new buffered logger
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
        }
    }

    /// Get all collected messages
    pub fn messages(&self) -> &[String] {
        &self.messages
    }
}

impl Default for BufferedLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl Logger for BufferedLogger {
    fn log(&self, message: &str) {
        // Note: This would need interior mutability in real code
        // For demo purposes, we show the pattern
        println!("[BUFFERED] {}", message);
    }
}

/// Generic function using trait bounds (compile-time polymorphism)
pub fn log_with_generic<L: Logger>(logger: &L, message: &str) {
    logger.log(message);
}

/// Function using trait objects (runtime polymorphism)
pub fn log_with_trait_object(logger: &dyn Logger, message: &str) {
    logger.log(message);
}

/// Trait for data processors
pub trait DataProcessor {
    type Input;
    type Output;

    /// Process input data
    fn process(&self, input: Self::Input) -> Self::Output;
}

/// String processor that converts to uppercase
pub struct UppercaseProcessor;

impl DataProcessor for UppercaseProcessor {
    type Input = String;
    type Output = String;

    fn process(&self, input: Self::Input) -> Self::Output {
        input.to_uppercase()
    }
}

/// String processor that reverses text
pub struct ReverseProcessor;

impl DataProcessor for ReverseProcessor {
    type Input = String;
    type Output = String;

    fn process(&self, input: Self::Input) -> Self::Output {
        input.chars().rev().collect()
    }
}

/// Numeric processor that doubles values
pub struct DoubleProcessor;

impl DataProcessor for DoubleProcessor {
    type Input = i32;
    type Output = i32;

    fn process(&self, input: Self::Input) -> Self::Output {
        input * 2
    }
}

/// Strategy pattern: different sorting strategies
pub trait SortStrategy {
    /// Sort a vector of integers
    fn sort(&self, data: &mut [i32]);
}

/// Bubble sort strategy
pub struct BubbleSort;

impl SortStrategy for BubbleSort {
    fn sort(&self, data: &mut [i32]) {
        let n = data.len();
        for i in 0..n {
            for j in 0..n - i - 1 {
                if data[j] > data[j + 1] {
                    data.swap(j, j + 1);
                }
            }
        }
    }
}

/// Quick sort strategy
pub struct QuickSort;

impl QuickSort {
    fn partition(data: &mut [i32], low: usize, high: usize) -> usize {
        let pivot = data[high];
        let mut i = low;

        for j in low..high {
            if data[j] < pivot {
                data.swap(i, j);
                i += 1;
            }
        }
        data.swap(i, high);
        i
    }

    fn quicksort_impl(data: &mut [i32], low: usize, high: usize) {
        if low < high {
            let pi = Self::partition(data, low, high);
            if pi > 0 {
                Self::quicksort_impl(data, low, pi - 1);
            }
            Self::quicksort_impl(data, pi + 1, high);
        }
    }
}

impl SortStrategy for QuickSort {
    fn sort(&self, data: &mut [i32]) {
        if data.is_empty() {
            return;
        }
        let high = data.len() - 1;
        Self::quicksort_impl(data, 0, high);
    }
}

/// Sorter that uses a strategy
pub struct Sorter<S: SortStrategy> {
    strategy: S,
}

impl<S: SortStrategy> Sorter<S> {
    /// Create a new sorter with the given strategy
    pub fn new(strategy: S) -> Self {
        Self { strategy }
    }

    /// Sort data using the strategy
    pub fn sort(&self, data: &mut [i32]) {
        self.strategy.sort(data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_logger() {
        let logger = ConsoleLogger;
        logger.log("test message");
    }

    #[test]
    fn test_file_logger() {
        let logger = FileLogger::new("test.log");
        logger.log("test message");
    }

    #[test]
    fn test_generic_logger() {
        let logger = ConsoleLogger;
        log_with_generic(&logger, "generic test");
    }

    #[test]
    fn test_trait_object_logger() {
        let logger: Box<dyn Logger> = Box::new(ConsoleLogger);
        log_with_trait_object(&*logger, "trait object test");
    }

    #[test]
    fn test_uppercase_processor() {
        let processor = UppercaseProcessor;
        let result = processor.process("hello".to_string());
        assert_eq!(result, "HELLO");
    }

    #[test]
    fn test_reverse_processor() {
        let processor = ReverseProcessor;
        let result = processor.process("hello".to_string());
        assert_eq!(result, "olleh");
    }

    #[test]
    fn test_double_processor() {
        let processor = DoubleProcessor;
        let result = processor.process(5);
        assert_eq!(result, 10);
    }

    #[test]
    fn test_bubble_sort() {
        let sorter = Sorter::new(BubbleSort);
        let mut data = vec![5, 2, 8, 1, 9];
        sorter.sort(&mut data);
        assert_eq!(data, vec![1, 2, 5, 8, 9]);
    }

    #[test]
    fn test_quick_sort() {
        let sorter = Sorter::new(QuickSort);
        let mut data = vec![5, 2, 8, 1, 9];
        sorter.sort(&mut data);
        assert_eq!(data, vec![1, 2, 5, 8, 9]);
    }
}
