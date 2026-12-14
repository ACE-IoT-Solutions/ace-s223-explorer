within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_cooling_2dsetpoint_2dblock_u1(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_half_2ddeadband_u(quantity="TemperatureDifference", unit="K", displayUnit="K");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_heating_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_heating_2dsetpoint_2dblock_u1(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dlimit_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_cooling_2dsetpoint_2dblock_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_heating_2dlimit_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_heating_2dsetpoint_2dblock_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_minimum_2doutdoor_2dcommand_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Reals.Limiter f_cooling_2dlimit(uMax = 1.0, uMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.PID f_cooling_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.025, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.Add f_cooling_2dsetpoint_2dblock;
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_half_2ddeadband(k = 0.5);
  Buildings.Controls.OBC.CDL.Reals.Limiter f_heating_2dlimit(uMax = 1.0, uMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.PID f_heating_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.025, r = 1.0, reverseActing = true, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.Add f_heating_2dsetpoint_2dblock;
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_minimum_2doutdoor_2dcommand(k = 0.2);
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_negative_2ddeadband(k = -1.0);
equation
  f_cooling_2dpi.u_m = (f_cooling_2dpi_u_m - 273.15);
  f_cooling_2dsetpoint_2dblock.u1 = (f_cooling_2dsetpoint_2dblock_u1 - 273.15);
  f_half_2ddeadband.u = f_half_2ddeadband_u;
  f_heating_2dpi.u_m = (f_heating_2dpi_u_m - 273.15);
  f_heating_2dsetpoint_2dblock.u1 = (f_heating_2dsetpoint_2dblock_u1 - 273.15);
  connect(f_cooling_2dlimit.y, f_cooling_2dlimit_y);
  connect(f_cooling_2dpi.y, f_cooling_2dlimit.u);
  f_cooling_2dsetpoint_2dblock_y = (f_cooling_2dsetpoint_2dblock.y + 273.15);
  connect(f_cooling_2dsetpoint_2dblock.y, f_cooling_2dpi.u_s);
  connect(f_half_2ddeadband.y, f_cooling_2dsetpoint_2dblock.u2);
  connect(f_half_2ddeadband.y, f_negative_2ddeadband.u);
  connect(f_heating_2dlimit.y, f_heating_2dlimit_y);
  connect(f_heating_2dpi.y, f_heating_2dlimit.u);
  f_heating_2dsetpoint_2dblock_y = (f_heating_2dsetpoint_2dblock.y + 273.15);
  connect(f_heating_2dsetpoint_2dblock.y, f_heating_2dpi.u_s);
  connect(f_minimum_2doutdoor_2dcommand.y, f_minimum_2doutdoor_2dcommand_y);
  connect(f_negative_2ddeadband.y, f_heating_2dsetpoint_2dblock.u2);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
