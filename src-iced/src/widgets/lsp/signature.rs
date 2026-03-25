//! Signature help popup for function parameters

use crate::theme::{CortexTheme, ThemeColors};
use iced::widget::{column, container, row, text};
use iced::{Element, Length};

#[derive(Debug, Clone)]
pub struct ParameterInfo {
    pub label: String,
    pub documentation: Option<String>,
}

impl ParameterInfo {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            documentation: None,
        }
    }

    pub fn with_docs(mut self, docs: impl Into<String>) -> Self {
        self.documentation = Some(docs.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct SignatureInfo {
    pub label: String,
    pub documentation: Option<String>,
    pub parameters: Vec<ParameterInfo>,
    pub active_parameter: Option<usize>,
}

impl SignatureInfo {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            documentation: None,
            parameters: Vec::new(),
            active_parameter: None,
        }
    }

    pub fn with_docs(mut self, docs: impl Into<String>) -> Self {
        self.documentation = Some(docs.into());
        self
    }

    pub fn add_parameter(mut self, param: ParameterInfo) -> Self {
        self.parameters.push(param);
        self
    }

    pub fn set_active_parameter(mut self, idx: usize) -> Self {
        self.active_parameter = Some(idx);
        self
    }

    pub fn parse_function_signature(&self) -> (String, Vec<(usize, usize)>) {
        let label = &self.label;
        let mut params_start = 0;
        let mut params_end = label.len();
        let mut param_ranges: Vec<(usize, usize)> = Vec::new();

        if let Some(open_paren) = label.find('(') {
            params_start = open_paren + 1;
            if let Some(close_paren) = label.rfind(')') {
                params_end = close_paren;
            }
        }

        let params_str = &label[params_start..params_end];
        let mut depth = 0;
        let mut start = 0;

        for (i, c) in params_str.char_indices() {
            match c {
                '(' | '[' | '{' | '<' => depth += 1,
                ')' | ']' | '}' | '>' => depth -= 1,
                ',' if depth == 0 => {
                    param_ranges.push((params_start + start, params_start + i));
                    start = i + 1;
                }
                _ => {}
            }
        }

        if start < params_str.len() {
            param_ranges.push((params_start + start, params_end));
        }

        (label.clone(), param_ranges)
    }
}

#[derive(Debug, Clone, Default)]
pub struct SignatureState {
    pub signatures: Vec<SignatureInfo>,
    pub active_signature: usize,
    pub visible: bool,
    pub position_x: f32,
    pub position_y: f32,
}

impl SignatureState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, signatures: Vec<SignatureInfo>, x: f32, y: f32) {
        self.signatures = signatures;
        self.active_signature = 0;
        self.visible = true;
        self.position_x = x;
        self.position_y = y;
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.signatures.clear();
        self.active_signature = 0;
    }

    pub fn active_signature(&self) -> Option<&SignatureInfo> {
        self.signatures.get(self.active_signature)
    }

    pub fn select_next_signature(&mut self) {
        if !self.signatures.is_empty() {
            self.active_signature = (self.active_signature + 1) % self.signatures.len();
        }
    }

    pub fn select_prev_signature(&mut self) {
        if !self.signatures.is_empty() {
            self.active_signature = if self.active_signature == 0 {
                self.signatures.len() - 1
            } else {
                self.active_signature - 1
            };
        }
    }
}

#[derive(Debug, Clone)]
pub enum SignatureMessage {
    SelectNextSignature,
    SelectPrevSignature,
    Hide,
    UpdateSignatures { signatures: Vec<SignatureInfo> },
}

pub struct Signature {
    state: SignatureState,
    theme: CortexTheme,
}

impl Signature {
    pub fn new(state: SignatureState) -> Self {
        Self {
            state,
            theme: CortexTheme::default(),
        }
    }

