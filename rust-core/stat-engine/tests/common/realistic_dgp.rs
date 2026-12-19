//! Seeded, dependency-free DGPs shared by statistical integration tests.

#[derive(Clone, Copy, Debug)]
pub enum Scenario {
    Baseline,
    Heterogeneous,
    HeavyTailed,
    EdgeMissing,
}

#[derive(Clone, Copy)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn uniform_open(&mut self) -> f64 {
        let mantissa = self.next_u64() >> 11;
        (mantissa as f64 + 0.5) / ((1_u64 << 53) as f64)
    }

    fn normal(&mut self) -> f64 {
        let radius = (-2.0 * self.uniform_open().ln()).sqrt();
        radius * (std::f64::consts::TAU * self.uniform_open()).cos()
    }
}

/// Returns values from a known normality DGP; `None` represents an injected NA.
#[allow(dead_code)]
pub fn anderson_darling_values(scenario: Scenario) -> Vec<Option<f64>> {
    let (seed, n) = match scenario {
        Scenario::Baseline => (0xAD_2026_0001, 1_000),
        Scenario::Heterogeneous => (0xAD_2026_0002, 1_000),
        Scenario::HeavyTailed => (0xAD_2026_0003, 1_000),
        Scenario::EdgeMissing => (0xAD_2026_0004, 500),
    };
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|index| {
            if matches!(scenario, Scenario::EdgeMissing) && (17..25).contains(&index) {
                return None;
            }
            let value = match scenario {
                Scenario::Baseline | Scenario::EdgeMissing => rng.normal(),
                Scenario::Heterogeneous => {
                    let latent = rng.normal();
                    if rng.uniform_open() < 0.12 {
                        0.4 + 1.8 * latent
                    } else {
                        latent
                    }
                }
                Scenario::HeavyTailed => {
                    let chi_square = (0..5).map(|_| rng.normal().powi(2)).sum::<f64>();
                    rng.normal() / (chi_square / 5.0).sqrt()
                }
            };
            Some(value)
        })
        .collect()
}

/// Seeded numeric samples for the summary and exploratory-descriptives methods.
///
/// Each scenario has at least 500 stored rows. The edge scenario deliberately
/// has only 18 observed values to exercise small-effective-sample behavior.
#[allow(dead_code)]
pub fn descriptive_values(scenario: Scenario) -> Vec<Option<f64>> {
    let (seed, rows) = match scenario {
        Scenario::Baseline => (0xD5_2026_0001, 1_000),
        Scenario::Heterogeneous => (0xD5_2026_0002, 1_000),
        Scenario::HeavyTailed => (0xD5_2026_0003, 1_000),
        Scenario::EdgeMissing => (0xD5_2026_0004, 500),
    };
    let mut rng = Rng::new(seed);
    (0..rows)
        .map(|index| match scenario {
            Scenario::Baseline => Some(2.0 + 3.0 * rng.normal()),
            Scenario::Heterogeneous => {
                let latent = rng.normal();
                let contamination = if rng.uniform_open() < 0.08 { 4.0 } else { 1.0 };
                Some(contamination * (0.45 * latent).exp())
            }
            Scenario::HeavyTailed => {
                let chi_square = (0..5).map(|_| rng.normal().powi(2)).sum::<f64>();
                Some(1.5 * rng.normal() / (chi_square / 5.0).sqrt())
            }
            Scenario::EdgeMissing => {
                if index >= 482 {
                    Some(((index - 482) / 2) as f64 - 4.0)
                } else {
                    None
                }
            }
        })
        .collect()
}

