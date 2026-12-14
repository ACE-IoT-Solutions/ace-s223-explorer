// S223 source: urn:pid:sequence-economizer:control-signal:economizer-enable:f_y => urn:pid:sequence-economizer:entity:economizer-enable.y (internal-output)
// S223 source: urn:pid:sequence-economizer:control-signal:economizer-enable:f_y => urn:pid:sequence-economizer:entity:outdoor-select.u2 (internal-input)
// S223 source: urn:pid:sequence-economizer:entity:minimum-outdoor-design-value => urn:pid:sequence-economizer:entity:minimum-outdoor.y (internal-output)
// S223 source: urn:pid:sequence-economizer:entity:minimum-outdoor-design-value => urn:pid:sequence-economizer:entity:outdoor-select.u3 (internal-input)
// S223 source: urn:pid:sequence-economizer:control-signal:mixed-air-pi:f_y => urn:pid:sequence-economizer:entity:mixed-air-pi.y (internal-output)
// S223 source: urn:pid:sequence-economizer:control-signal:mixed-air-pi:f_y => urn:pid:sequence-economizer:entity:outdoor-select.u1 (internal-input)
// S223 source: urn:pid:sequence-economizer:control-signal:negate-outdoor:f_y => urn:pid:sequence-economizer:entity:negate-outdoor.y (internal-output)
// S223 source: urn:pid:sequence-economizer:control-signal:negate-outdoor:f_y => urn:pid:sequence-economizer:entity:return-complement.u (internal-input)
// S223 source: urn:pid:sequence-economizer:control-signal:outdoor-above-freeze:f_y => urn:pid:sequence-economizer:entity:outdoor-above-freeze.y (internal-output)
// S223 source: urn:pid:sequence-economizer:control-signal:outdoor-above-freeze:f_y => urn:pid:sequence-economizer:entity:economizer-enable.u2 (internal-input)
// S223 source: urn:pid:sequence-economizer:control-signal:outdoor-favorable:f_y => urn:pid:sequence-economizer:entity:outdoor-favorable.y (internal-output)
// S223 source: urn:pid:sequence-economizer:control-signal:outdoor-favorable:f_y => urn:pid:sequence-economizer:entity:economizer-enable.u1 (internal-input)
// S223 source: urn:pid:sequence-economizer:entity:outdoor-damper-command => urn:pid:sequence-economizer:entity:outdoor-select.y (internal-output)
// S223 source: urn:pid:sequence-economizer:entity:outdoor-damper-command => urn:pid:sequence-economizer:entity:negate-outdoor.u (internal-input)
// S223 source: urn:pid:sequence-economizer:entity:outdoor-damper-command => urn:pid:sequence-economizer:entity:relief-follow.u (internal-input)
// S223 source: urn:pid:sequence-economizer:entity:minimum-outdoor-design-value => urn:pid:sequence-economizer:entity:minimum-outdoor.y (output)
// S223 source: urn:pid:sequence-economizer:entity:mixed-temperature => urn:pid:sequence-economizer:entity:mixed-air-pi.u_m (input)
// S223 source: urn:pid:sequence-economizer:entity:mixed-air-setpoint => urn:pid:sequence-economizer:entity:mixed-air-pi.u_s (input)
// S223 source: urn:pid:sequence-economizer:entity:outdoor-temperature => urn:pid:sequence-economizer:entity:outdoor-above-freeze.u (input)
// S223 source: urn:pid:sequence-economizer:entity:outdoor-temperature => urn:pid:sequence-economizer:entity:outdoor-favorable.u1 (input)
// S223 source: urn:pid:sequence-economizer:entity:return-temperature => urn:pid:sequence-economizer:entity:outdoor-favorable.u2 (input)
// S223 source: urn:pid:sequence-economizer:entity:outdoor-damper-command => urn:pid:sequence-economizer:entity:outdoor-select.y (output)
// S223 source: urn:pid:sequence-economizer:entity:relief-damper-command => urn:pid:sequence-economizer:entity:relief-follow.y (output)
// S223 source: urn:pid:sequence-economizer:entity:return-damper-command => urn:pid:sequence-economizer:entity:return-complement.y (output)
// S223 source: urn:pid:sequence-economizer:entity:supply-temp => urn:pid:sequence-economizer:entity:supply-cooling-pi.u_m (input)
// S223 source: urn:pid:sequence-economizer:entity:supply-temp-setpoint => urn:pid:sequence-economizer:entity:supply-cooling-pi.u_s (input)
// S223 source: urn:pid:sequence-economizer:entity:cooling-valve-command => urn:pid:sequence-economizer:entity:supply-cooling-pi.y (output)
within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_mixed_2dair_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_mixed_2dair_2dpi_u_s(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_outdoor_2dabove_2dfreeze_u(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_outdoor_2dfavorable_u1(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_outdoor_2dfavorable_u2(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_supply_2dcooling_2dpi_u_m(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_supply_2dcooling_2dpi_u_s(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_minimum_2doutdoor_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_outdoor_2dselect_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_relief_2dfollow_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_return_2dcomplement_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_supply_2dcooling_2dpi_y(quantity="Dimensionless", unit="1");
  Buildings.Controls.OBC.CDL.Logical.And f_economizer_2denable;
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant f_minimum_2doutdoor(k = 0.2);
  Buildings.Controls.OBC.CDL.Reals.PID f_mixed_2dair_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.2);
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_negate_2doutdoor(k = -1.0);
  Buildings.Controls.OBC.CDL.Reals.GreaterThreshold f_outdoor_2dabove_2dfreeze(h = 0.5, t = 5.0);
  Buildings.Controls.OBC.CDL.Reals.Less f_outdoor_2dfavorable(h = 0.5);
  Buildings.Controls.OBC.CDL.Reals.Switch f_outdoor_2dselect;
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_relief_2dfollow(k = 1.0);
  Buildings.Controls.OBC.CDL.Reals.AddParameter f_return_2dcomplement(p = 1.0);
  Buildings.Controls.OBC.CDL.Reals.PID f_supply_2dcooling_2dpi(Ti = 900.0, controllerType = Buildings.Controls.OBC.CDL.Types.SimpleController.PI, k = 0.05, r = 1.0, reverseActing = false, yMax = 1.0, yMin = 0.0);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_0(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_1(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_2(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_3(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_4(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_5(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_6(p = -273.15);
equation
  connect(f_mixed_2dair_2dpi_u_m, si_boundary_0.u);
  connect(f_mixed_2dair_2dpi_u_s, si_boundary_1.u);
  connect(f_outdoor_2dabove_2dfreeze_u, si_boundary_2.u);
  connect(f_outdoor_2dfavorable_u1, si_boundary_3.u);
  connect(f_outdoor_2dfavorable_u2, si_boundary_4.u);
  connect(f_supply_2dcooling_2dpi_u_m, si_boundary_5.u);
  connect(f_supply_2dcooling_2dpi_u_s, si_boundary_6.u);
  connect(f_economizer_2denable.y, f_outdoor_2dselect.u2);
  connect(f_minimum_2doutdoor.y, f_minimum_2doutdoor_y);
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
  connect(f_supply_2dcooling_2dpi.y, f_supply_2dcooling_2dpi_y);
  connect(si_boundary_0.y, f_mixed_2dair_2dpi.u_m);
  connect(si_boundary_1.y, f_mixed_2dair_2dpi.u_s);
  connect(si_boundary_2.y, f_outdoor_2dabove_2dfreeze.u);
  connect(si_boundary_3.y, f_outdoor_2dfavorable.u1);
  connect(si_boundary_4.y, f_outdoor_2dfavorable.u2);
  connect(si_boundary_5.y, f_supply_2dcooling_2dpi.u_m);
  connect(si_boundary_6.y, f_supply_2dcooling_2dpi.u_s);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
