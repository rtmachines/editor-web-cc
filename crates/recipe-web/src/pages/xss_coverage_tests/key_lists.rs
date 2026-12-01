//! The scan of the key lists of the pair readers: the form keys that no request struct names.

use super::compare::{Source, code_of};

/// The files whose `*_KEYS` constants list the plain form keys of a pair reader.
///
/// A reader of pairs takes its keys from such a list, so no `Deserialize` struct names them. The
/// prefix keys of a leaf (`value`, `limits[`, `new_member_values[`) are no list entry.
pub(super) const KEY_LIST_FILES: [&str; 1] = ["pages/parameters/fields.rs"];

/// The file, the constant, and the key of one list entry.
pub(super) type ListKey = (String, String, String);

/// Return the name of the constant that the line declares, when it is a `*_KEYS` list of `&str`.
fn list_name(code: &str) -> Option<&str> {
    let rest = code.trim_start().strip_prefix("const ")?;
    let (name, tail) = rest.split_once(':')?;
    (name.ends_with("_KEYS") && tail.trim_start().starts_with("[&str;")).then_some(name)
}

/// Return the string literals of a text. A literal holds no escaped quote.
fn literals_of(text: &str) -> impl Iterator<Item = &str> {
    text.split('"').skip(1).step_by(2)
}

/// Return every key of every `*_KEYS` constant of the listed files.
pub(super) fn list_keys(sources: &[Source]) -> Vec<ListKey> {
    let mut keys = Vec::new();
    for source in sources
        .iter()
        .filter(|source| KEY_LIST_FILES.contains(&source.relative.as_str()))
    {
        let mut open: Option<&str> = None;
        for line in source.text.lines().map(code_of) {
            let name = open.or_else(|| list_name(line));
            let Some(name) = name else { continue };
            // The text after `=` holds the keys. A line of an open list holds them all.
            let body = if open.is_some() {
                line
            } else {
                line.split_once('=').map_or("", |(_, tail)| tail)
            };
            keys.extend(
                literals_of(body)
                    .map(|key| (source.relative.clone(), name.to_owned(), key.to_owned())),
            );
            open = (!body.contains("];")).then_some(name);
        }
    }
    keys
}
