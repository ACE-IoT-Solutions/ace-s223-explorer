within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_branch_2d1_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_branch_2d2_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_maximum_2dzone_2ddemand_element_f_u_5b1_5d(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_maximum_2dzone_2ddemand_element_f_u_5b2_5d(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_branch_2d1_2dlimit_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_branch_2d2_2dlimit_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_reset_2dline_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Reals.Limiter f_branch_2d1_2dlimit(uMax = 1.0, uMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.PID f_branch_2d1_2dpi(Ti = 600.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.1, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.Limiter f_branch_2d2_2dlimit(uMax = 1.0, uMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.PID f_branch_2d2_2dpi(Ti = 600.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.1, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.MultiMax f_maximum_2dzone_2ddemand(nin = 2);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dcool(k = 21.0);
  Buildings.Controls.OBC.CDL.Reals.Line f_reset_2dline(limitAbove = true, limitBelow = true);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dwarm(k = 23.0);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dx_2dhigh(k = 1.0);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dx_2dlow(k = 0.0);
equation
  f_branch_2d1_2dpi.u_m = (f_branch_2d1_2dpi_u_m - 273.15);
  f_branch_2d2_2dpi.u_m = (f_branch_2d2_2dpi_u_m - 273.15);
  connect(f_maximum_2dzone_2ddemand_element_f_u_5b1_5d, f_maximum_2dzone_2ddemand.u[1]);
  connect(f_maximum_2dzone_2ddemand_element_f_u_5b2_5d, f_maximum_2dzone_2ddemand.u[2]);
  connect(f_branch_2d1_2dlimit.y, f_branch_2d1_2dlimit_y);
  connect(f_branch_2d1_2dpi.y, f_branch_2d1_2dlimit.u);
  connect(f_branch_2d2_2dlimit.y, f_branch_2d2_2dlimit_y);
  connect(f_branch_2d2_2dpi.y, f_branch_2d2_2dlimit.u);
  connect(f_maximum_2dzone_2ddemand.y, f_reset_2dline.u);
  connect(f_reset_2dcool.y, f_reset_2dline.f2);
  f_reset_2dline_y = (f_reset_2dline.y + 273.15);
  connect(f_reset_2dline.y, f_branch_2d1_2dpi.u_s);
  connect(f_reset_2dline.y, f_branch_2d2_2dpi.u_s);
  connect(f_reset_2dwarm.y, f_reset_2dline.f1);
  connect(f_reset_2dx_2dhigh.y, f_reset_2dline.x2);
  connect(f_reset_2dx_2dlow.y, f_reset_2dline.x1);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
