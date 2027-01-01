use crate::diagnostic::{DiagnosticName, ValueDiagnostic};
use crate::validators::validator::Validator;
use crate::DiagnosticCategory;
use discord_intl_database_core::{KeySymbol, MessageValue};
use discord_intl_markdown::SyntaxKind;
use discord_intl_markdown_syntax::Syntax;

/// A translation may retain a pound placeholder after removing its plural wrapper.
pub struct NoStrayPound;

impl NoStrayPound {
    pub fn new(_locale: KeySymbol) -> Self {
        Self
    }
}

impl Validator for NoStrayPound {
    fn validate_cst(&mut self, message: &MessageValue) -> Option<Vec<ValueDiagnostic>> {
        if !message.raw.contains('#') {
            return None;
        }
        let mut diagnostics = vec![];
        let mut pending = vec![message.parsed.syntax()];
        while let Some(node) = pending.pop() {
            match node.kind() {
                // Both bind a count, including inside nested selects.
                SyntaxKind::ICU_PLURAL | SyntaxKind::ICU_SELECT_ORDINAL => continue,
                // A plain select parses # as ICU_POUND but does not bind a count.
                SyntaxKind::TEXT_SPAN | SyntaxKind::ICU_POUND => {
                    for token in node.children().iter().filter_map(|child| child.as_token()) {
                        if token.kind() == SyntaxKind::HASH {
                            diagnostics.push(ValueDiagnostic {
                                name: DiagnosticName::NoStrayPound,
                                span: Some(token.source_position()),
                                category: DiagnosticCategory::Suspicious,
                                description: "No plural count is available for #".into(),
                                help: Some(
                                    r"Use a number variable or escape a literal # as \#".into(),
                                ),
                                fixes: vec![],
                            });
                        }
                    }
                }
                _ => pending.extend(
                    node.children()
                        .iter()
                        .rev()
                        .filter_map(|child| child.as_node()),
                ),
            }
        }
        Some(diagnostics)
    }
}
