use darkmatter::{compile, interpret};

#[test]
fn specification_valid_examples_execute_expected_results() {
    let cases: [(&str, &str, i64); 3] = [
        (
            "valid_arithmetic.dm",
            include_str!("fixtures/valid_arithmetic.dm"),
            42,
        ),
        (
            "valid_precedence.dm",
            include_str!("fixtures/valid_precedence.dm"),
            17,
        ),
        (
            "valid_negative_remainder.dm",
            include_str!("fixtures/valid_negative_remainder.dm"),
            -1,
        ),
    ];

    for (name, source, expected) in cases {
        let program = compile(source).unwrap_or_else(|error| {
            panic!(
                "{name}: unexpected compile error {}: {}",
                error.code, error.message
            )
        });
        assert_eq!(
            interpret(&program).expect("valid fixture should execute"),
            expected,
            "{name}"
        );
    }
}

#[test]
fn specification_invalid_examples_report_expected_diagnostics() {
    let cases: [(&str, &str, &str); 5] = [
        (
            "invalid_unresolved_name.dm",
            include_str!("fixtures/invalid_unresolved_name.dm"),
            "DM3003",
        ),
        (
            "invalid_use_before_declaration.dm",
            include_str!("fixtures/invalid_use_before_declaration.dm"),
            "DM3003",
        ),
        (
            "invalid_duplicate_binding.dm",
            include_str!("fixtures/invalid_duplicate_binding.dm"),
            "DM3002",
        ),
        (
            "invalid_missing_return.dm",
            include_str!("fixtures/invalid_missing_return.dm"),
            "DM2002",
        ),
        (
            "invalid_function_parameters.dm",
            include_str!("fixtures/invalid_function_parameters.dm"),
            "DM2001",
        ),
    ];

    for (name, source, expected_code) in cases {
        let error = compile(source).expect_err(name);
        assert_eq!(error.code, expected_code, "{name}");
    }
}

#[test]
fn specification_runtime_error_examples_report_expected_codes() {
    let cases: [(&str, &str, &str); 2] = [
        (
            "runtime_division_by_zero.dm",
            include_str!("fixtures/runtime_division_by_zero.dm"),
            "DM4002",
        ),
        (
            "runtime_overflow.dm",
            include_str!("fixtures/runtime_overflow.dm"),
            "DM4001",
        ),
    ];

    for (name, source, expected_code) in cases {
        let program = compile(source).expect(name);
        let error = interpret(&program).expect_err(name);
        assert_eq!(error.code, expected_code, "{name}");
    }
}
