use super::*;
use crate::error_codes::REGISTRY;

/// `E-PLT-059` is in the registry and its message holds the machine code (design D5).
#[test]
fn machine_form_mismatch_has_code_e_plt_059_and_its_message() {
    let error = PlantError::MachineFormMismatch {
        code: MachineCode::parse("M8").unwrap(),
    };
    assert_eq!(error.code(), ErrorCode::PLT_059);
    assert_eq!(error.code().as_str(), "E-PLT-059");
    assert!(REGISTRY.contains(&ErrorCode::PLT_059));
    assert_eq!(
        error.to_string(),
        "This form is for a different machine. Reload the page of machine M8 and enter the change again."
    );
}
