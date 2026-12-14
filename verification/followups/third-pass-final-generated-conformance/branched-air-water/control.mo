within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_2d2_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_2d2_u_s(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dloop_u_s(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dloop_2d2_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dloop_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Reals.PID f_cooling_2dloop(Ti = 600.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.1, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.PID f_cooling_2dloop_2d2(Ti = 600.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.1, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
equation
  f_cooling_2dloop_2d2.u_m = (f_cooling_2dloop_2d2_u_m - 273.15);
  f_cooling_2dloop_2d2.u_s = (f_cooling_2dloop_2d2_u_s - 273.15);
  f_cooling_2dloop.u_m = (f_cooling_2dloop_u_m - 273.15);
  f_cooling_2dloop.u_s = (f_cooling_2dloop_u_s - 273.15);
  connect(f_cooling_2dloop.y, f_cooling_2dloop_y);
  connect(f_cooling_2dloop_2d2.y, f_cooling_2dloop_2d2_y);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
