//! Events module
//!
//! Provides event system for app-wide notifications.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

pub type EventHandler = Arc<dyn Fn(&Event) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Event {
    FileChanged {
        path: String,
    },
    FileCreated {
        path: String,
    },
    FileDeleted {
        path: String,
    },
    GitStatus {
        branch: String,
        ahead: u32,
        behind: u32,
    },
    GitBranchChanged {
        from: String,
        to: String,
    },
    GitCommit {
        hash: String,
        message: String,
    },
    TerminalOpened {
        id: String,
    },
    TerminalClosed {
        id: String,
        exit_code: Option<i32>,
    },
    Editoropened {
        path: String,
    },
    EditorClosed {
        path: String,
    },
    EditorSaved {
        path: String,
    },
    SettingsChanged {
        key: String,
    },
    ThemeChanged {
        name: String,
    },
    WorkspaceOpened {
        path: String,
    },
    WorkspaceClosed,
    WindowFocused,
    WindowBlurred,
    AppReady,
    AppShutdown,
    Custom {
        name: String,
        data: BTreeMap<String, String>,
    },
}

impl Default for Event {
    fn default() -> Self {
        Self::AppReady
    }
}

impl Event {
    pub fn file_changed(path: impl Into<String>) -> Self {
        Self::FileChanged { path: path.into() }
    }

    pub fn file_created(path: impl Into<String>) -> Self {
        Self::FileCreated { path: path.into() }
    }

    pub fn file_deleted(path: impl Into<String>) -> Self {
        Self::FileDeleted { path: path.into() }
    }

    pub fn git_status(branch: impl Into<String>, ahead: u32, behind: u32) -> Self {
        Self::GitStatus {
            branch: branch.into(),
            ahead,
            behind,
        }
    }

    pub fn git_branch_changed(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self::GitBranchChanged {
            from: from.into(),
            to: to.into(),
        }
    }

    pub fn git_commit(hash: impl Into<String>, message: impl Into<String>) -> Self {
        Self::GitCommit {
            hash: hash.into(),
            message: message.into(),
        }
    }

    pub fn terminal_opened(id: impl Into<String>) -> Self {
        Self::TerminalOpened { id: id.into() }
    }

    pub fn terminal_closed(id: impl Into<String>, exit_code: Option<i32>) -> Self {
        Self::TerminalClosed {
            id: id.into(),
            exit_code,
        }
    }

    pub fn editor_opened(path: impl Into<String>) -> Self {
        Self::Editoropened { path: path.into() }
    }

    pub fn editor_closed(path: impl Into<String>) -> Self {
        Self::EditorClosed { path: path.into() }
    }

    pub fn editor_saved(path: impl Into<String>) -> Self {
        Self::EditorSaved { path: path.into() }
    }

    pub fn settings_changed(key: impl Into<String>) -> Self {
        Self::SettingsChanged { key: key.into() }
    }

    pub fn theme_changed(name: impl Into<String>) -> Self {
        Self::ThemeChanged { name: name.into() }
    }
}

pub trait EventEmitter: Send + Sync {
    fn emit(&self, event: Event);
    fn subscribe(&self, handler: EventHandler) -> usize;
    fn unsubscribe(&self, id: usize) -> bool;
}

pub struct EventBus {
    handlers: std::sync::Mutex<Vec<(usize, EventHandler)>>,
    next_id: std::sync::atomic::AtomicUsize,
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: std::sync::Mutex::new(Vec::new()),
            next_id: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub fn handler_count(&self) -> usize {
        self.handlers.lock().unwrap().len()
    }
}

impl EventEmitter for EventBus {
    fn emit(&self, event: Event) {
        let handlers = self.handlers.lock().unwrap();
        for (_, handler) in handlers.iter() {
            handler(&event);
        }
    }

    fn subscribe(&self, handler: EventHandler) -> usize {
        let id = self
            .next_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.handlers.lock().unwrap().push((id, handler));
        id
    }

    fn unsubscribe(&self, id: usize) -> bool {
        let mut handlers = self.handlers.lock().unwrap();
        if let Some(pos) = handlers.iter().position(|(h_id, _)| *h_id == id) {
            handlers.remove(pos);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn test_event_file_changed() {
        let event = Event::file_changed("/path/to/file.rs");
        assert_eq!(
            event,
            Event::FileChanged {
                path: "/path/to/file.rs".to_string()
            }
        );
    }

    #[test]
    fn test_event_git_status() {
        let event = Event::git_status("main", 2, 1);
        assert_eq!(
            event,
            Event::GitStatus {
                branch: "main".to_string(),
                ahead: 2,
                behind: 1
            }
        );
    }

    #[test]
    fn test_event_terminal_closed() {
        let event = Event::terminal_closed("term_1", Some(0));
        assert_eq!(
            event,
            Event::TerminalClosed {
                id: "term_1".to_string(),
                exit_code: Some(0)
            }
        );
    }

    #[test]
    fn test_event_default() {
        let event = Event::default();
        assert_eq!(event, Event::AppReady);
    }

    #[test]
    fn test_event_bus_creation() {
        let bus = EventBus::new();
        assert_eq!(bus.handler_count(), 0);
    }

    #[test]
    fn test_event_bus_subscribe() {
        let bus = EventBus::new();
        let id = bus.subscribe(Arc::new(|_| {}));
        assert_eq!(bus.handler_count(), 1);
        assert_eq!(id, 0);
    }

    #[test]
    fn test_event_bus_unsubscribe() {
        let bus = EventBus::new();
        let id = bus.subscribe(Arc::new(|_| {}));
        assert!(bus.unsubscribe(id));
        assert_eq!(bus.handler_count(), 0);
        assert!(!bus.unsubscribe(999));
    }

    #[test]
    fn test_event_bus_emit() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicU32::new(0));
        let counter_clone = counter.clone();

        bus.subscribe(Arc::new(move |_| {
            counter_clone.fetch_add(1, Ordering::Relaxed);
        }));

        bus.emit(Event::AppReady);
        bus.emit(Event::AppShutdown);

        assert_eq!(counter.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn test_event_bus_multiple_handlers() {
        let bus = EventBus::new();
        let counter = Arc::new(AtomicU32::new(0));

        let c1 = counter.clone();
        bus.subscribe(Arc::new(move |_| {
            c1.fetch_add(1, Ordering::Relaxed);
        }));

        let c2 = counter.clone();
        bus.subscribe(Arc::new(move |_| {
            c2.fetch_add(10, Ordering::Relaxed);
        }));

        bus.emit(Event::AppReady);

        assert_eq!(counter.load(Ordering::Relaxed), 11);
    }
}
