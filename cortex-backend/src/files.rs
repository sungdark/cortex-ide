use anyhow::Result;
use std::path::Path;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct DirEntry {
    pub path: std::path::PathBuf,
    pub is_dir: bool,
    pub size: u64,
}

pub struct FileSystem;

impl FileSystem {
    pub fn new() -> Self {
        FileSystem
    }

    pub async fn read_file(path: &Path) -> Result<String> {
        let content = fs::read_to_string(path).await?;
        Ok(content)
    }

    pub async fn write_file(path: &Path, content: &str) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await?;
        }
        let mut file = fs::File::create(path).await?;
        file.write_all(content.as_bytes()).await?;
        file.flush().await?;
        Ok(())
    }

    pub async fn list_dir(path: &Path) -> Result<Vec<DirEntry>> {
        let mut entries = Vec::new();
        for entry in WalkDir::new(path).max_depth(1).into_iter().skip(1) {
            let entry = entry?;
            let metadata = entry.metadata()?;
            entries.push(DirEntry {
                path: entry.path().to_path_buf(),
                is_dir: entry.file_type().is_dir(),
                size: metadata.len(),
            });
        }
        Ok(entries)
    }

    pub async fn create_dir(path: &Path) -> Result<()> {
        fs::create_dir_all(path).await?;
        Ok(())
    }

    pub async fn remove_file(path: &Path) -> Result<()> {
        fs::remove_file(path).await?;
        Ok(())
    }

    pub async fn remove_dir(path: &Path) -> Result<()> {
        fs::remove_dir_all(path).await?;
        Ok(())
    }

    pub async fn copy(src: &Path, dst: &Path) -> Result<()> {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).await?;
        }
        fs::copy(src, dst).await?;
        Ok(())
    }

    pub async fn move_file(src: &Path, dst: &Path) -> Result<()> {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).await?;
        }
        fs::rename(src, dst).await?;
        Ok(())
    }

    pub async fn exists(path: &Path) -> bool {
        fs::try_exists(path).await.unwrap_or(false)
    }

    pub async fn metadata(path: &Path) -> Result<std::fs::Metadata> {
        let metadata = fs::metadata(path).await?;
        Ok(metadata)
    }
}

impl Default for FileSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_write_and_read_file() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        
        FileSystem::write_file(&file_path, "hello world").await.unwrap();
        let content = FileSystem::read_file(&file_path).await.unwrap();
        
        assert_eq!(content, "hello world");
    }

    #[tokio::test]
    async fn test_create_and_list_dir() {
        let dir = tempdir().unwrap();
        let subdir = dir.path().join("subdir");
        
        FileSystem::create_dir(&subdir).await.unwrap();
        
        let entries = FileSystem::list_dir(dir.path()).await.unwrap();
        assert_eq!(entries.len(), 1);
        assert!(entries[0].is_dir);
    }

    #[tokio::test]
    async fn test_copy_file() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("src.txt");
        let dst = dir.path().join("dst.txt");
        
        FileSystem::write_file(&src, "content").await.unwrap();
        FileSystem::copy(&src, &dst).await.unwrap();
        
        let content = FileSystem::read_file(&dst).await.unwrap();
        assert_eq!(content, "content");
    }

    #[tokio::test]
    async fn test_move_file() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("src.txt");
        let dst = dir.path().join("dst.txt");
        
        FileSystem::write_file(&src, "content").await.unwrap();
        FileSystem::move_file(&src, &dst).await.unwrap();
        
        assert!(!FileSystem::exists(&src).await);
        let content = FileSystem::read_file(&dst).await.unwrap();
        assert_eq!(content, "content");
    }
}
