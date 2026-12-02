pub(super) fn solve_linear(
    mut rows: Vec<(Vec<f64>, f64)>,
    n: usize,
) -> Result<Vec<f64>, &'static str> {
    let mut pivot_row = 0;
    let mut pivots = Vec::new();
    for col in 0..n {
        let Some(best) = (pivot_row..rows.len())
            .max_by(|a, b| rows[*a].0[col].abs().total_cmp(&rows[*b].0[col].abs()))
            .filter(|r| rows[*r].0[col].abs() > 1e-10)
        else {
            continue;
        };
        rows.swap(pivot_row, best);
        let scale = rows[pivot_row].0[col];
        for j in col..n {
            rows[pivot_row].0[j] /= scale;
        }
        rows[pivot_row].1 /= scale;
        for r in 0..rows.len() {
            if r == pivot_row {
                continue;
            }
            let factor = rows[r].0[col];
            if factor.abs() > 1e-14 {
                for j in col..n {
                    rows[r].0[j] -= factor * rows[pivot_row].0[j];
                }
                rows[r].1 -= factor * rows[pivot_row].1;
            }
        }
        pivots.push(col);
        pivot_row += 1;
        if pivot_row == rows.len() {
            break;
        }
    }
    if rows
        .iter()
        .any(|(a, b)| a.iter().all(|v| v.abs() < 1e-9) && b.abs() > 1e-8)
    {
        return Err("InconsistentFlowConstraints");
    }
    if pivots.len() < n {
        return Err("UnderdeterminedFlowConstraints");
    }
    let mut x = vec![0.0; n];
    for (r, c) in pivots.iter().enumerate() {
        x[*c] = rows[r].1;
    }
    Ok(x)
}
