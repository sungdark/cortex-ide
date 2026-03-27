//! Backend integration tests

#[cfg(test)]
mod tests {
    use crate::backend::{
        BackendInterface, CallResult, DirectCallError, Event, EventBus, EventEmitter, StateRef,
        StateSnapshot,
    };
    use std::collections::{BTreeMap, HashMap};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn test_direct_call_error_integration() {
        let err = DirectCallError::not_found("config.json")
            .with_detail("path", "/workspace/config.json")
            .with_detail("suggestion", "Run 'cortex init'");

        assert_eq!(err.code, "NOT_FOUND");
        assert_eq!(err.details.len(), 2);
        assert!(err.message.contains("config.json"));
    }

    #[test]
    fn test_call_result_chain() {
        let result: CallResult<i32> = CallResult::success(10).map(|v| v * 2).map(|v| v + 5);

        assert_eq!(result.ok().unwrap(), 25);
    }

    #[test]
    fn test_call_result_error_propagation() {
        let result: CallResult<i32> =
            CallResult::error(DirectCallError::permission_denied("write"));
        let mapped = result.map(|v| v * 2);

        assert!(mapped.is_error());
        assert_eq!(mapped.error_ref().unwrap().code, "PERMISSION_DENIED");
    }

    #[test]
    fn test_backend_interface_workflow() {
        let mut iface = BackendInterface::new().with_version("1.0.0");

        iface.register_call("read_file");
        iface.register_call("write_file");
        iface.register_call("execute_command");

        iface.add_capability("git", true);
        iface.add_capability("lsp", true);
        iface.add_capability("dap", false);

        assert_eq!(iface.call_count(), 3);
        assert_eq!(iface.capability_count(), 3);
        assert!(iface.has_call("read_file"));
        assert!(iface.has_capability("git"));
        assert!(!iface.has_capability("dap"));
        assert!(!iface.has_capability("nonexistent"));
    }

    #[test]
    fn test_event_bus_full_workflow() {
        let bus = EventBus::new();
        let file_events = Arc::new(AtomicU32::new(0));
        let git_events = Arc::new(AtomicU32::new(0));

        let fe = file_events.clone();
        let id1 = bus.subscribe(Arc::new(move |e| {
            if matches!(
                e,
                Event::FileChanged { .. } | Event::FileCreated { .. } | Event::FileDeleted { .. }
            ) {
                fe.fetch_add(1, Ordering::Relaxed);
            }
        }));

        let ge = git_events.clone();
        let _id2 = bus.subscribe(Arc::new(move |e| {
            if matches!(e, Event::GitStatus { .. } | Event::GitCommit { .. }) {
                ge.fetch_add(1, Ordering::Relaxed);
            }
        }));

        bus.emit(Event::file_changed("main.rs"));
        bus.emit(Event::file_created("lib.rs"));
        bus.emit(Event::git_status("main", 1, 0));
        bus.emit(Event::git_commit("abc123", "Initial commit"));
        bus.emit(Event::AppReady);

        assert_eq!(file_events.load(Ordering::Relaxed), 2);
        assert_eq!(git_events.load(Ordering::Relaxed), 2);

        bus.unsubscribe(id1);
        assert_eq!(bus.handler_count(), 1);
    }

    #[test]
    fn test_state_ref_complex_state() {
        #[derive(Debug, Clone, Default)]
        struct EditorState {
            open_files: Vec<String>,
            active_file: Option<String>,
            cursor_positions: HashMap<String, (usize, usize)>,
        }

        let state = StateRef::new(EditorState::default());

        state.update(|s| {
            s.open_files.push("main.rs".to_string());
            s.active_file = Some("main.rs".to_string());
            s.cursor_positions.insert("main.rs".to_string(), (10, 5));
        });

        state.update(|s| {
            s.open_files.push("lib.rs".to_string());
            s.cursor_positions.insert("lib.rs".to_string(), (0, 0));
        });

        let summary = state.read(|s| {
            (
                s.open_files.len(),
                s.active_file.clone(),
                s.cursor_positions.len(),
            )
        });

        assert_eq!(summary.0, 2);
        assert_eq!(summary.1, Some("main.rs".to_string()));
        assert_eq!(summary.2, 2);
    }

    #[test]
    fn test_state_snapshot_workflow() {
        let mut snapshot = StateSnapshot::new().with_version(1);

        snapshot.insert("active_file", serde_json::json!("/src/main.rs"));
        snapshot.insert("cursor_line", serde_json::json!(42));
        snapshot.insert("cursor_col", serde_json::json!(10));
        snapshot.insert(
            "selections",
            serde_json::json!([
                {"start": [40, 0], "end": [45, 20]}
            ]),
        );

        assert_eq!(snapshot.entry_count(), 4);

        let active: Option<String> = snapshot.get_as("active_file");
        assert_eq!(active, Some("/src/main.rs".to_string()));

        let line: Option<u32> = snapshot.get_as("cursor_line");
        assert_eq!(line, Some(42));

        let selections: Option<Vec<serde_json::Value>> = snapshot.get_as("selections");
        assert!(selections.is_some());
        assert_eq!(selections.unwrap().len(), 1);

        snapshot.remove("selections");
        assert_eq!(snapshot.entry_count(), 3);
    }

    #[test]
    fn test_event_serialization() {
        let event = Event::git_commit("abc123def456", "feat: add new feature");
        let json = serde_json::to_string(&event).unwrap();
        let decoded: Event = serde_json::from_str(&json).unwrap();

        assert_eq!(event, decoded);
    }

    #[test]
    fn test_custom_event() {
        let mut data = BTreeMap::new();
        data.insert("key".to_string(), "value".to_string());
        data.insert("count".to_string(), "42".to_string());

        let event = Event::Custom {
            name: "plugin_event".to_string(),
            data,
        };

        if let Event::Custom {
            name,
            data: event_data,
        } = event
        {
            assert_eq!(name, "plugin_event");
            assert_eq!(event_data.get("key"), Some(&"value".to_string()));
        } else {
            panic!("Expected Custom event");
        }
    }

    #[test]
    fn test_state_ref_clone_shared_state() {
        let state = StateRef::new(0i32);
        let state2 = state.clone();

        state.set(42);
        assert_eq!(state2.get(), 42);

        state2.set(100);
        assert_eq!(state.get(), 100);
    }
}
