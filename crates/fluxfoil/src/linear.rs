//! Weighted linear least squares on the few unknowns of a calibration or a flux.

/// The matrix `G` with `solution = G · observations`, one row per unknown.
///
/// `design` has one row per observation. `None` means the observations do not
/// determine every unknown.
pub fn estimator(design: &[Vec<f64>], variances: &[f64]) -> Option<Vec<Vec<f64>>> {
    let unknowns = design.first()?.len();
    // Unit columns keep the pivot test independent of the units.
    let scale: Vec<f64> = (0..unknowns)
        .map(|k| {
            design
                .iter()
                .zip(variances)
                .map(|(row, v)| row[k] * row[k] / v)
                .sum::<f64>()
                .sqrt()
        })
        .collect();
    let mut rows: Vec<Vec<f64>> = (0..unknowns)
        .map(|i| {
            let normal = (0..unknowns).map(|k| {
                design
                    .iter()
                    .zip(variances)
                    .map(|(row, v)| row[i] * row[k] / v)
                    .sum::<f64>()
                    / (scale[i] * scale[k])
            });
            let right = design
                .iter()
                .zip(variances)
                .map(|(row, v)| row[i] / (v * scale[i]));
            normal.chain(right).collect()
        })
        .collect();
    eliminate(&mut rows)?;
    Some(
        rows.iter()
            .zip(&scale)
            .map(|(row, s)| row[unknowns..].iter().map(|x| x / s).collect())
            .collect(),
    )
}

/// None when the matrix has no inverse.
pub fn inverse(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let size = matrix.len();
    let mut rows: Vec<Vec<f64>> = matrix
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let identity = (0..size).map(|k| if i == k { 1.0 } else { 0.0 });
            row.iter().copied().chain(identity).collect()
        })
        .collect();
    eliminate(&mut rows)?;
    Some(rows.into_iter().map(|row| row[size..].to_vec()).collect())
}

/// Gauss-Jordan elimination that leaves the identity on the left.
fn eliminate(rows: &mut [Vec<f64>]) -> Option<()> {
    const SINGULAR: f64 = 1e-10;
    for pivot in 0..rows.len() {
        let best = (pivot..rows.len())
            .max_by(|&a, &b| rows[a][pivot].abs().total_cmp(&rows[b][pivot].abs()))?;
        rows.swap(pivot, best);
        let lead = rows[pivot][pivot];
        if lead.is_nan() || lead.abs() < SINGULAR {
            return None;
        }
        rows[pivot].iter_mut().for_each(|x| *x /= lead);
        let pivot_row = rows[pivot].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i != pivot {
                let factor = row[pivot];
                for (x, p) in row.iter_mut().zip(&pivot_row) {
                    *x -= factor * p;
                }
            }
        }
    }
    Some(())
}

/// `G · observations` for plain numbers.
pub fn apply(estimator: &[Vec<f64>], observations: &[f64]) -> Vec<f64> {
    estimator
        .iter()
        .map(|row| row.iter().zip(observations).map(|(g, y)| g * y).sum())
        .collect()
}
