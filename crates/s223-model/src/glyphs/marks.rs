//! Family geometry resolved against the actual pinned S223 ancestry.
pub(super) fn mark(class: &str) -> &'static str {
    let is = |parent| crate::class_is_a(class, parent);
    if is("ThreeWayValve") {
        return "<path d='M1 5l23 11L1 27zM47 5L24 16l23 11zM13 32l11-16 11 16z'/>";
    }
    if is("Valve") {
        return "<path d='M0 0l48 32V0L0 32z'/>";
    }
    if is("HeatingCoil") {
        return "<rect width='48' height='32'/><path d='M4 27l8-22 8 22 8-22 8 22 8-22M20 16h8m-4-4v8'/>";
    }
    if is("CoolingCoil") {
        // Portal notation: coil geometry plus a separate cooling-service pictogram.
        // A minus lost inside the zigzag was not legible in the blind review.
        return "<g class='cooling-coil'><rect width='48' height='32'/><path class='coil-tube' d='M3 27l5-22 5 22 5-22 5 22'/><path class='cooling-service' d='M35 5v22M26 11l18 10M26 21l18-10M32 7l3 3 3-3M32 25l3-3 3 3M27 14l4-1-1-4M40 23l-1-4 4-1M27 18l4 1-1 4M40 9l-1 4 4 1'/></g>";
    }
    if is("Coil") {
        return "<rect width='48' height='32'/><path d='M4 27l8-22 8 22 8-22 8 22 8-22'/>";
    }
    if is("Fan") {
        return "<circle cx='24' cy='16' r='16'/><path d='M24 16c-16-16 14-20 0 0c22-3 6 21 0 0c-7 22-22 1 0 0'/><circle cx='24' cy='16' r='2'/>";
    }
    if is("Pump") {
        return "<circle cx='24' cy='16' r='16'/><path d='M14 5v22l22-11z'/>";
    }
    if is("Turbine") {
        return "<path d='M3 4l42 7v10L3 28zM12 3v26m10-22v18m10-16v14'/>";
    }
    if is("Damper") {
        return "<path d='M0 0h48M0 32h48M5 27L43 5M24 16V-5m-6 0h12'/>";
    }
    if is("Filter") {
        return "<rect width='48' height='32'/><path d='M3 28L35 4M13 30L45 6M3 16L19 4'/>";
    }
    if is("CoolingTower") {
        return "<path d='M7 32L1 0h46l-6 32zM8 25h32M12 15h24'/><circle cx='24' cy='8' r='6'/>";
    }
    if is("Boiler") || is("Furnace") {
        return "<rect width='48' height='32' rx='5'/><path d='M14 25c-12-8 7-10 6-20 18 17 16 22-6 20z'/>";
    }
    if is("Chiller") || is("Freezer") {
        return "<rect width='48' height='32'/><path d='M24 4v24M12 9l24 14M12 23L36 9'/>";
    }
    if is("HeatPump") {
        return "<rect width='48' height='32' rx='4'/><path d='M7 10h34l-5-4m5 4l-5 4M41 23H7l5-4m-5 4l5 4'/><circle cx='24' cy='16' r='6'/>";
    }
    if is("AirHeatExchanger") {
        return "<rect width='48' height='32'/><path d='M0 8h36l-5-4m5 4l-5 4M48 24H12l5-4m-5 4l5 4M22 0l4 32'/>";
    }
    if is("HydronicHeatExchanger") {
        return "<rect width='48' height='32'/><path d='M0 8h36l-5-4m5 4l-5 4M48 24H12l5-4m-5 4l5 4'/><circle cx='24' cy='16' r='12'/>";
    }
    if is("Humidifier") {
        return "<rect width='48' height='32'/><path d='M11 24q-7-6 0-14q7 8 0 14m13 0q-7-6 0-14q7 8 0 14m13 0q-7-6 0-14q7 8 0 14'/>";
    }
    if is("ElectricResistanceElement") || is("Radiator") || is("ChilledBeam") {
        return "<path d='M0 16h5l4-10 8 20 8-20 8 20 8-20 4 10h3M5 2h38M5 30h38'/>";
    }
    if is("FanCoilUnit") || is("FanPoweredTerminal") {
        return "<rect width='48' height='32'/><circle cx='14' cy='16' r='10'/><path d='M8 10l12 12m0-12L8 22M28 27l4-22 5 22 5-22'/>";
    }
    if is("DualDuctTerminal") {
        return "<path d='M0 3h36l12 13-12 13H0zM0 16h35m0-13v26'/>";
    }
    if is("TerminalUnit") {
        return "<path d='M0 0h48L40 32H8zM8 7l31 18M8 25L39 7'/>";
    }
    if is("AirHandlingUnit") {
        return "<rect width='48' height='32'/><path d='M16 0v32M32 0v32M3 26L13 6M19 26l5-20 5 20'/><circle cx='40' cy='16' r='6'/>";
    }
    if is("Battery") {
        return "<path d='M0 16h12m0-12v24m7-18v12m8-18v24m7-18v12m0-6h14'/>";
    }
    if is("Motor") {
        return "<circle cx='24' cy='16' r='15'/><path d='M14 24V8l10 12L34 8v16M0 16h9m30 0h9'/>";
    }
    if is("Generator") {
        return "<circle cx='24' cy='16' r='15'/><path d='M31 10q-17-9-17 6t17 6v-6h-8M0 16h9m30 0h9'/>";
    }
    if is("ElectricityBreaker") {
        return "<path d='M0 16h13m22 0h13M13 16L33 3'/><circle cx='13' cy='16' r='2'/><circle cx='35' cy='16' r='2'/>";
    }
    if is("ElectricityOutlet") || is("WaterOutlet") {
        return "<circle cx='24' cy='16' r='14'/><path d='M18 8v10m12-10v10m-10 6h8'/>";
    }
    if is("ElectricityMeter") {
        return "<circle cx='24' cy='16' r='15'/><path d='M12 22a12 12 0 0 1 24 0M24 22l7-12M0 16h9m30 0h9'/>";
    }
    if is("VariableFrequencyDrive") || is("ElectricEnergyConverter") {
        return "<rect width='48' height='32'/><path d='M0 32L48 0M5 9h12m-12 4h12M30 24q3-8 6 0t6 0'/>";
    }
    if is("ThermalEnergyStorageUnit") {
        return "<path d='M8 5q16-10 32 0v22q-16 10-32 0zM8 5q16 10 32 0M8 19h32'/>";
    }
    if is("Computer") || is("ElectronicDisplay") || is("Monitor") || is("Television") {
        return "<rect x='2' y='1' width='44' height='25' rx='2'/><path d='M24 26v6m-10 0h20M7 6h34v15H7z'/>";
    }
    if is("ServerComputer") {
        return "<rect x='7' width='34' height='32'/><path d='M7 10h34M7 21h34M12 5h3m-3 10h3m-3 12h3'/>";
    }
    if is("Sink") || is("Bathtub") || is("Shower") {
        return "<path d='M2 15h44l-6 15H8zM18 15V5q0-8 10-2v5m-4 3h8'/>";
    }
    if is("Faucet") {
        return "<path d='M7 32V12q0-13 18-9v8h16v10h-9v-3H17v14M18 3V0m-6 0h12'/>";
    }
    if is("FlushToilet") || is("Drain") {
        return "<path d='M6 2h36v10q0 14-18 14T6 12zM17 26v6h14v-6M10 8h28'/>";
    }
    if is("Junction") {
        // A topology connection, not an inline instrument or enclosed appliance.
        return "<g class='junction-connection'><path d='M0 16h48'/><circle cx='24' cy='16' r='3' fill='currentColor' stroke='none'/></g>";
    }
    if is("DomainSpace") || is("PhysicalSpace") {
        // An abstract served air volume, not a grille or literal building geometry.
        // Class identity remains with the calling scene's actual graph metadata.
        return "<g class='served-air-volume'><path class='volume-boundary' d='M1 7h35v24H1zM1 7l11-6h35v24l-11 6M36 7l11-6M36 31V7'/><path class='volume-depth' d='M12 1v24H1m11 0h35' stroke-dasharray='2 2'/><path class='volume-airflow' d='M7 15h15q5 0 5-4t-6-2M8 22h19q5 0 5-4M18 12l4 3-4 3'/></g>";
    }
    if is("Actuator") {
        return "<circle cx='24' cy='16' r='14'/><path d='M14 25l10-19 10 19m-16-7h12M24 30v7'/>";
    }
    if is("Controller") {
        return "<rect width='48' height='32'/><path d='M8 24V8h8l8 16 8-16h8v16'/>";
    }
    if is("Thermostat") {
        return "<circle cx='24' cy='16' r='15'/><path d='M19 7v12a6 6 0 1 0 10 0V7a5 5 0 0 0-10 0m5 5v12m10-14h5m-5 6h5'/>";
    }
    if is("Humidistat") {
        return "<circle cx='24' cy='16' r='15'/><path d='M24 5q-17 17 0 23q17-6 0-23M17 17h14'/>";
    }
    if is("ClothesWasher") {
        return "<rect x='5' width='38' height='32' rx='2'/><circle cx='24' cy='20' r='10'/><path d='M5 7h38M15 21q5-5 9 0t9 0M11 3h6'/>";
    }
    if is("ElectricClothesDryer") {
        return "<rect x='5' width='38' height='32' rx='2'/><circle cx='24' cy='20' r='10'/><path d='M5 7h38M18 25q5-3 0-6t0-6m6 12q5-3 0-6t0-6m6 12q5-3 0-6t0-6'/>";
    }
    if is("CoffeeMaker") {
        return "<path d='M6 1h30v8H12v20h25v3H6zM16 13h16v13H16zM32 15q13 0 6 8h-6M23 9v4'/>";
    }
    if is("CopyMachine") {
        return "<path d='M3 12h42v17H3zM10 12V4h23l7 8M12 19h24v13H12zM7 16h4'/>";
    }
    if is("Dishwasher") {
        return "<rect x='3' width='42' height='32' rx='2'/><path d='M3 7h42M10 25V13m7 12V13m7 12V13m7 12V13m7 12V13M7 28h34M14 3h20'/>";
    }
    if is("Door") {
        return "<path d='M5 31V2h30v29M5 31L29 7v24zM29 7q-24 0-24 24'/><circle cx='25' cy='25' r='1'/>";
    }
    if is("ElectricCooktop") {
        return "<rect x='2' width='44' height='32' rx='2'/><circle cx='14' cy='9' r='6'/><circle cx='34' cy='9' r='6'/><circle cx='14' cy='24' r='6'/><circle cx='34' cy='24' r='6'/>";
    }
    if is("MicrowaveOven") {
        return "<rect x='1' y='4' width='46' height='25' rx='2'/><path d='M6 9h27v15H6zM10 17q4-8 8 0t8 0M39 10h3m-3 6h3m-3 6h3'/>";
    }
    if is("ElectricOven") {
        return "<rect x='2' width='44' height='32' rx='2'/><path d='M2 7h44M8 12h32v15H8zM12 3h3m6 0h3m6 0h3M12 24h24'/>";
    }
    if is("ElectricWaterDispenser") {
        return "<path d='M14 1h20v10H14zM9 11h30v21H9zM19 11v7h11v4m-8 5h10M18 4h12'/>";
    }
    if is("Elevator") {
        return "<path d='M4 1h30v31H4zM7 5h24v27M19 5v27M38 11l4-6 4 6m-8 10l4 6 4-6'/>";
    }
    if is("Escalator") {
        return "<path d='M1 28h10L35 4h12v8H37L13 32H1zM12 20h6v-6h6V8h6M1 22h10L35 0h12'/>";
    }
    if is("FumeHood") {
        return "<path d='M2 32V1h44v31M7 7h34v20H7zM17 27V13m-4 4l4-4 4 4M31 27V13m-4 4l4-4 4 4'/>";
    }
    if is("IceMaker") {
        return "<rect x='3' width='42' height='32' rx='2'/><path d='M3 9h42M10 16h10v10H10zM27 16h10v10H27zM10 3h25'/>";
    }
    if is("Refrigerator") {
        return "<rect x='9' width='30' height='32' rx='2'/><path d='M9 12h30M14 4v5m0 8v9'/>";
    }
    if is("WindowShade") {
        return "<path d='M3 2h36v27H3zM3 8h36M3 14h36M3 20h36M43 2v25'/><circle cx='43' cy='29' r='2'/>";
    }
    // Remaining appliances remain explicit equipment, without inventing process semantics.
    "<rect width='48' height='32'/><path d='M10 8h28M10 16h20M10 24h28'/>"
}
