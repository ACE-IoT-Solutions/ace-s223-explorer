// S223 source: urn:pid:sequence-supply-reset:control-signal:maximum-zone-demand:f_y => urn:pid:sequence-supply-reset:entity:maximum-zone-demand.y (internal-output)
// S223 source: urn:pid:sequence-supply-reset:control-signal:maximum-zone-demand:f_y => urn:pid:sequence-supply-reset:entity:reset-line.u (internal-input)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-cool:f_y => urn:pid:sequence-supply-reset:entity:reset-cool.y (internal-output)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-cool:f_y => urn:pid:sequence-supply-reset:entity:reset-line.f2 (internal-input)
// S223 source: urn:pid:sequence-supply-reset:entity:reset-supply-setpoint => urn:pid:sequence-supply-reset:entity:reset-line.y (internal-output)
// S223 source: urn:pid:sequence-supply-reset:entity:reset-supply-setpoint => urn:pid:sequence-supply-reset:entity:branch-1-pi.u_s (internal-input)
// S223 source: urn:pid:sequence-supply-reset:entity:reset-supply-setpoint => urn:pid:sequence-supply-reset:entity:branch-2-pi.u_s (internal-input)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-warm:f_y => urn:pid:sequence-supply-reset:entity:reset-warm.y (internal-output)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-warm:f_y => urn:pid:sequence-supply-reset:entity:reset-line.f1 (internal-input)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-x-high:f_y => urn:pid:sequence-supply-reset:entity:reset-x-high.y (internal-output)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-x-high:f_y => urn:pid:sequence-supply-reset:entity:reset-line.x2 (internal-input)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-x-low:f_y => urn:pid:sequence-supply-reset:entity:reset-x-low.y (internal-output)
// S223 source: urn:pid:sequence-supply-reset:control-signal:reset-x-low:f_y => urn:pid:sequence-supply-reset:entity:reset-line.x1 (internal-input)
// S223 source: urn:pid:sequence-supply-reset:entity:supply-temp => urn:pid:sequence-supply-reset:entity:branch-1-pi.u_m (input)
// S223 source: urn:pid:sequence-supply-reset:entity:cooling-valve-command => urn:pid:sequence-supply-reset:entity:branch-1-pi.y (output)
// S223 source: urn:pid:sequence-supply-reset:entity:branch-2-temp => urn:pid:sequence-supply-reset:entity:branch-2-pi.u_m (input)
// S223 source: urn:pid:sequence-supply-reset:entity:valve-2-command => urn:pid:sequence-supply-reset:entity:branch-2-pi.y (output)
// S223 source: urn:pid:sequence-supply-reset:entity:zone-demand-1 => urn:pid:sequence-supply-reset:entity:maximum-zone-demand.u[1] (input)
// S223 source: urn:pid:sequence-supply-reset:entity:zone-demand-2 => urn:pid:sequence-supply-reset:entity:maximum-zone-demand.u[2] (input)
// S223 source: urn:pid:sequence-supply-reset:entity:reset-supply-setpoint => urn:pid:sequence-supply-reset:entity:reset-line.y (output)
within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_branch_2d1_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_branch_2d2_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_maximum_2dzone_2ddemand_element_f_u_5b1_5d(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_maximum_2dzone_2ddemand_element_f_u_5b2_5d(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_branch_2d1_2dpi_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_branch_2d2_2dpi_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_reset_2dline_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Reals.PID f_branch_2d1_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.PID f_branch_2d2_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.MultiMax f_maximum_2dzone_2ddemand(nin = 2);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dcool(k = 12.0);
  Buildings.Controls.OBC.CDL.Reals.Line f_reset_2dline(limitAbove = true, limitBelow = true);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dwarm(k = 16.0);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dx_2dhigh(k = 1.0);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_reset_2dx_2dlow(k = 0.0);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_0(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_1(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_2(p = 273.15);
equation
  connect(f_branch_2d1_2dpi_u_m, si_boundary_0.u);
  connect(f_branch_2d2_2dpi_u_m, si_boundary_1.u);
  connect(f_maximum_2dzone_2ddemand_element_f_u_5b1_5d, f_maximum_2dzone_2ddemand.u[1]);
  connect(f_maximum_2dzone_2ddemand_element_f_u_5b2_5d, f_maximum_2dzone_2ddemand.u[2]);
  connect(f_branch_2d1_2dpi.y, f_branch_2d1_2dpi_y);
  connect(f_branch_2d2_2dpi.y, f_branch_2d2_2dpi_y);
  connect(f_maximum_2dzone_2ddemand.y, f_reset_2dline.u);
  connect(f_reset_2dcool.y, f_reset_2dline.f2);
  connect(f_reset_2dline.y, f_branch_2d1_2dpi.u_s);
  connect(f_reset_2dline.y, f_branch_2d2_2dpi.u_s);
  connect(f_reset_2dline.y, si_boundary_2.u);
  connect(f_reset_2dwarm.y, f_reset_2dline.f1);
  connect(f_reset_2dx_2dhigh.y, f_reset_2dline.x2);
  connect(f_reset_2dx_2dlow.y, f_reset_2dline.x1);
  connect(si_boundary_0.y, f_branch_2d1_2dpi.u_m);
  connect(si_boundary_1.y, f_branch_2d2_2dpi.u_m);
  connect(si_boundary_2.y, f_reset_2dline_y);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
