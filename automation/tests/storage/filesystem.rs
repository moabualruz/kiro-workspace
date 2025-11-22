#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_write_and_read() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        let content = b"Hello, World!";
        fs.write(&file_path, content).await.unwrap();

        let read_content = fs.read(&file_path).await.unwrap();
        assert_eq!(read_content, content);
    }

    #[tokio::test]
    async fn test_exists() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        assert!(!fs.exists(&file_path).await.unwrap());

        fs.write(&file_path, b"test").await.unwrap();
        assert!(fs.exists(&file_path).await.unwrap());
    }

    #[tokio::test]
    async fn test_delete() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        fs.write(&file_path, b"test").await.unwrap();
        assert!(fs.exists(&file_path).await.unwrap());

        fs.delete(&file_path).await.unwrap();
        assert!(!fs.exists(&file_path).await.unwrap());
    }

    #[tokio::test]
    async fn test_create_dir() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().join("subdir");

        fs.create_dir(&dir_path).await.unwrap();
        assert!(dir_path.exists());
    }

    #[tokio::test]
    async fn test_list_dir() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();

        fs.write(&temp_dir.path().join("file1.txt"), b"1")
            .await
            .unwrap();
        fs.write(&temp_dir.path().join("file2.txt"), b"2")
            .await
            .unwrap();

        let entries = fs.list_dir(temp_dir.path()).await.unwrap();
        assert_eq!(entries.len(), 2);
    }

    #[tokio::test]
    async fn test_atomic_write() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        fs.atomic_write(&file_path, b"atomic").await.unwrap();
        let content = fs.read(&file_path).await.unwrap();
        assert_eq!(content, b"atomic");
    }
}

