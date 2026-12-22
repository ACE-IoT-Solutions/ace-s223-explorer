use super::{expressions, Deserialize, Serialize, Signal, TS};
/// Auditable APAR rule definition, separate from a graph match or evaluation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AparDefinition {
    /// TN1924 Table2 number,1–28.
    pub number: u8,
    /// Applicable modes;1heating,2economizer,3full-OA cooling,4minimum-OA cooling,5unknown.
    pub modes: Vec<u8>,
    /// Published logical fault expression using TN1924 notation.
    pub expression: String,
    /// Measurement channels in addition to occupancy/fan/command mode proofs.
    pub required_signals: Vec<Signal>,
    /// Primary source and exact table.
    pub source: String,
}
/// All28 recognized rules; source pins are in ontology/fdd/sources.json.
#[must_use]
pub fn apar_catalog() -> Vec<AparDefinition> {
    let formulas = [
        "Tsa < Tma + deltaTsf - epsilonT",
        "abs(Tra-Toa) >= deltaTmin AND abs((Tma-Tra)/(Toa-Tra)-minimumOA) > epsilonF",
        "abs(uhc-1) <= epsilonHc AND TsaSetpoint-Tsa >= epsilonT",
        "abs(uhc-1) <= epsilonHc",
        "Toa > TsaSetpoint-deltaTsf+epsilonT",
        "Tsa > Tra-deltaTrf+epsilonT",
        "abs(Tsa-deltaTsf-Tma) > epsilonT",
        "Toa < TsaSetpoint-deltaTsf-epsilonT",
        "Toa > Tco+epsilonT",
        "abs(Toa-Tma) > epsilonT",
        "Tsa > Tma+deltaTsf+epsilonT",
        "Tsa > Tra-deltaTrf+epsilonT",
        "abs(ucc-1) <= epsilonCc AND Tsa-TsaSetpoint >= epsilonT",
        "abs(ucc-1) <= epsilonCc",
        "Toa < Tco-epsilonT",
        "Tsa > Tma+deltaTsf+epsilonT",
        "Tsa > Tra-deltaTrf+epsilonT",
        "abs(Tra-Toa) >= deltaTmin AND abs((Tma-Tra)/(Toa-Tra)-minimumOA) > epsilonF",
        "abs(ucc-1) <= epsilonCc AND Tsa-TsaSetpoint >= epsilonT",
        "abs(ucc-1) <= epsilonCc",
        "ucc > epsilonCc AND uhc > epsilonHc AND epsilonD < ud < 1-epsilonD",
        "uhc > epsilonHc AND ucc > epsilonCc",
        "uhc > epsilonHc AND ud > epsilonD",
        "epsilonD < ud < 1-epsilonD AND ucc > epsilonCc",
        "abs(Tsa-TsaSetpoint) > epsilonT",
        "Tma < min(Tra,Toa)-epsilonT",
        "Tma > max(Tra,Toa)+epsilonT",
        "mode transitions in trailing hour > maximumTransitionsPerHour",
    ];
    formulas
        .iter()
        .enumerate()
        .map(|(index, formula)| {
            let number = index as u8 + 1;
            AparDefinition {
                number,
                modes: (1..=5)
                    .filter(|mode| expressions::applicable(number, *mode))
                    .collect(),
                expression: (*formula).into(),
                required_signals: expressions::required(number).to_vec(),
                source: "https://doi.org/10.6028/NIST.TN.1924 Table2".into(),
            }
        })
        .collect()
}
