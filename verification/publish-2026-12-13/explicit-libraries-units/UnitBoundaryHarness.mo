within;
model UnitBoundaryHarness
  S223Generated.GeneratedControl control;
equation
  control.f_delta_u = 10.0;
  control.f_mean_u = {293.15, 298.15};
  control.f_shift_u = 293.15;
end UnitBoundaryHarness;
