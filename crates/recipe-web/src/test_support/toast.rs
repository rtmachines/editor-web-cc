//! Shared helper of the toast tests.

/// Return the content of the element with the first `id="toast"` of `body`.
///
/// The content runs from the end of the start tag to the matching end tag. Nested elements of
/// the same tag name are counted. The first `id="toast"` is the region of the layout or the
/// out-of-band element. The result is `None` when the element has no start tag or no end tag.
pub(crate) fn toast_content(body: &str) -> Option<&str> {
    let (head, after_id) = body.split_once("id=\"toast\"")?;
    let (_, tag) = head.rsplit_once('<')?;
    let name: String = tag
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    let (_, content) = after_id.split_once('>')?;
    let open = format!("<{name}");
    let close = format!("</{name}>");
    let mut depth = 1_usize;
    for (at, _) in content.match_indices('<') {
        let tail = content.get(at..)?;
        if tail.starts_with(&close) {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return content.get(..at);
            }
        } else if tail
            .strip_prefix(&open)
            .is_some_and(|rest| rest.starts_with([' ', '>', '/', '\t', '\r', '\n']))
        {
            depth = depth.checked_add(1)?;
        }
    }
    None
}
