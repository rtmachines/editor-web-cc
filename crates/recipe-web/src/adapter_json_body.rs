//! The JSON extractor of the adapter routes (design D4, ADR-0227 (l) and (p), `api.md` section
//! 10.3).
//!
//! The extractor solves one problem: an adapter sends JSON, so the form reader of the person
//! routes does not fit, and a fault in the body needs the path of the fault in the answer. The
//! extractor runs in the handler, after the Basic check, so a wrong password gives `401` before
//! any JSON error. It refuses a media type other than `application/json`, with no parameter or
//! with `charset=utf-8`. It reads at most `http.body_limit.adapter` bytes, so a chunked body above
//! the limit gives `413 E-WEB-003` here. The body limit layer refuses an announced size earlier.

use axum::extract::{FromRef, FromRequest, Request};
use axum::http::HeaderMap;
use axum::http::header::CONTENT_TYPE;
use recipe_domain::machine_link::LinkError;
use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeOwned, Deserializer, MapAccess, Visitor};
use serde_json::error::Category;
use serde_path_to_error::Segment;
use std::fmt;
use std::marker::PhantomData;

use crate::error::WebError;
use crate::state::WebState;
use crate::timeout::buffer_body;

/// The path of a fault that lies in the body as a whole: the root.
const ROOT: &str = "$";
/// The media type of a request body.
const JSON_MEDIA_TYPE: &str = "application/json";
/// The start of the message that serde gives for an unknown field.
const UNKNOWN_FIELD: &str = "unknown field `";
/// The start of the message that serde gives for a missing field.
const MISSING_FIELD: &str = "missing field `";
/// The prefix of the keys that `serde_json` reserves for its private tokens, for example
/// `$serde_json::private::RawValue`. A client can send such a key and the path of the fault then
/// ends with it. An error path names only paths of the schema (`api.md` §10), so the fault path
/// drops that last segment.
const PRIVATE_TOKEN_KEY_PREFIX: &str = "$serde_json::private::";

/// A request body that the extractor read and parsed as JSON.
///
/// The type `T` must use `#[serde(deny_unknown_fields)]`, so an unknown field is a fault of the
/// body (`reliability.md` section 4.2). Its root must be a JSON object.
pub(crate) struct AdapterJson<T>(pub(crate) T);

impl<T, S> FromRequest<S> for AdapterJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
    WebState: FromRef<S>,
{
    type Rejection = WebError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let limit = WebState::from_ref(state).settings().body_limit_adapter;
        let (parts, body) = request.into_parts();
        if !has_json_media_type(&parts.headers) {
            return Err(bad_body(ROOT.to_owned()));
        }
        let bytes = buffer_body(body, limit).await?;
        parse(&bytes).map(Self)
    }
}

/// A nested struct that only a JSON object can fill.
///
/// The wrapper solves one problem: a derived struct also reads a JSON array as the list of its
/// fields in declaration order, so `deny_unknown_fields` cannot apply to it and the path of a fault
/// names no field of the schema. The wrapper asks the deserializer for a map, so an array gives
/// a data fault at the path of the array (`api.md` section 10.2).
pub(crate) struct Object<T>(pub(crate) T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

/// The visitor of `Object`. It hands the entries of the map to the derive of `T`.
struct ObjectVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
    type Value = Object<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        T::deserialize(MapAccessDeserializer::new(map)).map(Object)
    }
}

/// Return the error `E-LNK-009` with the path of the fault.
fn bad_body(path: String) -> WebError {
    WebError::App(LinkError::BadBody { path }.into())
}

/// Tell whether the headers name the media type of a JSON body.
fn has_json_media_type(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(is_json_media_type)
}

/// Tell whether a `Content-Type` value is `application/json` with no parameter or with the one
/// parameter `charset=utf-8`. The comparison ignores case.
fn is_json_media_type(value: &str) -> bool {
    let mut parts = value.split(';');
    let essence = parts.next().unwrap_or_default().trim();
    if !essence.eq_ignore_ascii_case(JSON_MEDIA_TYPE) {
        return false;
    }
    match (parts.next(), parts.next()) {
        (None, _) => true,
        (Some(parameter), None) => is_utf8_charset(parameter),
        (Some(_), Some(_)) => false,
    }
}

/// Tell whether a media type parameter is `charset=utf-8`.
fn is_utf8_charset(parameter: &str) -> bool {
    parameter.split_once('=').is_some_and(|(name, value)| {
        name.trim().eq_ignore_ascii_case("charset") && value.trim().eq_ignore_ascii_case("utf-8")
    })
}

/// Tell whether the first character of a JSON text, after the white space, opens an object.
///
/// A derived struct also reads a JSON array as the list of its fields. No adapter body is an
/// array, so the extractor refuses it.
fn opens_an_object(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .find(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
        .is_some_and(|byte| *byte == b'{')
}

/// Parse a JSON text into `T`. A fault gives `E-LNK-009` with the path of the fault.
fn parse<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, WebError> {
    if !opens_an_object(bytes) {
        return Err(bad_body(ROOT.to_owned()));
    }
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    let value = serde_path_to_error::deserialize(&mut deserializer).map_err(fault_path)?;
    deserializer
        .end()
        .map_err(|_trailing| bad_body(ROOT.to_owned()))?;
    Ok(value)
}

/// Return the error of a fault of the body.
///
/// A syntax fault, and a text that ends early, have the path `$`. A fault of the shape has the
/// path of the field. The path of an unknown field ends with the key that the client sent, so the
/// function drops that key and gives the path of the parent object. A last key that imitates a
/// private token of `serde_json` is dropped the same way. A missing field adds its name, which
/// the schema gave and the client did not send.
fn fault_path(fault: serde_path_to_error::Error<serde_json::Error>) -> WebError {
    let mut path = String::from(ROOT);
    if fault.inner().classify() == Category::Data {
        let message = fault.inner().to_string();
        let segments: Vec<&Segment> = fault.path().iter().collect();
        let kept = if message.starts_with(UNKNOWN_FIELD) || ends_with_private_token(&segments) {
            segments.len().saturating_sub(1)
        } else {
            segments.len()
        };
        for segment in segments.into_iter().take(kept) {
            push_segment(&mut path, segment);
        }
        if let Some(name) = missing_field(&message) {
            path.push('.');
            path.push_str(name);
        }
    }
    bad_body(path)
}

/// Tell whether the last segment is a key that imitates a private token of `serde_json`.
fn ends_with_private_token(segments: &[&Segment]) -> bool {
    matches!(
        segments.last(),
        Some(Segment::Map { key }) if key.starts_with(PRIVATE_TOKEN_KEY_PREFIX)
    )
}

/// Add one segment of the serde path to the text path.
fn push_segment(path: &mut String, segment: &Segment) {
    match segment {
        Segment::Seq { index } => path.push_str(&format!("[{index}]")),
        Segment::Map { key } => {
            path.push('.');
            path.push_str(key);
        }
        Segment::Enum { variant } => {
            path.push('.');
            path.push_str(variant);
        }
        Segment::Unknown => {}
    }
}

/// Return the name in the message `missing field `name``, if the message is that one.
fn missing_field(message: &str) -> Option<&str> {
    message
        .strip_prefix(MISSING_FIELD)
        .and_then(|rest| rest.split('`').next())
}

#[cfg(test)]
mod tests;
