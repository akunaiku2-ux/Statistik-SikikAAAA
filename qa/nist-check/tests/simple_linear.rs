use stat_linalg::Matrix;

fn check_linear(data: &str, intercept: bool, expected_rows: usize) {
    let mut certified = Vec::new();
    let mut rows = Vec::new();
    let mut in_data = false;
    for line in data.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.first() == Some(&"Data:") && parts.get(1) == Some(&"y") {
            in_data = true;
            continue;
        }
        if in_data && !parts.is_empty() {
            assert_eq!(parts.len(), 2);
            rows.push((
                parts[0].parse::<f64>().expect("response"),
                parts[1].parse::<f64>().expect("predictor"),
            ));
        } else if !in_data && parts.len() >= 3 {
            let name = parts[0];
            if name.len() == 2 && name.starts_with('B') && name[1..].parse::<usize>().is_ok() {
                let coefficient: f64 = parts[1].parse().expect("certified coefficient");
                certified.push(coefficient);
            }
        }
    }
    assert_eq!(rows.len(), expected_rows);
    assert_eq!(certified.len(), if intercept { 2 } else { 1 });
    let mut design = Vec::new();
    let mut response = Vec::new();
    for (y, x) in rows {
        if intercept {
            design.push(1.0);
        }
        design.push(x);
        response.push(y);
    }
    let matrix = Matrix::new(expected_rows, certified.len(), design).expect("valid design");
    let estimates = matrix
        .solve_least_squares(&response)
        .expect("full-rank design");
    assert_eq!(estimates.len(), certified.len());
    for (actual, expected) in estimates.iter().zip(&certified) {
        let tolerance = 1e-10 * expected.abs().max(1.0);
        assert!(
            (actual - expected).abs() <= tolerance,
            "Rust={actual:.17e}, NIST={expected:.17e}, abs diff={:.17e}, tolerance={tolerance:.17e}",
            (actual - expected).abs()
        );
    }
}

#[test]
fn norris_linear_with_intercept() {
    check_linear(
        include_str!("../../../tools/oracle_r/nist/Norris.dat"),
        true,
        36,
    );
}

#[test]
fn noint1_linear_without_intercept() {
    check_linear(
        include_str!("../../../tools/oracle_r/nist/NoInt1.dat"),
        false,
        11,
    );
}
