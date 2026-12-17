use stat_linalg::Matrix;

// NIST certifies Longley to a finite number of significant digits. Compare
// at relative 1e-10, with an absolute floor of 1e-10 for near-zero values.
// This is a conditioning-aware NIST benchmark, not the Charter's strict
// absolute 1e-10 Rust-vs-R gate, which must be tested separately.
#[test]
fn longley_coefficients_match_nist_certified_values() {
    let data = include_str!("../../../tools/oracle_r/nist/Longley.dat");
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
            let values: Vec<f64> = parts
                .iter()
                .map(|value| value.parse().expect("numeric Longley data"))
                .collect();
            assert_eq!(values.len(), 7, "expected y and six predictors");
            rows.push(values);
        } else if !in_data && parts.len() >= 3 {
            let name = parts[0];
            if name.len() == 2 && name.starts_with('B') && name[1..].parse::<usize>().is_ok() {
                let index: usize = name[1..].parse().expect("coefficient index");
                assert_eq!(index, certified.len());
                certified.push(parts[1].parse::<f64>().expect("certified coefficient"));
            }
        }
    }
    assert_eq!(rows.len(), 16);
    assert_eq!(certified.len(), 7);
    let mut design = Vec::with_capacity(rows.len() * 7);
    let mut response = Vec::with_capacity(rows.len());
    for row in &rows {
        response.push(row[0]);
        design.push(1.0);
        design.extend_from_slice(&row[1..]);
    }
    let matrix = Matrix::new(rows.len(), 7, design).expect("valid design matrix");
    let estimates = matrix
        .solve_least_squares(&response)
        .expect("Longley design should be full rank");
    assert_eq!(estimates.len(), certified.len());
    for (index, (&actual, &expected)) in estimates.iter().zip(&certified).enumerate() {
        let tolerance = 1e-10 * expected.abs().max(1.0);
        assert!(
            (actual - expected).abs() <= tolerance,
            "coefficient B{index}: Rust={actual:.17e}, NIST={expected:.17e}, abs diff={:.17e}, tolerance={tolerance:.17e}",
            (actual - expected).abs()
        );
    }
}
