//! The launcher's Chinese: the English strings its pages draw, translated as the desktop
//! launcher's own table (`launcher/lang/zh.json`, Horizon's translations) has them. A string the
//! table lacks stays as it is, so dynamic text ("Render Distance: 10 Chunks") is never mangled.
use std::collections::HashMap;
use std::sync::OnceLock;

static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();

fn table() -> &'static HashMap<String, String> {
    TABLE.get_or_init(|| {
        let text = include_str!("../assets/horizon/lang/zh.json");
        serde_json::from_str::<HashMap<String, String>>(text).unwrap_or_default()
    })
}

/// `text` in Chinese when the table has it, else as it came.
pub fn tr(text: &str) -> &str {
    table().get(text).map(String::as_str).unwrap_or(text)
}

/// Whether the table knows `text`.
pub fn has(text: &str) -> bool {
    table().contains_key(text)
}
