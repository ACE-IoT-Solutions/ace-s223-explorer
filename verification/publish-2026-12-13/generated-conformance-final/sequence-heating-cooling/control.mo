// S223 source: urn:pid:sequence-heating-cooling:entity:cooling-setpoint => urn:pid:sequence-heating-cooling:entity:cooling-setpoint-block.y (internal-output)
// S223 source: urn:pid:sequence-heating-cooling:entity:cooling-setpoint => urn:pid:sequence-heating-cooling:entity:cooling-pi.u_s (internal-input)
// S223 source: urn:pid:sequence-heating-cooling:control-signal:half-deadband:f_y => urn:pid:sequence-heating-cooling:entity:half-deadband.y (internal-output)
// S223 source: urn:pid:sequence-heating-cooling:control-signal:half-deadband:f_y => urn:pid:sequence-heating-cooling:entity:cooling-setpoint-block.u2 (internal-input)
// S223 source: urn:pid:sequence-heating-cooling:control-signal:half-deadband:f_y => urn:pid:sequence-heating-cooling:entity:negative-deadband.u (internal-input)
// S223 source: urn:pid:sequence-heating-cooling:entity:heating-setpoint => urn:pid:sequence-heating-cooling:entity:heating-setpoint-block.y (internal-output)
// S223 source: urn:pid:sequence-heating-cooling:entity:heating-setpoint => urn:pid:sequence-heating-cooling:entity:heating-pi.u_s (internal-input)
// S223 source: urn:pid:sequence-heating-cooling:control-signal:negative-deadband:f_y => urn:pid:sequence-heating-cooling:entity:negative-deadband.y (internal-output)
// S223 source: urn:pid:sequence-heating-cooling:control-signal:negative-deadband:f_y => urn:pid:sequence-heating-cooling:entity:heating-setpoint-block.u2 (internal-input)
// S223 source: urn:pid:sequence-heating-cooling:entity:supply-temp => urn:pid:sequence-heating-cooling:entity:cooling-pi.u_m (input)
// S223 source: urn:pid:sequence-heating-cooling:entity:cooling-valve-command => urn:pid:sequence-heating-cooling:entity:cooling-pi.y (output)
// S223 source: urn:pid:sequence-heating-cooling:entity:supply-temp-setpoint => urn:pid:sequence-heating-cooling:entity:cooling-setpoint-block.u1 (input)
// S223 source: urn:pid:sequence-heating-cooling:entity:cooling-setpoint => urn:pid:sequence-heating-cooling:entity:cooling-setpoint-block.y (output)
// S223 source: urn:pid:sequence-heating-cooling:entity:sat-deadband => urn:pid:sequence-heating-cooling:entity:half-deadband.u (input)
// S223 source: urn:pid:sequence-heating-cooling:entity:supply-temp => urn:pid:sequence-heating-cooling:entity:heating-pi.u_m (input)
// S223 source: urn:pid:sequence-heating-cooling:entity:heating-valve-command => urn:pid:sequence-heating-cooling:entity:heating-pi.y (output)
// S223 source: urn:pid:sequence-heating-cooling:entity:supply-temp-setpoint => urn:pid:sequence-heating-cooling:entity:heating-setpoint-block.u1 (input)
// S223 source: urn:pid:sequence-heating-cooling:entity:heating-setpoint => urn:pid:sequence-heating-cooling:entity:heating-setpoint-block.y (output)
within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dsetpoint_2dblock_u1(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_half_2ddeadband_u(quantity="TemperatureDifference", unit="K", displayUnit="K");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_heating_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_heating_2dsetpoint_2dblock_u1(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dpi_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dsetpoint_2dblock_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_heating_2dpi_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_heating_2dsetpoint_2dblock_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Reals.PID f_cooling_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.Add f_cooling_2dsetpoint_2dblock;
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_half_2ddeadband(k = 0.5);
  Buildings.Controls.OBC.CDL.Reals.PID f_heating_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = true, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.Add f_heating_2dsetpoint_2dblock;
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_negative_2ddeadband(k = -1.0);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_0(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_1(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_2(p = 273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_3(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_4(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_5(p = 273.15);
equation
  connect(f_cooling_2dpi_u_m, si_boundary_0.u);
  connect(f_cooling_2dsetpoint_2dblock_u1, si_boundary_1.u);
  connect(f_half_2ddeadband_u, f_half_2ddeadband.u);
  connect(f_heating_2dpi_u_m, si_boundary_3.u);
  connect(f_heating_2dsetpoint_2dblock_u1, si_boundary_4.u);
  connect(f_cooling_2dpi.y, f_cooling_2dpi_y);
  connect(f_cooling_2dsetpoint_2dblock.y, f_cooling_2dpi.u_s);
  connect(f_cooling_2dsetpoint_2dblock.y, si_boundary_2.u);
  connect(f_half_2ddeadband.y, f_cooling_2dsetpoint_2dblock.u2);
  connect(f_half_2ddeadband.y, f_negative_2ddeadband.u);
  connect(f_heating_2dpi.y, f_heating_2dpi_y);
  connect(f_heating_2dsetpoint_2dblock.y, f_heating_2dpi.u_s);
  connect(f_heating_2dsetpoint_2dblock.y, si_boundary_5.u);
  connect(f_negative_2ddeadband.y, f_heating_2dsetpoint_2dblock.u2);
  connect(si_boundary_0.y, f_cooling_2dpi.u_m);
  connect(si_boundary_1.y, f_cooling_2dsetpoint_2dblock.u1);
  connect(si_boundary_2.y, f_cooling_2dsetpoint_2dblock_y);
  connect(si_boundary_3.y, f_heating_2dpi.u_m);
  connect(si_boundary_4.y, f_heating_2dsetpoint_2dblock.u1);
  connect(si_boundary_5.y, f_heating_2dsetpoint_2dblock_y);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
