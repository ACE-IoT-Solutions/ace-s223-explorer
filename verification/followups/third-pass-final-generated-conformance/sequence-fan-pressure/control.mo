within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_pressure_2dpi_u_m(quantity="Pressure", unit="Pa");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_pressure_2dpi_u_s(quantity="Pressure", unit="Pa");
  Buildings.Controls.OBC.CDL.Interfaces.BooleanOutput f_fan_2denable_y;
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_fan_2dslew_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Logical.Sources.Constant f_fan_2denable(k = true);
  Buildings.Controls.OBC.CDL.Reals.LimitSlewRate f_fan_2dslew(fallingSlewRate = -0.05, raisingSlewRate = 0.05);
  Buildings.Controls.OBC.CDL.Reals.PID f_pressure_2dpi(Ti = 120.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.1, r = 250.0, reverseActing = true, yMax = 1.0, yMin = 0.2);
equation
  connect(f_pressure_2dpi_u_m, f_pressure_2dpi.u_m);
  connect(f_pressure_2dpi_u_s, f_pressure_2dpi.u_s);
  connect(f_fan_2denable.y, f_fan_2denable_y);
  connect(f_fan_2dslew.y, f_fan_2dslew_y);
  connect(f_pressure_2dpi.y, f_fan_2dslew.u);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
