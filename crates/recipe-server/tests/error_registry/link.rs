//! Samples of `LinkError`, one for each variant.

use recipe_domain::machine_link::LinkError;
use recipe_domain::plant::MachineCode;

use super::sample::Sample;

/// Return the name `Type::Variant` of a sample. The `match` has no wildcard, so a new variant stops the build.
fn name_of(error: &LinkError) -> &'static str {
    match error {
        LinkError::NoFreshReport { .. } => "LinkError::NoFreshReport",
        LinkError::MachineNotReady { .. } => "LinkError::MachineNotReady",
        LinkError::LoadRequestActive { .. } => "LinkError::LoadRequestActive",
        LinkError::LoadRequestNotFound => "LinkError::LoadRequestNotFound",
        LinkError::ClaimDeadlinePassed => "LinkError::ClaimDeadlinePassed",
        LinkError::LoadRequestNotPending => "LinkError::LoadRequestNotPending",
        LinkError::ResultDiffers => "LinkError::ResultDiffers",
        LinkError::ResultWithoutClaim => "LinkError::ResultWithoutClaim",
        LinkError::BadBody { .. } => "LinkError::BadBody",
        LinkError::BadEntryList => "LinkError::BadEntryList",
        LinkError::ReportNotNewer => "LinkError::ReportNotNewer",
        LinkError::ResultFromOtherAccount => "LinkError::ResultFromOtherAccount",
        LinkError::VersionNotApproved => "LinkError::VersionNotApproved",
        LinkError::VersionNotLoadable => "LinkError::VersionNotLoadable",
        LinkError::ReportedByOtherRun => "LinkError::ReportedByOtherRun",
        LinkError::NoUnknownResult => "LinkError::NoUnknownResult",
        LinkError::LoadRequestIdInUse => "LinkError::LoadRequestIdInUse",
    }
}

fn machine() -> MachineCode {
    MachineCode::parse("M1").unwrap()
}

/// Return one sample for each variant of `LinkError`.
pub fn samples() -> Vec<Sample> {
    let errors = [
        LinkError::NoFreshReport { machine: machine() },
        LinkError::MachineNotReady { machine: machine() },
        LinkError::LoadRequestActive { machine: machine() },
        LinkError::LoadRequestNotFound,
        LinkError::ClaimDeadlinePassed,
        LinkError::LoadRequestNotPending,
        LinkError::ResultDiffers,
        LinkError::ResultWithoutClaim,
        LinkError::BadBody {
            path: String::from("$"),
        },
        LinkError::BadEntryList,
        LinkError::ReportNotNewer,
        LinkError::ResultFromOtherAccount,
        LinkError::VersionNotApproved,
        LinkError::VersionNotLoadable,
        LinkError::ReportedByOtherRun,
        LinkError::NoUnknownResult,
        LinkError::LoadRequestIdInUse,
    ];
    errors
        .iter()
        .map(|error| Sample {
            name: name_of(error),
            code: error.code(),
        })
        .collect()
}
