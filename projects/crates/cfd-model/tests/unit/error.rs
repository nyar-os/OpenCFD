use super::*;

#[test]
fn code_strings_are_preserved() {
    assert_eq!(CfdErrorKind::MeshInvalid.code(), "mesh/invalid");
    assert_eq!(
        CfdErrorKind::CapabilityNotImplemented.code(),
        "capability/not-implemented"
    );
    assert_eq!(
        CfdErrorKind::CliMissingArgument.code(),
        "cli/missing-argument"
    );
    assert_eq!(
        CfdErrorKind::WallFunctionInvalid.code(),
        "wallFunction/invalid"
    );
    assert_eq!(CfdErrorKind::DocumentSerialize.code(), "document/serialize");
}

#[test]
fn every_kind_round_trips_through_its_code() {
    for kind in CfdErrorKind::ALL {
        assert_eq!(CfdErrorKind::from_code(kind.code()), Some(*kind));
    }
}

#[test]
fn capability_errors_exit_with_two_and_others_with_one() {
    let capability = CfdError::new(CfdErrorKind::CapabilityNotImplemented, "unsupported");
    assert_eq!(capability.exit_code(), 2);

    let invalid = CfdError::new(CfdErrorKind::MeshInvalid, "bad mesh");
    assert_eq!(invalid.exit_code(), 1);
}

#[test]
fn serialized_shape_is_code_then_message() {
    let error = CfdError::new(CfdErrorKind::SolverUnstable, "unstable");
    let json = serde_json::to_string(&error).expect("serialize");
    assert_eq!(json, r#"{"code":"solver/unstable","message":"unstable"}"#);

    let value: serde_json::Value = serde_json::from_str(&json).expect("parse");
    assert_eq!(value["code"], "solver/unstable");
    assert_eq!(value["message"], "unstable");
}
