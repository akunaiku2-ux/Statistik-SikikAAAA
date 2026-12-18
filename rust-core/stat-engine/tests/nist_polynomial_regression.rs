use stat_data::{Column, ColumnData, Dataset};
use stat_engine::{
    fit_ols, run_method, CompatibilityProfile, MethodOptionValue, MethodRequest, ResultBlock,
    TableCell, OLS_ID,
};
use stat_linalg::Matrix;

type Observation = (f64, f64);
type CertifiedParameter = (f64, f64);

struct NistPolynomialCase {
    name: &'static str,
    fixture: &'static str,
    rows: usize,
    degree: usize,
}

const CASES: [NistPolynomialCase; 2] = [
    NistPolynomialCase {
        name: "Wampler1",
        fixture: include_str!("data/Wampler1.dat"),
        rows: 21,
        degree: 5,
    },
    NistPolynomialCase {
        name: "Filip",
        fixture: include_str!("data/Filip.dat"),
        rows: 82,
        degree: 10,
    },
];

fn parse_case(case: &NistPolynomialCase) -> (Vec<Observation>, Vec<CertifiedParameter>) {
    let data_section = case
        .fixture
        .rsplit("Data:")
        .next()
        .expect("NIST fixture contains a data section");
    let mut observations = Vec::new();
    for line in data_section.lines() {
        let mut fields = line.split_whitespace();
        let (Some(response), Some(predictor), None) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let (Ok(response), Ok(predictor)) = (response.parse::<f64>(), predictor.parse::<f64>())
        else {
            continue;
        };
        observations.push((response, predictor));
        if observations.len() == case.rows {
            break;
        }
    }
    assert_eq!(observations.len(), case.rows, "{} data rows", case.name);

    let certified_section = case
        .fixture
        .split("Certified Values")
        .nth(1)
        .expect("NIST fixture contains certified values")
        .split("Certified Analysis")
        .next()
        .expect("certified values section has an end marker");
    let mut certified = Vec::new();
    for line in certified_section.lines() {
        let mut fields = line.split_whitespace();
        let Some(parameter) = fields.next() else {
            continue;
        };
        if !parameter
            .strip_prefix('B')
            .is_some_and(|index| index.parse::<usize>().is_ok())
        {
            continue;
        }
        let (Some(estimate), Some(standard_error)) = (fields.next(), fields.next()) else {
            continue;
        };
        certified.push((
            estimate
                .parse::<f64>()
                .expect("certified estimate is numeric"),
            standard_error
                .parse::<f64>()
                .expect("certified standard error is numeric"),
        ));
    }
    assert_eq!(certified.len(), case.degree + 1, "{} parameters", case.name);
    (observations, certified)
}

fn nist_tolerance(certified: f64) -> f64 {
    1.0e-10 * certified.abs().max(1.0)
}

fn assert_certified(case: &NistPolynomialCase, actual: f64, certified: f64, statistic: &str) {
    let tolerance = nist_tolerance(certified);
    assert!(
        (actual - certified).abs() <= tolerance,
        "{} {statistic}: actual={actual:.17e}, certified={certified:.17e}, difference={:.17e}, unchanged tolerance={tolerance:.17e}",
        case.name,
        (actual - certified).abs()
    );
}

fn check_polynomial_case(case: &NistPolynomialCase) {
    let (observations, certified) = parse_case(case);
    let response = observations
        .iter()
        .map(|(response, _)| *response)
        .collect::<Vec<_>>();
    let x = observations
        .iter()
        .map(|(_, predictor)| *predictor)
        .collect::<Vec<_>>();

    let mut predictor_values = Vec::with_capacity(case.rows * case.degree);
    let mut columns = vec![Column::new(
        "y",
        ColumnData::F64(response.iter().copied().map(Some).collect()),
    )
    .expect("NIST response column is valid")];
    let mut generated_columns = (0..case.degree)
        .map(|_| Vec::with_capacity(case.rows))
        .collect::<Vec<_>>();
    for predictor in &x {
        for degree in 1..=case.degree {
            let value = predictor.powi(degree as i32);
            predictor_values.push(value);
            generated_columns[degree - 1].push(Some(value));
        }
    }
    for (index, values) in generated_columns.into_iter().enumerate() {
        let name = format!("x{}", index + 1);
        columns
            .push(Column::new(name, ColumnData::F64(values)).expect("NIST power column is valid"));
    }

    let predictors = Matrix::new(case.rows, case.degree, predictor_values)
        .expect("NIST power design has the expected shape");
    let fit = fit_ols(&predictors, &response, true).expect("NIST polynomial OLS fit succeeds");
    assert_eq!(fit.nobs, case.rows);
    assert_eq!(fit.n_parameters, case.degree + 1);
    assert_eq!(fit.coefficients.len(), certified.len());
    assert_eq!(fit.coefficient_standard_errors.len(), certified.len());
    for (index, (expected_estimate, expected_standard_error)) in certified.iter().enumerate() {
        assert_certified(
            case,
            fit.coefficients[index],
            *expected_estimate,
            "estimate",
        );
        assert_certified(
            case,
            fit.coefficient_standard_errors[index],
            *expected_standard_error,
            "standard error",
        );
    }
    assert!(fit.sse.is_finite() && fit.sse >= 0.0);
    assert!(fit.residual_std_error.is_finite());
    assert_eq!(fit.fitted_values.len(), case.rows);
    assert_eq!(fit.residuals.len(), case.rows);
    for row in 0..case.rows {
        assert!(fit.fitted_values[row].is_finite());
        assert!(fit.residuals[row].is_finite());
        assert!(
            (fit.fitted_values[row] + fit.residuals[row] - response[row]).abs()
                <= f64::EPSILON * (1.0 + response[row].abs()),
            "{} fitted/residual identity failed at row {row}",
            case.name
        );
    }

    let dataset = Dataset::new("nist", case.name, case.rows, columns)
        .expect("NIST dataset columns have matching lengths");
    let mut request = MethodRequest::new(OLS_ID, "nist", CompatibilityProfile::Neutral);
    request
        .roles
        .insert("dependent".to_owned(), vec!["y".to_owned()]);
    request.roles.insert(
        "predictors".to_owned(),
        (1..=case.degree).map(|index| format!("x{index}")).collect(),
    );
    request.options.insert(
        "include_intercept".to_owned(),
        MethodOptionValue::Boolean(true),
    );
    let result = run_method(&dataset, &request).expect("OLS facade dispatch succeeds");
    let ResultBlock::Table(table) = &result.blocks[0] else {
        panic!("OLS output begins with a coefficient table");
    };
    assert_eq!(table.id, "ols.coefficients");
    assert_eq!(table.rows.len(), certified.len());
    for (index, (expected_estimate, expected_standard_error)) in certified.iter().enumerate() {
        let estimate = match &table.rows[index][1] {
            TableCell::Number(Some(value)) => *value,
            _ => panic!("{} estimate {index} should be numeric", case.name),
        };
        let standard_error = match &table.rows[index][2] {
            TableCell::Number(Some(value)) => *value,
            _ => panic!("{} standard error {index} should be numeric", case.name),
        };
        assert_certified(case, estimate, *expected_estimate, "facade estimate");
        assert_certified(
            case,
            standard_error,
            *expected_standard_error,
            "facade standard error",
        );
    }
}

#[test]
fn nist_wampler1_polynomial_ols_matches_certified_values() {
    check_polynomial_case(&CASES[0]);
}

#[test]
fn nist_filip_polynomial_ols_matches_certified_values() {
    check_polynomial_case(&CASES[1]);
}
