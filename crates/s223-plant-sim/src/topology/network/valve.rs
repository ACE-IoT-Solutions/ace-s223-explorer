//! Equal-percentage trim: Buildings equalPercentage(R=50,l=0,delta=0.01).
//! The low-stroke polynomial joins positive controllable flow to ideal shutoff.
pub(super) fn characteristic(position: f64) -> f64 {
    let r: f64 = 50.;
    let delta: f64 = 0.01;
    if position < delta / 2. {
        return position * r.powf(delta - 1.) / delta;
    }
    if position > 1.5 * delta {
        return r.powf(position - 1.);
    }
    let p = r.powf(1.5 * delta);
    let q = delta * p * r.ln();
    let a = (q - 2. * p + 2. * r.powf(delta)) / (delta.powi(3) * r);
    let b = (-5. * q + 12. * p - 13. * r.powf(delta)) / (2. * delta.powi(2) * r);
    let c = (7. * q - 18. * p + 24. * r.powf(delta)) / (4. * delta * r);
    let d = (-3. * q + 8. * p - 9. * r.powf(delta)) / (8. * r);
    (d + position * (c + position * (b + position * a))).max(0.)
}

#[cfg(test)]
mod tests {
    use super::characteristic;
    #[test]
    fn published_equal_percentage_trim_has_shutoff_full_open_and_constant_ratio() {
        assert_eq!(characteristic(0.), 0.);
        assert_eq!(characteristic(1.), 1.);
        assert!((characteristic(0.5) - 1. / 50_f64.sqrt()).abs() < 1e-12);
        assert!((characteristic(0.6) / characteristic(0.5) - 50_f64.powf(0.1)).abs() < 1e-12);
        for i in 1..=1000 {
            assert!(characteristic(i as f64 / 1000.) >= characteristic((i - 1) as f64 / 1000.));
        }
    }
}
