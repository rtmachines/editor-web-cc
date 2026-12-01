//! PLC symbol of a parameter (`domain-model.md` section 2.2, ADR-0231).

use std::fmt;

/// Longest number of characters of a PLC symbol (ADR-0231 (b), `data-model.md` section 1.3).
const SYMBOL_MAX_CHARS: usize = 255;

/// The documented grammar of a symbol. The hand-written check of [`PlcSymbol::parse`] must equal it.
#[cfg(test)]
const PATTERN: &str = r"^[!-~](?:[ -~]{0,253}[!-~])?$";

/// Name of the PLC variable of one parameter.
///
/// The text has 1 to 255 printable ASCII characters. It does not start or end with a space.
/// The editor does not parse the parts of the text. The text keeps its case.
/// The grammar is ASCII only, so the case rule of [`PlcSymbol::folded`] equals `lower()` of
/// PostgreSQL in the unique index of ADR-0231 (e).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlcSymbol(String);

/// Reason why a text is not a PLC symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolReason {
    /// The text does not match the grammar of a PLC symbol.
    Format,
}

impl fmt::Display for SymbolReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format => f.write_str(
                "a PLC symbol is 1 to 255 printable ASCII characters. It does not start or end with a space",
            ),
        }
    }
}

/// Return `true` for a printable ASCII character from 0x20 to 0x7E.
const fn is_printable(c: char) -> bool {
    matches!(c, ' '..='~')
}

impl PlcSymbol {
    /// Parse a PLC symbol. The check does not change the text.
    ///
    /// # Errors
    ///
    /// Returns [`SymbolReason::Format`] when the text does not match the grammar.
    pub fn parse(text: &str) -> Result<Self, SymbolReason> {
        let edges_are_visible = text.chars().next().is_some_and(|c| c != ' ')
            && text.chars().next_back().is_some_and(|c| c != ' ');
        let well_formed = edges_are_visible
            && text.chars().count() <= SYMBOL_MAX_CHARS
            && text.chars().all(is_printable);
        if !well_formed {
            return Err(SymbolReason::Format);
        }
        Ok(Self(text.to_owned()))
    }

    /// Return the text of the symbol.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Return the key of the uniqueness rule I29.
    ///
    /// The key changes the letters `A` to `Z` to lower case and keeps every other character.
    /// It equals `lower()` of PostgreSQL on ASCII text.
    #[must_use]
    pub fn folded(&self) -> String {
        self.0.to_ascii_lowercase()
    }
}

impl fmt::Display for PlcSymbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests;
