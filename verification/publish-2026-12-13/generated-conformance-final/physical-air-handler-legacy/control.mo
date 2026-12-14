// S223 source: urn:pid:physical-air-handler-legacy:entity:supply-temp => urn:pid:physical-air-handler-legacy:entity:cooling-loop.u_m (input)
// S223 source: urn:pid:physical-air-handler-legacy:entity:supply-temp-setpoint => urn:pid:physical-air-handler-legacy:entity:cooling-loop.u_s (input)
// S223 source: urn:pid:physical-air-handler-legacy:entity:cooling-valve-command => urn:pid:physical-air-handler-legacy:entity:cooling-loop.y (output)
within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_u_s(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dloop_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Reals.PID f_cooling_2dloop(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_0(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_1(p = -273.15);
equation
  connect(f_cooling_2dloop_u_m, si_boundary_0.u);
  connect(f_cooling_2dloop_u_s, si_boundary_1.u);
  connect(f_cooling_2dloop.y, f_cooling_2dloop_y);
  connect(si_boundary_0.y, f_cooling_2dloop.u_m);
  connect(si_boundary_1.y, f_cooling_2dloop.u_s);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
