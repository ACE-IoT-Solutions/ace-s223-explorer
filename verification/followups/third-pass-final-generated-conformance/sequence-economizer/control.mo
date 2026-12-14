within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_mixed_2dair_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_mixed_2dair_2dpi_u_s(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_outdoor_2dabove_2dfreeze_u(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_outdoor_2dfavorable_u1(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_outdoor_2dfavorable_u2(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_outdoor_2dselect_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_relief_2dfollow_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_return_2dcomplement_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Logical.And f_economizer_2denable;
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_minimum_2doutdoor(k = 0.2);
  Buildings.Controls.OBC.CDL.Reals.PID f_mixed_2dair_2dpi(Ti = 300.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.1, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.2);
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_negate_2doutdoor(k = -1.0);
  Buildings.Controls.OBC.CDL.Reals.GreaterThreshold f_outdoor_2dabove_2dfreeze(h = 0.5, t = 5.0);
  Buildings.Controls.OBC.CDL.Reals.Less f_outdoor_2dfavorable(h = 0.5);
  Buildings.Controls.OBC.CDL.Reals.Switch f_outdoor_2dselect;
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_relief_2dfollow(k = 1.0);
  Buildings.Controls.OBC.CDL.Reals.AddParameter f_return_2dcomplement(p = 1.0);
equation
  f_mixed_2dair_2dpi.u_m = (f_mixed_2dair_2dpi_u_m - 273.15);
  f_mixed_2dair_2dpi.u_s = (f_mixed_2dair_2dpi_u_s - 273.15);
  f_outdoor_2dabove_2dfreeze.u = (f_outdoor_2dabove_2dfreeze_u - 273.15);
  f_outdoor_2dfavorable.u1 = (f_outdoor_2dfavorable_u1 - 273.15);
  f_outdoor_2dfavorable.u2 = (f_outdoor_2dfavorable_u2 - 273.15);
  connect(f_economizer_2denable.y, f_outdoor_2dselect.u2);
  connect(f_minimum_2doutdoor.y, f_outdoor_2dselect.u3);
  connect(f_mixed_2dair_2dpi.y, f_outdoor_2dselect.u1);
  connect(f_negate_2doutdoor.y, f_return_2dcomplement.u);
  connect(f_outdoor_2dabove_2dfreeze.y, f_economizer_2denable.u2);
  connect(f_outdoor_2dfavorable.y, f_economizer_2denable.u1);
  connect(f_outdoor_2dselect.y, f_outdoor_2dselect_y);
  connect(f_outdoor_2dselect.y, f_negate_2doutdoor.u);
  connect(f_outdoor_2dselect.y, f_relief_2dfollow.u);
  connect(f_relief_2dfollow.y, f_relief_2dfollow_y);
  connect(f_return_2dcomplement.y, f_return_2dcomplement_y);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
