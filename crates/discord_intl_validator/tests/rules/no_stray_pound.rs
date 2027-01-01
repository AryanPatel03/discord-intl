use crate::harness;
use discord_intl_validator::{validate_translation_value, DiagnosticCategory};

fn spans(content: &str) -> Vec<(usize, usize)> {
    let message = harness::raw_message(content);
    validate_translation_value(&message, "ja")
        .into_iter()
        .filter(|d| d.name.as_str() == "NoStrayPound")
        .map(|d| {
            assert!(matches!(d.category, DiagnosticCategory::Suspicious));
            d.span.unwrap()
        })
        .collect()
}

#[test]
fn reports_stray_pounds_at_their_byte_offsets() {
    assert_eq!(spans("#ヶ月"), vec![(0, 1)]);
    assert_eq!(spans("約#ヶ月 **#**"), vec![(3, 4), (13, 14)]);
    let select = "{kind, select, other {# months}}";
    let start = select.find('#').unwrap();
    assert_eq!(spans(select), vec![(start, start + 1)]);
}

#[test]
fn allows_literals_markup_and_plural_placeholders() {
    for text in [
        r"\# months",
        "{intervalCount, number}ヶ月",
        "`#`",
        "[link](https://example.org/#section)",
        "# Title\n\nParagraph",
        "{n, plural, other {#ヶ月}}",
        "{n, selectordinal, other {#th}}",
        "{n, plural, other {{kind, select, other {# months}}}}",
    ] {
        assert_eq!(spans(text), vec![], "{text}");
    }
}
