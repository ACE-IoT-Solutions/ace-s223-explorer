within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_u_m;
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_u_s;
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dloop_y;
  SupplyAirTemperatureControl f_cooling_2dloop;
equation
  connect(f_cooling_2dloop_u_m, f_cooling_2dloop.u_m);
  connect(f_cooling_2dloop_u_s, f_cooling_2dloop.u_s);
  connect(f_cooling_2dloop.y, f_cooling_2dloop_y);
end GeneratedControl;

block SupplyAirTemperatureControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput u_m(quantity="ThermodynamicTemperature", unit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput u_s(quantity="ThermodynamicTemperature", unit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Reals.PID pid(Ti = 60.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.5, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
equation
  connect(pid.y, y);
  connect(u_m, pid.u_m);
  connect(u_s, pid.u_s);
end SupplyAirTemperatureControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
