use crate::ControlValue;
use std::collections::BTreeMap;
/// Exact standard PID assignments of the retained private supply-temperature alias.
/// These are compatibility values, not defaults for newly authored standard blocks.
#[must_use]
pub fn legacy_supply_control_parameters() -> BTreeMap<String, ControlValue> {
    BTreeMap::from([
        (
            "controllerType".into(),
            ControlValue::Enumeration("PI".into()),
        ),
        ("k".into(), ControlValue::Real(0.5)),
        ("Ti".into(), ControlValue::Real(60.)),
        ("r".into(), ControlValue::Real(1.)),
        ("yMin".into(), ControlValue::Real(0.)),
        ("yMax".into(), ControlValue::Real(1.)),
        ("reverseActing".into(), ControlValue::Boolean(false)),
    ])
}