/// Seeded ordinal category values for one-way frequency distributions.
#[allow(dead_code)]
pub fn frequency_values(scenario: Scenario) -> Vec<Option<i64>> {
    let (seed, rows) = match scenario {
        Scenario::Baseline => (0xF1_2026_0001, 1_000),
        Scenario::Heterogeneous => (0xF1_2026_0002, 1_000),
        Scenario::HeavyTailed => (0xF1_2026_0003, 1_000),
        Scenario::EdgeMissing => (0xF1_2026_0004, 500),
    };
    let mut rng = Rng::new(seed);
    (0..rows)
        .map(|index| match scenario {
            Scenario::Baseline => Some((index % 3) as i64),
            Scenario::Heterogeneous => {
                let draw = rng.uniform_open();
                Some(if draw < 0.76 {
                    0
                } else if draw < 0.95 {
                    1
                } else {
                    2
                })
            }
            Scenario::HeavyTailed => {
                let cluster = index / 25;
                let cluster_share = ((cluster * 37 % 101) as f64) / 100.0;
                let rare_probability = 0.015 + cluster_share * 0.14;
                let draw = rng.uniform_open();
                Some(if draw < 0.55 - rare_probability {
                    0
                } else if draw < 0.90 {
                    1
                } else if draw < 0.99 {
                    2
                } else {
                    3
                })
            }
            Scenario::EdgeMissing => {
                if index >= 492 {
                    Some(((index - 492) % 3) as i64)
                } else {
                    None
                }
            }
        })
        .collect()
}

/// Deterministic contingency-table DGPs; each listed cell count is a truth.
#[allow(dead_code)]
pub fn association_rows(scenario: Scenario) -> Vec<(Option<i64>, Option<i64>)> {
    let (seed, cells): (u64, &[(i64, i64, usize)]) = match scenario {
        Scenario::Baseline => (
            0xA5_2026_0001,
            &[(0, 0, 250), (0, 1, 250), (1, 0, 250), (1, 1, 250)],
        ),
        Scenario::Heterogeneous => (
            0xA5_2026_0002,
            &[
                (0, 0, 240),
                (0, 1, 20),
                (0, 2, 70),
                (1, 0, 20),
                (1, 1, 300),
                (1, 2, 20),
                (2, 0, 70),
                (2, 1, 20),
                (2, 2, 240),
            ],
        ),
        Scenario::HeavyTailed => (
            0xA5_2026_0003,
            &[(0, 0, 760), (0, 1, 40), (1, 0, 80), (1, 1, 120)],
        ),
        Scenario::EdgeMissing => (
            0xA5_2026_0004,
            &[(0, 0, 2), (0, 1, 1), (1, 0, 1), (1, 1, 4)],
        ),
    };
    let mut rows = Vec::new();
    if matches!(scenario, Scenario::EdgeMissing) {
        rows.resize(492, (None, None));
    }
    for (row, column, count) in cells {
        rows.extend(std::iter::repeat_n((Some(*row), Some(*column)), *count));
    }
    let mut rng = Rng::new(seed);
    for index in (1..rows.len()).rev() {
        let swap = (rng.next_u64() as usize) % (index + 1);
        rows.swap(index, swap);
    }
    rows
}

