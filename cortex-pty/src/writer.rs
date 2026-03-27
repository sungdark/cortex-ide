use std::io::Write;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct PtyWriter {
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
}

impl PtyWriter {
    pub fn new(writer: Box<dyn Write + Send>) -> Self {
        Self {
            writer: Arc::new(Mutex::new(writer)),
        }
    }

    pub async fn write(&self, data: &[u8]) -> std::io::Result<usize> {
        let mut writer = self.writer.lock().await;
        writer.write(data)
    }

    pub async fn write_all(&self, data: &[u8]) -> std::io::Result<()> {
        let mut writer = self.writer.lock().await;
        writer.write_all(data)
    }

    pub async fn write_str(&self, s: &str) -> std::io::Result<usize> {
        self.write(s.as_bytes()).await
    }

    pub async fn flush(&self) -> std::io::Result<()> {
        let mut writer = self.writer.lock().await;
        writer.flush()
    }

    pub fn clone_writer(&self) -> Arc<Mutex<Box<dyn Write + Send>>> {
        Arc::clone(&self.writer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_pty_writer_creation() {
        let cursor = Box::new(Cursor::new(Vec::new()));
        let writer = PtyWriter::new(cursor);
        let _ = writer.clone_writer();
    }

    #[tokio::test]
    async fn test_pty_writer_write() {
        let cursor = Box::new(Cursor::new(Vec::new()));
        let writer = PtyWriter::new(cursor);
        let n = writer.write(b"hello").await.unwrap();
        assert_eq!(n, 5);
    }

    #[tokio::test]
    async fn test_pty_writer_write_str() {
        let cursor = Box::new(Cursor::new(Vec::new()));
        let writer = PtyWriter::new(cursor);
        let n = writer.write_str("test").await.unwrap();
        assert_eq!(n, 4);
    }

    #[tokio::test]
    async fn test_pty_writer_flush() {
        let cursor = Box::new(Cursor::new(Vec::new()));
        let writer = PtyWriter::new(cursor);
        writer.flush().await.unwrap();
    }
}
