//! State of a machine in a status report (`domain-model.md` section 2.5).

use std::fmt;

use super::LinkParseReason;

/// State of a machine as the adapter reports it (`api.md` section 10.4).
///
/// The type solves one problem: a stored state is always one of the four reported states.
/// The effective link state `no_link` has no variant, because no write stores it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MachineState {
    /// The machine waits for a changeover.
    ReadyForChangeover,
    /// The machine runs.
    Running,
    /// The machine is stopped.
    Stopped,
    /// The machine has a fault.
    Fault,
}

impl MachineState {
    /// Parse one of the four state texts.
    ///
    /// # Errors
    ///
    /// Returns [`LinkParseReason::UnknownMachineState`] for every other text.
    pub fn parse(text: &str) -> Result<Self, LinkParseReason> {
        match text {
            "ready_for_changeover" => Ok(Self::ReadyForChangeover),
            "running" => Ok(Self::Running),
            "stopped" => Ok(Self::Stopped),
            "fault" => Ok(Self::Fault),
            _ => Err(LinkParseReason::UnknownMachineState),
        }
    }

    /// Return the text form, as in the report body and in `machine_link_state.state`.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::ReadyForChangeover => "ready_for_changeover",
            Self::Running => "running",
            Self::Stopped => "stopped",
            Self::Fault => "fault",
        }
    }
}

impl fmt::Display for MachineState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