/// Returns (group code, value) rows for location-robust variance testing.
#[allow(dead_code)]
pub fn brown_forsythe_rows(scenario: Scenario) -> Vec<(i64, Option<f64>)> {
    let mut rng = Rng::new(match scenario {
        Scenario::Baseline => 0xBF_2026_0001,
        Scenario::Heterogeneous => 0xBF_2026_0002,
        Scenario::HeavyTailed => 0xBF_2026_0003,
        Scenario::EdgeMissing => 0xBF_2026_0004,
    });
    let sizes = [400, 400, 400];
    let mut rows = Vec::with_capacity(sizes.iter().sum());
    for (group, n) in sizes.into_iter().enumerate() {
        for index in 0..n {
            let missing_at = [23, 26, 30][group];
            if matches!(scenario, Scenario::EdgeMissing) && index == missing_at {
                rows.push((group as i64, None));
                continue;
            }
            let location = (group as f64 - 1.0) * 2.5;
            let value = match scenario {
                Scenario::Baseline | Scenario::EdgeMissing => location + rng.normal(),
                Scenario::Heterogeneous => {
                    let scale = [0.55, 1.0, 2.0][group];
                    location + scale * rng.normal()
                }
                Scenario::HeavyTailed => {
                    let chi_square = (0..5).map(|_| rng.normal().powi(2)).sum::<f64>();
                    let scale = [0.65, 1.0, 1.9][group];
                    location + scale * rng.normal() / (chi_square / 5.0).sqrt()
                }
            };
            rows.push((group as i64, Some(value)));
        }
    }
    rows
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct AncovaRow {
    pub group: i64,
    pub x: f64,
    pub duplicate_x: f64,
    pub outcome: Option<f64>,
}

/// Deterministic three-arm ANCOVA DGPs with confounding, slope heterogeneity,
/// heteroskedastic heavy tails, and a missing/collinear edge scenario.
#[allow(dead_code)]
pub fn ancova_rows(scenario: Scenario) -> Vec<AncovaRow> {
    let (seed, n) = match scenario {
        Scenario::Baseline => (0xAC_2026_0001, 750),
        Scenario::Heterogeneous => (0xAC_2026_0002, 750),
        Scenario::HeavyTailed => (0xAC_2026_0003, 750),
        Scenario::EdgeMissing => (0xAC_2026_0004, 600),
    };
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|index| {
            let group = (index % 3) as i64;
            let x = rng.normal() + group as f64 * 0.35;
            let error = match scenario {
                Scenario::HeavyTailed => {
                    let chi_square = (0..3).map(|_| rng.normal().powi(2)).sum::<f64>();
                    0.9 * (1.0 + 0.2 * x.abs()) * rng.normal() / (chi_square / 3.0).sqrt()
                }
                _ => rng.normal() * 0.9,
            };
            let effect = match scenario {
                Scenario::Baseline | Scenario::EdgeMissing => 1.25 * group as f64,
                Scenario::Heterogeneous => 1.0 * group as f64,
                Scenario::HeavyTailed => 0.9 * group as f64,
            };
            let slope = match scenario {
                Scenario::Heterogeneous => 0.55 + 0.22 * group as f64,
                _ => 0.72,
            };
            let outcome = 2.0
                + effect
                + slope * x
                + if matches!(scenario, Scenario::Heterogeneous) {
                    0.06 * x * x
                } else {
                    0.0
                }
                + error;
            AncovaRow {
                group,
                x,
                duplicate_x: 2.0 * x,
                outcome: if matches!(scenario, Scenario::EdgeMissing) && index % 19 == 0 {
                    None
                } else {
                    Some(outcome)
                },
            }
        })
        .collect()
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ManovaRow {
    pub group: i64,
    pub first: Option<f64>,
    pub second: Option<f64>,
}

/// Deterministic correlated two-response MANOVA DGPs with multivariate normal,
/// heterogeneous-effect, heavy-tailed, and near-collinear/missing scenarios.
#[allow(dead_code)]
pub fn manova_rows(scenario: Scenario) -> Vec<ManovaRow> {
    let (seed, n) = match scenario {
        Scenario::Baseline => (0xA1_2026_0001, 750),
        Scenario::Heterogeneous => (0xA1_2026_0002, 750),
        Scenario::HeavyTailed => (0xA1_2026_0003, 750),
        Scenario::EdgeMissing => (0xA1_2026_0004, 600),
    };
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|index| {
            let group = (index % 3) as i64;
            let e1 = match scenario {
                Scenario::HeavyTailed => {
                    let chi_square = (0..3).map(|_| rng.normal().powi(2)).sum::<f64>();
                    rng.normal() / (chi_square / 3.0).sqrt()
                }
                _ => rng.normal(),
            };
            let e2 = match scenario {
                Scenario::HeavyTailed => {
                    let chi_square = (0..3).map(|_| rng.normal().powi(2)).sum::<f64>();
                    rng.normal() / (chi_square / 3.0).sqrt()
                }
                _ => rng.normal(),
            };
            let (mean1, mean2) = match scenario {
                Scenario::Baseline => (0.8 * group as f64, -0.45 * group as f64),
                Scenario::Heterogeneous => (
                    0.55 * group as f64 + 0.12 * (group as f64).powi(2),
                    0.6 * group as f64,
                ),
                Scenario::HeavyTailed => (0.7 * group as f64, -0.35 * group as f64),
                Scenario::EdgeMissing => (0.4 * group as f64, 0.4 * group as f64),
            };
            let first = mean1
                + if matches!(scenario, Scenario::HeavyTailed) {
                    0.8
                } else {
                    1.0
                } * e1;
            let second = if matches!(scenario, Scenario::EdgeMissing) {
                mean2 + 0.999 * (first - mean1) + 0.015 * e2
            } else {
                mean2 + 0.55 * e1 + 0.84 * e2
            };
            let missing = matches!(scenario, Scenario::EdgeMissing) && index % 23 == 0;
            ManovaRow {
                group,
                first: (!missing).then_some(first),
                second: (!missing).then_some(second),
            }
        })
        .collect()
}
