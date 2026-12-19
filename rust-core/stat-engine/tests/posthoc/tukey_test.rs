use super::common;
use stat_engine::{method_descriptor, run_method, MethodStatus, ResultBlock, POSTHOC_TUKEY_ID};

#[test]
fn tukey_kramer_covers_four_saved_dgps_and_baseline_ground_truth() {
    let descriptor = method_descriptor(POSTHOC_TUKEY_ID).expect("registry entry");
    assert_eq!(descriptor.status, MethodStatus::Implemented);
    assert!(descriptor
        .references
        .iter()
        .any(|r| r.id == "tukey-1949" && r.verified));
    for scenario in [
        "baseline",
        "heterogeneous_nonlinear",
        "heavy_tailed_heteroskedastic",
        "edge_missing",
    ] {
        let data = common::data("tukey", scenario);
        let result = run_method(&data, &common::request(&data, POSTHOC_TUKEY_ID)).unwrap();
        let table = common::table(&result);
        assert_eq!(table.rows.len(), 3, "{scenario}");
        for row in 0..3 {
            let p = common::number(table, row, "p_adjusted");
            let lo = common::number(table, row, "lower");
            let hi = common::number(table, row, "upper");
            let difference = common::number(table, row, "difference");
            assert!((0.0..=1.0).contains(&p), "{scenario}: {p}");
            assert!(
                lo <= difference && difference <= hi,
                "Tukey interval must include its estimate"
            );
        }
        if scenario == "baseline" {
            assert!((common::number(table, 0, "difference") + 2.0).abs() < 1e-12);
            assert!((common::number(table, 1, "difference") + 5.0).abs() < 1e-12);
            assert!((common::number(table, 2, "difference") + 3.0).abs() < 1e-12);
        }
        if scenario == "edge_missing" {
            assert!(!result.warnings.is_empty());
        }
        assert!(result
            .blocks
            .iter()
            .any(|b| matches!(b, ResultBlock::Table(_))));
    }
}
