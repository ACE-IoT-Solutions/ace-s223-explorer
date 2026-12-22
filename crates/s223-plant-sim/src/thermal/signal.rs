use super::types::*;

impl ThermalSignal {
    pub(super) fn valid(&self) -> bool {
        !self.points.is_empty()
            && self.points.len() <= 10_000
            && self.points[0].time_seconds == 0.0
            && self
                .points
                .iter()
                .all(|p| p.time_seconds.is_finite() && p.value.is_finite())
            && self
                .points
                .windows(2)
                .all(|p| p[0].time_seconds < p[1].time_seconds)
            && self.period_seconds.map_or(true, |period| {
                period.is_finite()
                    && period > 0.0
                    && self.points.last().unwrap().time_seconds <= period
                    && (self.interpolation == ThermalInterpolation::Step
                        || (self.points.last().unwrap().time_seconds == period
                            && self.points.last().unwrap().value == self.points[0].value))
            })
    }
    fn phase(&self, time: f64) -> (f64, f64, f64) {
        let tolerance = 8.0 * f64::EPSILON * time.abs().max(1.0);
        let (base, local) = self.period_seconds.map_or((0.0, time), |period| {
            // Multiplication and modulo need not round a fractional period to
            // the same side of its boundary. Recognize the already-reached
            // boundary at machine precision instead of scheduling it again.
            let nearest = (time / period).round() * period;
            if (time - nearest).abs() <= tolerance {
                (nearest, 0.0)
            } else {
                let base = (time / period).floor() * period;
                (base, time - base)
            }
        });
        (base, local, tolerance)
    }
    pub(super) fn value(&self, time: f64) -> f64 {
        let (_, time, tolerance) = self.phase(time);
        let i = self
            .points
            .partition_point(|p| p.time_seconds <= time + tolerance)
            .saturating_sub(1);
        let p = &self.points[i];
        if self.interpolation == ThermalInterpolation::Linear && i + 1 < self.points.len() {
            let next = &self.points[i + 1];
            p.value
                + (next.value - p.value) * (time - p.time_seconds)
                    / (next.time_seconds - p.time_seconds)
        } else {
            p.value
        }
    }
    // Caller splits every step at all knots and period boundaries. The midpoint
    // is the exact interval average for either supported interpolation, even at jumps.
    pub(super) fn next_event(&self, time: f64) -> f64 {
        let (base, _, tolerance) = self.phase(time);
        self.points
            .iter()
            .find(|p| base + p.time_seconds > time + tolerance)
            .map_or_else(
                || {
                    self.period_seconds
                        .map_or(f64::INFINITY, |period| base + period)
                },
                |p| base + p.time_seconds,
            )
    }
}
