// S223 source: urn:pid:reference-vav:control-signal:mean:f_y => urn:pid:reference-vav:entity:mean.y (internal-output)
// S223 source: urn:pid:reference-vav:control-signal:mean:f_y => urn:pid:reference-vav:entity:mean-raised.u (internal-input)
// S223 source: urn:pid:reference-vav:entity:temperature-delta => urn:pid:reference-vav:entity:delta.u (input)
// S223 source: urn:pid:reference-vav:entity:doubled-delta => urn:pid:reference-vav:entity:delta.y (output)
// S223 source: urn:pid:reference-vav:entity:temperature-pair => urn:pid:reference-vav:entity:mean.u (input)
// S223 source: urn:pid:reference-vav:entity:raised-mean => urn:pid:reference-vav:entity:mean-raised.y (output)
// S223 source: urn:pid:reference-vav:entity:supply-temp => urn:pid:reference-vav:entity:shift.u (input)
// S223 source: urn:pid:reference-vav:entity:raised-temperature => urn:pid:reference-vav:entity:shift.y (output)
within;
package S223Generated

block GeneratedControl
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_delta_u(quantity="TemperatureDifference", unit="K", displayUnit="K");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_mean_u[2](each quantity="ThermodynamicTemperature", each unit="K", each displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealInput f_shift_u(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_delta_y(quantity="TemperatureDifference", unit="K", displayUnit="K");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_mean_2draised_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput f_shift_y(quantity="ThermodynamicTemperature", unit="K", displayUnit="degC");
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter f_delta(k = 2.0);
  Buildings.Controls.OBC.CDL.Reals.MultiSum f_mean(k = {0.5, 0.5}, nin = 2);
  Buildings.Controls.OBC.CDL.Reals.AddParameter f_mean_2draised(p = 3.5);
  Buildings.Controls.OBC.CDL.Reals.AddParameter f_shift(p = 3.5);
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter si_boundary_0(k = 1.7999999999999998);
  Buildings.Controls.OBC.CDL.Reals.MultiplyByParameter si_boundary_1(k = 0.5555555555555556);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_2(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_3(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_4(p = 273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_5(p = -273.15);
  Buildings.Controls.OBC.CDL.Reals.AddParameter si_boundary_6(p = 273.15);
equation
  connect(f_delta_u, si_boundary_0.u);
  connect(f_mean_u[1], si_boundary_2.u);
  connect(f_mean_u[2], si_boundary_3.u);
  connect(f_shift_u, si_boundary_5.u);
  connect(f_delta.y, si_boundary_1.u);
  connect(f_mean.y, f_mean_2draised.u);
  connect(f_mean_2draised.y, si_boundary_4.u);
  connect(f_shift.y, si_boundary_6.u);
  connect(si_boundary_0.y, f_delta.u);
  connect(si_boundary_1.y, f_delta_y);
  connect(si_boundary_2.y, f_mean.u[1]);
  connect(si_boundary_3.y, f_mean.u[2]);
  connect(si_boundary_4.y, f_mean_2draised_y);
  connect(si_boundary_5.y, f_shift.u);
  connect(si_boundary_6.y, f_shift_y);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
