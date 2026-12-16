use stat_linalg::Matrix;

fn check_certified_linear_fit(
    fixture: &str,
    expected_names: &[&str],
    expected_rows: usize,
    include_intercept: bool,
) {
    let mut certified = Vec::new();
    let mut coefficient_names = Vec::new();
    let mut observations = Vec::new();
    let mut in_data = false;

    for line in fixture.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.first() == Some(&"Data:")
            && parts.get(1) == Some(&"y")
            && parts.get(2) == Some(&"x")
        {
            assert!(!in_data, "fixture has more than one data section");
            in_data = true;
            continue;
        }

        if in_data {
            if parts.is_empty() {
                continue;
            }
            assert_eq!(parts.len(), 2, "observation must contain y and x");
            observations.push((
                parts[0].parse::<f64>().expect("numeric response"),
                parts[1].parse::<f64>().expect("numeric predictor"),
            ));
        } else if let Some(name) = parts.first() {
            let is_coefficient = name.len() == 2
                && name.starts_with('B')
                && name[1..].parse::<usize>().is_ok();
            if is_coefficient {
                assert_eq!(parts.len(), 3, "certified estimate row must have 3 fields");
                coefficient_names.push(*name);
                certified.push(parts[1].parse::<f64>().expect("certified estimate"));
            }
        }
    }

    assert!(in_data, "fixture is missing its data section");
    assert_eq!(observations.len(), expected_rows);
    assert_eq!(coefficient_names.as_slice(), expected_names);
    assert_eq!(certified.len(), expected_names.len());
    assert_eq!(include_intercept, expected_names.first() == Some(&"B0"));

    let mut design = Vec::with_capacity(expected_rows * expected_names.len());
    let mut response = Vec::with_capacity(expected_rows);
    for (y, x) in observations {
        response.push(y);
        if include_intercept {
            design.push(1.0);
        }
        design.push(x);
    }

    let matrix = Matrix::new(expected_rows, expected_names.len(), design)
        .expect("fixture design has valid dimensions");
    let estimates = matrix
        .solve_least_squares(&response)
        .expect("fixture design is full rank");
    assert_eq!(estimates.len(), certified.len());
    for ((name, actual), expected) in expected_names.iter().zip(estimates).zip(certified) {
        assert!(
            (actual - expected).abs() <= 1.0e-10,
            "{name}: fitted={actual:.17e}, NIST-certified={expected:.17e}, absolute difference={:.17e}",
            (actual - expected).abs()
        );
    }
}

#[test]
fn nist_norris_regression_matches_certified_coefficients() {
    check_certified_linear_fit(
        include_str!("data/Norris.dat"),
        &["B0", "B1"],
        36,
        true,
    );
}

#[test]
fn nist_noint1_regression_matches_certified_coefficient() {
    check_certified_linear_fit(
        include_str!("data/NoInt1.dat"),
        &["B1"],
        11,
        false,
    );
}
