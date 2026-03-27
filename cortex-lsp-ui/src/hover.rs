use crate::{Hover, HoverContents, Range};

/// Hover tooltip state
pub struct HoverState {
    hover: Option<Hover>,
    position: Option<(f32, f32)>, // Screen position (x, y)
    visible: bool,
}

impl HoverState {
    pub fn new() -> Self {
        Self {
            hover: None,
            position: None,
            visible: false,
        }
    }

    pub fn set_hover(&mut self, hover: Option<Hover>) {
        self.hover = hover;
        self.visible = self.hover.is_some();
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.position = Some((x, y));
    }

    pub fn hide(&mut self) {
        self.hover = None;
        self.position = None;
        self.visible = false;
    }

    pub fn is_visible(&self) -> bool {
        self.visible && self.hover.is_some()
    }

    pub fn get_text(&self) -> Option<String> {
        self.hover.as_ref().map(|h| match &h.contents {
            HoverContents::String(s) => s.clone(),
            HoverContents::Markup(m) => m.value.clone(),
        })
    }

    pub fn get_range(&self) -> Option<Range> {
        self.hover.as_ref().and_then(|h| h.range)
    }

    pub fn get_position(&self) -> Option<(f32, f32)> {
        self.position
    }

    pub fn update_from_position(&mut self, line: usize, character: usize) {
        if let Some(range) = self.get_range() {
            let outside_range = line < range.start.line
                || line > range.end.line
                || (line == range.start.line && character < range.start.character)
                || (line == range.end.line && character > range.end.character);

            if outside_range {
                self.hide();
            }
        }
    }
}

impl Default for HoverState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MarkupContent, MarkupKind, Position};

    #[test]
    fn test_show_hide() {
        let mut state = HoverState::new();
        assert!(!state.is_visible());

        state.set_hover(Some(Hover::new(HoverContents::String("test".into()))));
        assert!(state.is_visible());

        state.hide();
        assert!(!state.is_visible());
    }

    #[test]
    fn test_get_text() {
        let mut state = HoverState::new();
        state.set_hover(Some(Hover::new(HoverContents::Markup(MarkupContent::new(
            MarkupKind::Markdown,
            "**bold**",
        )))));

        assert_eq!(state.get_text(), Some("**bold**".into()));
    }

    #[test]
    fn test_update_from_position_hides_when_outside_range() {
        let mut state = HoverState::new();
        let range = Range::new(Position::new(1, 5), Position::new(1, 15));
        state.set_hover(Some(
            Hover::new(HoverContents::String("test".into())).with_range(range),
        ));

        assert!(state.is_visible());

        // Move within range - should still be visible
        state.update_from_position(1, 10);
        assert!(state.is_visible());

        // Move outside range - should hide
        state.update_from_position(1, 20);
        assert!(!state.is_visible());
    }

    #[test]
    fn test_set_position() {
        let mut state = HoverState::new();
        state.set_position(100.0, 200.0);

        assert_eq!(state.get_position(), Some((100.0, 200.0)));
    }
}
