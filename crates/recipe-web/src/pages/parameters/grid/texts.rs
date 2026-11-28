//! The words of a grid: the hints, the type of a leaf, and the text of a time bound (design D8).

use std::fmt::Write as _;

use fluent::FluentArgs;
use recipe_domain::plant::{IecLiteral, LeafClass, PlcPlatform, Primitive, RuleSet, TimeType};

use crate::pages::Texts;

/// The hint of one class of leaves, as a small value. Its `Display` writes the fixed `id` of the
/// hint element, for example `grid-hint-integer`. The `id` comes from the class, never from user
/// data. A leaf holds this value and not a text (ADR-0226 (g)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum HintId {
    /// The hint of a `REAL` or `LREAL` leaf.
    Number,
    /// The hint of an integer leaf.
    Integer,
    /// The hint of a string leaf. It names the length.
    String(u16),
    /// The hint of a time leaf. It shows an example with the prefix of the type.
    Time(TimeHint),
}

/// The time types that have a hint. The order follows `Primitive`, so the hints keep their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TimeHint {
    /// The hint of a `TIME` leaf.
    Time,
    /// The hint of a `LTIME` leaf.
    Ltime,
    /// The hint of a `DATE` leaf.
    Date,
    /// The hint of a `LDATE` leaf.
    Ldate,
    /// The hint of a `TIME_OF_DAY` leaf.
    TimeOfDay,
    /// The hint of a `LTOD` leaf.
    Ltod,
    /// The hint of a `DATE_AND_TIME` leaf.
    DateAndTime,
    /// The hint of a `LDT` leaf.
    Ldt,
    /// The hint of a `DTL` leaf.
    Dtl,
    /// The hint of a `S5TIME` leaf.
    S5Time,
}

impl TryFrom<Primitive> for TimeHint {
    type Error = Primitive;

    /// Return the time hint of a primitive, or the primitive if it is not a time type.
    fn try_from(primitive: Primitive) -> Result<Self, Primitive> {
        Ok(match primitive {
            Primitive::Time => Self::Time,
            Primitive::Ltime => Self::Ltime,
            Primitive::Date => Self::Date,
            Primitive::Ldate => Self::Ldate,
            Primitive::TimeOfDay => Self::TimeOfDay,
            Primitive::Ltod => Self::Ltod,
            Primitive::DateAndTime => Self::DateAndTime,
            Primitive::Ldt => Self::Ldt,
            Primitive::Dtl => Self::Dtl,
            Primitive::S5Time => Self::S5Time,
            other => return Err(other),
        })
    }
}

/// Return the hint of a leaf, or `None` for a `BOOL` or a `CHAR` leaf (design D8).
///
/// A time hint shows an example with the prefix of its type, so each prefix has its own hint. A
/// string hint names the length, so each length has its own hint.
pub(super) fn hint_id(primitive: Primitive, string_length: Option<u16>) -> Option<HintId> {
    match primitive.leaf_class() {
        LeafClass::Numeric => Some(match primitive {
            Primitive::Real | Primitive::Lreal => HintId::Number,
            _integer => HintId::Integer,
        }),
        LeafClass::String => Some(HintId::String(string_length.unwrap_or_default())),
        LeafClass::Duration | LeafClass::Instant => {
            TimeHint::try_from(primitive).ok().map(HintId::Time)
        }
        LeafClass::Bool | LeafClass::Char => None,
    }
}

/// Return the key and the example literal of the hint of a time type.
const fn time_example(hint: TimeHint) -> (&'static str, &'static str) {
    match hint {
        TimeHint::Time => ("grid-hint-duration", "T#1m30s"),
        TimeHint::Ltime => ("grid-hint-duration", "LT#1m30s"),
        TimeHint::S5Time => ("grid-hint-duration", "S5T#1s"),
        TimeHint::Date => ("grid-hint-date", "D#2026-10-12"),
        TimeHint::Ldate => ("grid-hint-date", "LD#2026-10-12"),
        TimeHint::TimeOfDay => ("grid-hint-time-of-day", "TOD#12:30:00"),
        TimeHint::Ltod => ("grid-hint-time-of-day", "LTOD#12:30:00"),
        TimeHint::DateAndTime => ("grid-hint-date-time", "DT#2026-10-12-12:30:00"),
        TimeHint::Ldt => ("grid-hint-date-time", "LDT#2026-10-12-12:30:00"),
        TimeHint::Dtl => ("grid-hint-date-time", "DTL#2026-10-12-12:30:00"),
    }
}

impl HintId {
    /// Return the key of the sentence in the bundles and its argument, if it has one.
    pub(super) fn sentence(self) -> (&'static str, Option<(&'static str, String)>) {
        match self {
            Self::Number => ("grid-hint-number", None),
            Self::Integer => ("grid-hint-integer", None),
            Self::String(length) => ("grid-hint-string", Some(("length", length.to_string()))),
            Self::Time(hint) => {
                let (key, example) = time_example(hint);
                (key, Some(("example", example.to_owned())))
            }
        }
    }
}

impl std::fmt::Display for HintId {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number => out.write_str("grid-hint-number"),
            Self::Integer => out.write_str("grid-hint-integer"),
            Self::String(length) => write!(out, "grid-hint-string-{length}"),
            Self::Time(hint) => {
                let (key, example) = time_example(*hint);
                let prefix = example.split_once('#').map_or("", |(prefix, _rest)| prefix);
                write!(out, "{key}-")?;
                prefix
                    .chars()
                    .try_for_each(|letter| out.write_char(letter.to_ascii_lowercase()))
            }
        }
    }
}

/// The type of a leaf as a `Copy` view. `Display` writes it, such as `INT` or `STRING(20)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TypeText {
    primitive: Primitive,
    string_length: Option<u16>,
}

impl TypeText {
    /// Name the type of a leaf by its primitive and its string length.
    pub(super) const fn new(primitive: Primitive, string_length: Option<u16>) -> Self {
        Self {
            primitive,
            string_length,
        }
    }
}

impl std::fmt::Display for TypeText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.string_length {
            Some(length) => write!(out, "{}({length})", self.primitive.name()),
            None => out.write_str(self.primitive.name()),
        }
    }
}

/// Write a stored bound for a page (`domain-model.md` section 2.1).
///
/// A time bound is a count of the base unit. It shows as its canonical IEC literal. Any other
/// bound keeps its canonical decimal text.
///
/// The page reads a bound that it does not write, so the literal uses the earlier rule set. A
/// stored `DATE` count that only the current rule set refuses still shows as a literal
/// (ADR-0118 (g)).
pub(super) fn bound_text(primitive: Primitive, platform: PlcPlatform, bound: String) -> String {
    let literal = TimeType::of(primitive, platform).and_then(|time_type| {
        let count: i128 = bound.parse().ok()?;
        IecLiteral::from_count(time_type, count, RuleSet::Earlier).ok()
    });
    literal.map_or(bound, |literal| literal.to_string())
}

/// Return the sentence `key` with its arguments in the language of `t`.
pub(super) fn message(t: Texts<'_>, key: &str, args: &[(&'static str, &str)]) -> String {
    let mut values = FluentArgs::new();
    for (name, value) in args {
        values.set(*name, (*value).to_owned());
    }
    t.with(key, &values)
}
