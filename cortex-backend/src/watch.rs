use anyhow::Result;
use crossbeam_channel::{bounded, Receiver, Sender};
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum FileEvent {
    Created(PathBuf),
    Modified(PathBuf),
    Deleted(PathBuf),
    Renamed { from: PathBuf, to: PathBuf },
}

pub struct FileWatcher {
    watcher: RecommendedWatcher,
    watched_paths: Arc<Mutex<Vec<PathBuf>>>,
}

impl FileWatcher {
    pub fn new() -> Result<Self> {
        Ok(Self {
            watcher: create_watcher()?,
            watched_paths: Arc::new(Mutex::new(Vec::new())),
        })
    }

    pub fn watch(&mut self, path: &std::path::Path) -> Result<Receiver<FileEvent>> {
        let (tx, rx): (Sender<FileEvent>, Receiver<FileEvent>) = bounded(1024);
        let tx_clone = tx.clone();

        self.watcher
            .configure(Config::default().with_poll_interval(Duration::from_millis(100)))?;

        let mut watcher =
            create_watcher_with_callback(move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    if let Some(file_event) = event_to_file_event(&event) {
                        let _ = tx_clone.send(file_event);
                    }
                }
            })?;

        let path_buf = path.to_path_buf();
        watcher.watch(path, RecursiveMode::Recursive)?;

        self.watched_paths.lock().push(path_buf);

        self.watcher = watcher;
        Ok(rx)
    }

    pub fn unwatch(&mut self, path: &std::path::Path) {
        let mut paths = self.watched_paths.lock();
        if let Some(pos) = paths.iter().position(|p| p == path) {
            paths.remove(pos);
        }
    }

    pub fn watched_paths(&self) -> Vec<PathBuf> {
        self.watched_paths.lock().clone()
    }
}

impl Default for FileWatcher {
    fn default() -> Self {
        Self::new().expect("Failed to create FileWatcher")
    }
}

fn create_watcher() -> Result<RecommendedWatcher> {
    let watcher = RecommendedWatcher::new(
        move |_res: Result<Event, notify::Error>| {},
        Config::default(),
    )?;
    Ok(watcher)
}

fn create_watcher_with_callback<F>(callback: F) -> Result<RecommendedWatcher>
where
    F: FnMut(Result<Event, notify::Error>) + Send + 'static,
{
    let watcher = RecommendedWatcher::new(callback, Config::default())?;
    Ok(watcher)
}

fn event_to_file_event(event: &Event) -> Option<FileEvent> {
    use notify::EventKind;

    match event.kind {
        EventKind::Create(_) => {
            if let Some(path) = event.paths.first() {
                Some(FileEvent::Created(path.clone()))
            } else {
                None
            }
        }
        EventKind::Modify(_) => {
            if let Some(path) = event.paths.first() {
                Some(FileEvent::Modified(path.clone()))
            } else {
                None
            }
        }
        EventKind::Remove(_) => {
            if let Some(path) = event.paths.first() {
                Some(FileEvent::Deleted(path.clone()))
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_watcher_creation() {
        let watcher = FileWatcher::new();
        assert!(watcher.is_ok());
    }

    #[test]
    fn test_watched_paths_empty() {
        let watcher = FileWatcher::new().unwrap();
        assert!(watcher.watched_paths().is_empty());
    }
}
