// Small dense partial-pivot LU. Factor once per distinct integration interval;
// no external native BLAS or platform-specific numerical backend is required.
pub(super) struct Lu {
    a: Vec<Vec<f64>>,
    pivots: Vec<usize>,
}
impl Lu {
    pub(super) fn new(mut a: Vec<Vec<f64>>) -> Result<Self, String> {
        let n = a.len();
        let mut pivots = Vec::with_capacity(n);
        for k in 0..n {
            let pivot = (k..n)
                .max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))
                .unwrap();
            if !a[pivot][k].is_finite() || a[pivot][k].abs() <= f64::MIN_POSITIVE {
                return Err("Singular thermal network: every massless component needs a path to storage or a prescribed temperature".into());
            }
            a.swap(k, pivot);
            pivots.push(pivot);
            for i in k + 1..n {
                a[i][k] /= a[k][k];
                for j in k + 1..n {
                    a[i][j] -= a[i][k] * a[k][j];
                }
            }
        }
        Ok(Self { a, pivots })
    }
    pub(super) fn solve(&self, mut b: Vec<f64>) -> Vec<f64> {
        for (k, &pivot) in self.pivots.iter().enumerate() {
            b.swap(k, pivot);
        }
        for k in 0..b.len() {
            for i in k + 1..b.len() {
                b[i] -= self.a[i][k] * b[k];
            }
        }
        for i in (0..b.len()).rev() {
            for j in i + 1..b.len() {
                b[i] -= self.a[i][j] * b[j];
            }
            b[i] /= self.a[i][i];
        }
        b
    }
}
