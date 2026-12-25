//! Text for native surfaces (menus, tray, dialogs, export headers). It lives in
//! the frontend's translation files, under `native`, so there is one source.

use std::sync::LazyLock;

use serde_json::Value;

use crate::settings::Language;

static ID: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../../src/locales/id.json")));
static EN: LazyLock<Value> = LazyLock::new(|| parse(include_str!("../../src/locales/en.json")));

fn parse(json: &str) -> Value {
    serde_json::from_str(json).unwrap_or_default()
}

/// Looks up a dotted key; a missing one shows as the key itself.
pub fn t(language: Language, key: &'static str) -> &'static str {
    let catalog: &'static Value = match language {
        Language::Id => &ID,
        Language::En => &EN,
    };
    key.split('.')
        .try_fold(catalog, |node, part| node.get(part))
        .and_then(Value::as_str)
        .unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_native_key_used_in_rust_is_translated() {
        let sources = [
            include_str!("native.rs"),
            include_str!("dialogs.rs"),
            include_str!("commands.rs"),
            include_str!("notes/service.rs"),
            include_str!("notes/commands.rs"),
        ];
        let keys: Vec<&'static str> = sources
            .iter()
            .flat_map(|s| s.split('"'))
            .filter(|s| s.starts_with("native."))
            .collect();
        assert!(keys.len() > 10);
        for key in keys {
            for language in [Language::Id, Language::En] {
                assert_ne!(t(language, key), key, "{language:?}");
            }
        }
    }
}
