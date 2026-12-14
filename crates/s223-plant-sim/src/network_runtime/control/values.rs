use super::*;
pub(super) fn scalar(value: &ControlValue) -> Result<Scalar, String> {
    match value {
        ControlValue::Real(v) if v.is_finite() => Ok(Scalar::Real(*v)),
        ControlValue::Integer(v) if v.unsigned_abs() <= 9_007_199_254_740_991 => Ok(Scalar::Integer(*v)),
        ControlValue::Boolean(v) => Ok(Scalar::Boolean(*v)),
        _ => Err("Inputs must be finite Real, safe Integer or Boolean values with the exact declared array shape".into()),
    }
}
pub(super) fn flatten(
    value: &ControlValue,
    shape: &[usize],
    out: &mut Vec<Scalar>,
) -> Result<(), String> {
    if let Some((size, rest)) = shape.split_first() {
        let ControlValue::Array(values) = value else {
            return Err("Expected nested array matching declared input dimensions".into());
        };
        if values.len() != *size {
            return Err(format!(
                "Array extent must be {size}; found {}",
                values.len()
            ));
        }
        for value in values {
            flatten(value, rest, out)?;
        }
    } else {
        out.push(scalar(value)?);
    }
    Ok(())
}
pub(super) fn nested(values: &[Scalar], shape: &[usize]) -> Result<ControlValue, String> {
    if let Some((size, rest)) = shape.split_first() {
        let stride = rest.iter().product::<usize>();
        (0..*size)
            .map(|i| nested(&values[i * stride..(i + 1) * stride], rest))
            .collect::<Result<Vec<_>, _>>()
            .map(ControlValue::Array)
    } else {
        match values
            .first()
            .copied()
            .ok_or("Output has no scalar value")?
        {
            Scalar::Real(v) if v.is_finite() => Ok(ControlValue::Real(v)),
            Scalar::Integer(v) if v.unsigned_abs() <= 9_007_199_254_740_991 => {
                Ok(ControlValue::Integer(v))
            }
            Scalar::Boolean(v) => Ok(ControlValue::Boolean(v)),
            _ => Err("Output is nonfinite or outside the safe integer range".into()),
        }
    }
}