    pub fn with_theme(mut self, theme: CortexTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn state(&self) -> &SignatureState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut SignatureState {
        &mut self.state
    }

    pub fn update(&mut self, message: SignatureMessage) {
        match message {
            SignatureMessage::SelectNextSignature => {
                self.state.select_next_signature();
            }
            SignatureMessage::SelectPrevSignature => {
                self.state.select_prev_signature();
            }
            SignatureMessage::Hide => {
                self.state.hide();
            }
            SignatureMessage::UpdateSignatures { signatures } => {
                if signatures.is_empty() {
                    self.state.hide();
                } else {
                    self.state.signatures = signatures;
                }
            }
        }
    }

    pub fn view(&self) -> Element<'_, SignatureMessage> {
        if !self.state.visible || self.state.signatures.is_empty() {
            return container(row![])
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into();
        }

        let colors = ThemeColors::from_theme(self.theme);

        let sig = if let Some(s) = self.state.active_signature() {
            s.clone()
        } else {
            return container(row![]).into();
        };

        let label = sig.label.clone();
        let param_ranges = sig.parse_function_signature().1;

        let mut children: Vec<Element<'_, SignatureMessage>> = Vec::new();

        let mut last_end = 0;
        for (range_idx, (start, end)) in param_ranges.iter().enumerate() {
            if last_end < *start {
                children.push(
                    text(label[last_end..*start].to_string())
                        .size(13)
                        .color(colors.text)
                        .into(),
                );
            }

            let is_active = sig.active_parameter == Some(range_idx);
            let param_text = label[*start..*end].trim().to_string();
            children.push(
                text(param_text)
                    .size(13)
                    .color(if is_active {
                        colors.accent
                    } else {
                        colors.text
                    })
                    .into(),
            );

            if range_idx < param_ranges.len() - 1 {
                children.push(text(", ").size(13).color(colors.text).into());
            }
            last_end = *end;
        }

        if last_end < label.len() {
            children.push(
                text(label[last_end..].to_string())
                    .size(13)
                    .color(colors.text)
                    .into(),
            );
        }

        let signature_row: Element<'_, SignatureMessage> = row(children).spacing(0).into();

        let mut content = column![signature_row].spacing(4);

        if let Some(ref docs) = sig.documentation {
            content = content.push(
                text(docs.clone())
                    .size(12)
                    .color(colors.text_muted)
                    .width(Length::Fill),
            );
        }

        if let Some(active_param) = sig.active_parameter {
            if let Some(param) = sig.parameters.get(active_param) {
                if let Some(ref param_docs) = param.documentation {
                    content = content.push(
                        text(format!("• {}", param_docs))
                            .size(11)
                            .color(colors.text_muted)
                            .width(Length::Fill),
                    );
                }
            }
        }

        let signature_count_str = format!(
            "{} / {}",
            self.state.active_signature + 1,
            self.state.signatures.len()
        );

        let signature_count_elem: Element<'_, SignatureMessage> =
            container(text(signature_count_str).size(10).color(colors.text_muted))
                .padding([2, 6])
                .into();

        let full_content = column![
            content,
            if self.state.signatures.len() > 1 {
                signature_count_elem
            } else {
                row![].into()
            }
        ]
        .spacing(8);

        container(full_content)
            .padding([8, 12])
            .max_width(500)
            .into()
    }
}

impl Default for Signature {
    fn default() -> Self {
        Self::new(SignatureState::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parameter_info_new() {
        let param = ParameterInfo::new("name: string");
        assert_eq!(param.label, "name: string");
        assert!(param.documentation.is_none());
    }

    #[test]
    fn test_signature_info_new() {
        let sig = SignatureInfo::new("function test(a: number, b: string): void");
        assert!(sig.documentation.is_none());
        assert!(sig.parameters.is_empty());
    }

    #[test]
    fn test_signature_info_with_params() {
        let sig = SignatureInfo::new("fn(a: int, b: str)")
            .add_parameter(ParameterInfo::new("a: int"))
            .add_parameter(ParameterInfo::new("b: str"))
            .set_active_parameter(0);
        assert_eq!(sig.parameters.len(), 2);
        assert_eq!(sig.active_parameter, Some(0));
    }

    #[test]
    fn test_signature_parse() {
        let sig = SignatureInfo::new("test(a: int, b: str)");
        let (label, ranges) = sig.parse_function_signature();
        assert_eq!(label, "test(a: int, b: str)");
        assert_eq!(ranges.len(), 2);
    }

    #[test]
    fn test_signature_state_default() {
        let state = SignatureState::default();
        assert!(!state.visible);
        assert!(state.signatures.is_empty());
    }

    #[test]
    fn test_signature_state_show_hide() {
        let mut state = SignatureState::new();
        state.show(vec![SignatureInfo::new("test()")], 100.0, 200.0);
        assert!(state.visible);

        state.hide();
        assert!(!state.visible);
        assert!(state.signatures.is_empty());
    }

    #[test]
    fn test_signature_state_navigation() {
        let mut state = SignatureState::new();
        state.show(
            vec![SignatureInfo::new("fn1()"), SignatureInfo::new("fn2()")],
            0.0,
            0.0,
        );

        state.select_next_signature();
        assert_eq!(state.active_signature, 1);

        state.select_next_signature();
        assert_eq!(state.active_signature, 0);

        state.select_prev_signature();
        assert_eq!(state.active_signature, 1);
    }

    #[test]
    fn test_signature_creation() {
        let sig = Signature::new(SignatureState::new());
        assert!(!sig.state().visible);
    }

    #[test]
    fn test_signature_update_hide() {
        let mut state = SignatureState::new();
        state.show(vec![SignatureInfo::new("test()")], 0.0, 0.0);
        let mut sig = Signature::new(state);
        sig.update(SignatureMessage::Hide);
        assert!(!sig.state().visible);
    }

    #[test]
    fn test_signature_view_hidden() {
        let sig = Signature::new(SignatureState::new());
        let _view = sig.view();
    }

    #[test]
    fn test_signature_view_visible() {
        let mut state = SignatureState::new();
        state.show(vec![SignatureInfo::new("test(a: int)")], 0.0, 0.0);
        let sig = Signature::new(state);
        let _view = sig.view();
    }
}
