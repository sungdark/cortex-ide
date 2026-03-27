use crate::{ParameterLabel, SignatureHelp, SignatureInformation};

/// Signature help state
pub struct SignatureState {
    help: Option<SignatureHelp>,
    visible: bool,
}

impl SignatureState {
    pub fn new() -> Self {
        Self {
            help: None,
            visible: false,
        }
    }

    pub fn set_help(&mut self, help: Option<SignatureHelp>) {
        self.help = help;
        self.visible = self.help.is_some();
    }

    pub fn hide(&mut self) {
        self.help = None;
        self.visible = false;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn current_signature(&self) -> Option<&SignatureInformation> {
        self.help
            .as_ref()
            .and_then(|h| h.signatures.get(h.active_signature))
    }

    pub fn current_parameter_index(&self) -> Option<usize> {
        self.help.as_ref().map(|h| h.active_parameter)
    }

    pub fn get_label(&self) -> Option<&str> {
        self.current_signature().map(|s| s.label.as_str())
    }

    pub fn get_parameter_label(&self, index: usize) -> Option<String> {
        let sig = self.current_signature()?;
        let param = sig.parameters.get(index)?;

        match &param.label {
            ParameterLabel::String(s) => Some(s.clone()),
            ParameterLabel::Range(start, end) => Some(sig.label[*start..*end].to_string()),
        }
    }

    pub fn get_active_parameter_label(&self) -> Option<String> {
        let index = self.current_parameter_index()?;
        self.get_parameter_label(index)
    }

    pub fn get_documentation(&self) -> Option<&str> {
        self.current_signature()
            .and_then(|s| s.documentation.as_deref())
    }

    pub fn signature_count(&self) -> usize {
        self.help.as_ref().map(|h| h.signatures.len()).unwrap_or(0)
    }

    pub fn select_next_signature(&mut self) {
        if let Some(ref mut help) = self.help {
            if help.signatures.len() > 1 {
                help.active_signature = (help.active_signature + 1) % help.signatures.len();
                help.active_parameter = 0;
            }
        }
    }

    pub fn select_previous_signature(&mut self) {
        if let Some(ref mut help) = self.help {
            if help.signatures.len() > 1 {
                help.active_signature = help.active_signature.saturating_sub(1);
                help.active_parameter = 0;
            }
        }
    }
}

impl Default for SignatureState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ParameterInformation;

    fn make_signature(label: &str, param_count: usize) -> SignatureInformation {
        SignatureInformation {
            label: label.into(),
            documentation: Some("test doc".into()),
            parameters: (0..param_count)
                .map(|_| ParameterInformation {
                    label: ParameterLabel::String("param".into()),
                    documentation: None,
                })
                .collect(),
        }
    }

    #[test]
    fn test_visibility() {
        let mut state = SignatureState::new();
        assert!(!state.is_visible());

        state.set_help(Some(SignatureHelp {
            signatures: vec![make_signature("fn()", 0)],
            active_signature: 0,
            active_parameter: 0,
        }));

        assert!(state.is_visible());
        assert_eq!(state.get_label(), Some("fn()"));
    }

    #[test]
    fn test_parameter() {
        let mut state = SignatureState::new();
        state.set_help(Some(SignatureHelp {
            signatures: vec![SignatureInformation {
                label: "add(a, b)".into(),
                documentation: None,
                parameters: vec![
                    ParameterInformation {
                        label: ParameterLabel::String("a".into()),
                        documentation: None,
                    },
                    ParameterInformation {
                        label: ParameterLabel::String("b".into()),
                        documentation: None,
                    },
                ],
            }],
            active_signature: 0,
            active_parameter: 1,
        }));

        assert_eq!(state.get_active_parameter_label(), Some("b".into()));
    }
}
