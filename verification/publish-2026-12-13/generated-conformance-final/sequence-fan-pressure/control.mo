// S223 source: urn:pid:sequence-fan-pressure:control-signal:pressure-pi:f_y => urn:pid:sequence-fan-pressure:entity:pressure-pi.y (internal-output)
// S223 source: urn:pid:sequence-fan-pressure:control-signal:pressure-pi:f_y => urn:pid:sequence-fan-pressure:entity:fan-slew.u (internal-input)
// S223 source: urn:pid:sequence-fan-pressure:entity:fan-enable-command => urn:pid:sequence-fan-pressure:entity:fan-enable.y (output)
// S223 source: urn:pid:sequence-fan-pressure:entity:fan-speed-command => urn:pid:sequence-fan-pressure:entity:fan-slew.y (output)
// S223 source: urn:pid:sequence-fan-pressure:entity:duct-static-pressure => urn:pid:sequence-fan-pressure:entity:pressure-pi.u_m (input)
// S223 source: urn:pid:sequence-fan-pressure:entity:duct-static-pressure-setpoint => urn:pid:sequence-fan-pressure:entity:pressure-pi.u_s (input)
// S223 source: urn:pid:sequence-fan-pressure:entity:supply-temp => urn:pid:sequence-fan-pressure:entity:supply-cooling-pi.u_m (input)
// S223 source: urn:pid:sequence-fan-pressure:entity:supply-temp-setpoint => urn:pid:sequence-fan-pressure:entity:supply-cooling-pi.u_s (input)
// S223 source: urn:pid:sequence-fan-pressure:entity:cooling-valve-command => urn:pid:sequence-fan-pressure:entity:supply-cooling-pi.y (output)
within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_pressure_2dpi_u_m(quantity="Pressure", unit="Pa");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_pressure_2dpi_u_s(quantity="Pressure", unit="Pa");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_supply_2dcooling_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_supply_2dcooling_2dpi_u_s(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.BooleanOutput f_fan_2denable_y;
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_fan_2dslew_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_supply_2dcooling_2dpi_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Logical.Sources.Constant f_fan_2denable(k = true);
  Buildings.Controls.OBC.CDL.Reals.LimitSlewRate f_fan_2dslew(fallingSlewRate = -0.05, raisingSlewRate = 0.05);
  Buildings.Controls.OBC.CDL.Reals.PID f_pressure_2dpi(Ti = 120.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.1, r = 250.0, reverseActing = true, yMax = 1.0, yMin = 0.2);
  Buildings.Controls.OBC.CDL.Reals.PID f_supply_2dcooling_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_0(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_1(p = -273.15);
equation
  connect(f_pressure_2dpi_u_m, f_pressure_2dpi.u_m);
  connect(f_pressure_2dpi_u_s, f_pressure_2dpi.u_s);
  connect(f_supply_2dcooling_2dpi_u_m, si_boundary_0.u);
  connect(f_supply_2dcooling_2dpi_u_s, si_boundary_1.u);
  connect(f_fan_2denable.y, f_fan_2denable_y);
  connect(f_fan_2dslew.y, f_fan_2dslew_y);
  connect(f_pressure_2dpi.y, f_fan_2dslew.u);
  connect(f_supply_2dcooling_2dpi.y, f_supply_2dcooling_2dpi_y);
  connect(si_boundary_0.y, f_supply_2dcooling_2dpi.u_m);
  connect(si_boundary_1.y, f_supply_2dcooling_2dpi.u_s);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
