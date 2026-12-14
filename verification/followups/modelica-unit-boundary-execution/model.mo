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
equation
  f_delta.u = (f_delta_u / 0.5555555555555556);
  f_mean.u = (f_mean_u - fill(273.15, size(f_mean_u, 1)));
  f_shift.u = (f_shift_u - 273.15);
  f_delta_y = (f_delta.y * 0.5555555555555556);
  connect(f_mean.y, f_mean_2draised.u);
  f_mean_2draised_y = (f_mean_2draised.y + 273.15);
  f_shift_y = (f_shift.y + 273.15);
end GeneratedControl;

  annotation(uses(Buildings(version="15.0.0")));
end S223Generated;
