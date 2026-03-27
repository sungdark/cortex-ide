use std::io::Read;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct PtyReader {
    reader: Arc<Mutex<Box<dyn Read + Send>>>,
}

impl PtyReader {
    pub fn new(reader: Box<dyn Read + Send>) -> Self {
        Self {
            reader: Arc::new(Mutex::new(reader)),
        }
    }

    pub async fn read(&self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut reader = self.reader.lock().await;
        reader.read(buf)
    }

    pub async fn read_exact(&self, buf: &mut [u8]) -> std::io::Result<()> {
        let mut reader = self.reader.lock().await;
        reader.read_exact(buf)
    }

    pub fn clone_reader(&self) -> Arc<Mutex<Box<dyn Read + Send>>> {
        Arc::clone(&self.reader)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_pty_reader_creation() {
        let cursor = Box::new(Cursor::new(b"test data".to_vec()));
        let reader = PtyReader::new(cursor);
        let _ = reader.clone_reader();
    }

    #[tokio::test]
    async fn test_pty_reader_read() {
        let cursor = Box::new(Cursor::new(b"hello".to_vec()));
        let reader = PtyReader::new(cursor);
        let mut buf = [0u8; 10];
        let n = reader.read(&mut buf).await.unwrap();
        assert!(n > 0);
    }
}
