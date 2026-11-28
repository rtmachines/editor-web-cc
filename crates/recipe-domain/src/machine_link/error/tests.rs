use super::*;
use crate::error_codes::REGISTRY;
use crate::plant::MachineCode;

fn machine() -> MachineCode {
    MachineCode::parse("M1").unwrap()
}

fn every_variant() -> Vec<(LinkError, ErrorCode)> {
    vec![
        (
            LinkError::NoFreshReport { machine: machine() },
            ErrorCode::LNK_001,
        ),
        (
            LinkError::MachineNotReady { machine: machine() },
            ErrorCode::LNK_002,
        ),
        (
            LinkError::LoadRequestActive { machine: machine() },
            ErrorCode::LNK_003,
        ),
        (LinkError::LoadRequestNotFound, ErrorCode::LNK_004),
        (LinkError::ClaimDeadlinePassed, ErrorCode::LNK_005),
        (LinkError::LoadRequestNotPending, ErrorCode::LNK_006),
        (LinkError::ResultDiffers, ErrorCode::LNK_007),
        (LinkError::ResultWithoutClaim, ErrorCode::LNK_008),
        (
            LinkError::BadBody {
                path: String::from("$.machines[0].state"),
            },
            ErrorCode::LNK_009,
        ),
        (LinkError::BadEntryList, ErrorCode::LNK_010),
        (LinkError::ReportNotNewer, ErrorCode::LNK_012),
        (LinkError::ResultFromOtherAccount, ErrorCode::LNK_013),
        (LinkError::VersionNotApproved, ErrorCode::LNK_014),
        (LinkError::VersionNotLoadable, ErrorCode::LNK_015),
        (LinkError::ReportedByOtherRun, ErrorCode::LNK_016),
        (LinkError::NoUnknownResult, ErrorCode::LNK_017),
        (LinkError::LoadRequestIdInUse, ErrorCode::LNK_018),
    ]
}

#[test]
fn each_variant_returns_the_code_of_its_row() {
    for (error, code) in every_variant() {
        assert_eq!(error.code(), code, "{error:?}");
        assert!(REGISTRY.contains(&code), "{code}");
    }
}

#[test]
fn the_variants_cover_each_code_once() {
    let mut codes: Vec<&str> = every_variant()
        .iter()
        .map(|(error, _code)| error.code().as_str())
        .collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), 17);
    assert!(!codes.contains(&"E-LNK-011"));
}

#[test]
fn messages_name_the_values_of_the_variant() {
    let no_report = LinkError::NoFreshReport { machine: machine() };
    assert!(no_report.to_string().contains("M1"));
    let bad = LinkError::BadBody {
        path: String::from("$.machines[0].state"),
    };
    assert_eq!(bad.to_string(), "The request body is not valid.");
}
