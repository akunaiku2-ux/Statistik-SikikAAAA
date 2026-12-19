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
