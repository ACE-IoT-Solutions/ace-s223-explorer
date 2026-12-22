use super::{AparParameters, Signal, Values};
/// Input channels needed by each canonical TN1924 expression (gating adds commands/proofs).
pub fn required(rule: u8) -> &'static [Signal] {
    use Signal::{Cooling, Damper, Heating, Mixed, Outdoor, Return, Setpoint, Supply};
    match rule {
        1 | 11 | 16 => &[Supply, Mixed],
        2 | 18 => &[Mixed, Return, Outdoor],
        3 => &[Heating, Setpoint, Supply],
        4 => &[Heating],
        5 | 8 => &[Outdoor, Setpoint],
        6 | 12 | 17 => &[Supply, Return],
        7 => &[Supply, Mixed],
        9 | 15 => &[Outdoor],
        10 => &[Outdoor, Mixed],
        13 | 19 => &[Cooling, Supply, Setpoint],
        14 | 20 => &[Cooling],
        21 => &[Cooling, Heating, Damper],
        22 => &[Cooling, Heating],
        23 => &[Heating, Damper],
        24 => &[Damper, Cooling],
        25 => &[Supply, Setpoint],
        26 | 27 => &[Mixed, Return, Outdoor],
        28 => &[],
        _ => &[],
    }
}
pub(super) fn applicable(rule: u8, mode: u8) -> bool {
    match rule {
        1..=4 => mode == 1,
        5..=7 => mode == 2,
        8..=14 => mode == 3,
        15..=20 => mode == 4,
        21..=24 => mode == 5,
        25..=28 => true,
        _ => false,
    }
}
pub(super) fn mode(v: &Values, p: &AparParameters) -> u8 {
    let h = v[&Signal::Heating];
    let c = v[&Signal::Cooling];
    let d = v[&Signal::Damper];
    let eh = p.heating_tolerance;
    let ec = p.cooling_tolerance;
    let ed = p.damper_tolerance;
    if h > eh && d < ed && c < ec {
        1
    } else if h < eh && d > ed && d < 1. - ed && c < ec {
        2
    } else if h < eh && d > 1. - ed && c > ec {
        3
    } else if h < eh && d < ed && c > ec {
        4
    } else {
        5
    }
}
pub(super) fn expression(
    rule: u8,
    v: &Values,
    p: &AparParameters,
    transitions: usize,
) -> Option<bool> {
    use Signal::{Cooling, Damper, Heating, Mixed, Outdoor, Return, Setpoint, Supply};
    if required(rule).iter().any(|s| !v.contains_key(s)) {
        return None;
    }
    let x = |s| v.get(&s).copied().unwrap_or(0.);
    let t = p.temperature_tolerance_c;
    let eh = p.heating_tolerance;
    let ec = p.cooling_tolerance;
    let ed = p.damper_tolerance;
    let s = x(Supply);
    let m = x(Mixed);
    let o = x(Outdoor);
    let r = x(Return);
    let sp = x(Setpoint);
    Some(match rule {
        1 => s < m + p.supply_fan_rise_c - t,
        2 | 18 => {
            if (r - o).abs() < p.minimum_temperature_difference_c {
                return None;
            }
            let min = p.minimum_outdoor_fraction?;
            ((m - r) / (o - r) - min).abs() > p.fraction_tolerance
        }
        3 => (x(Heating) - 1.).abs() <= eh && sp - s >= t,
        4 => (x(Heating) - 1.).abs() <= eh,
        5 => o > sp - p.supply_fan_rise_c + t,
        6 | 12 | 17 => s > r - p.return_fan_rise_c + t,
        7 => (s - p.supply_fan_rise_c - m).abs() > t,
        8 => o < sp - p.supply_fan_rise_c - t,
        9 => o > p.cooling_changeover_c? + t,
        10 => (o - m).abs() > t,
        11 | 16 => s > m + p.supply_fan_rise_c + t,
        13 | 19 => (x(Cooling) - 1.).abs() <= ec && s - sp >= t,
        14 | 20 => (x(Cooling) - 1.).abs() <= ec,
        15 => o < p.cooling_changeover_c? - t,
        21 => x(Cooling) > ec && x(Heating) > eh && x(Damper) > ed && x(Damper) < 1. - ed,
        22 => x(Cooling) > ec && x(Heating) > eh,
        23 => x(Heating) > eh && x(Damper) > ed,
        24 => x(Damper) > ed && x(Damper) < 1. - ed && x(Cooling) > ec,
        25 => (s - sp).abs() > t,
        26 => m < r.min(o) - t,
        27 => m > r.max(o) + t,
        28 => transitions > p.maximum_transitions_per_hour,
        _ => return None,
    })
}
