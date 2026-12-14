within;
model SamplerReset
  Buildings.Controls.OBC.CDL.Reals.PIDWithReset pid(k=0.1,Ti=100,controllerType=Buildings.Controls.OBC.CDL.Types.SimpleController.PI,y_reset=0.2);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant setpoint(k=1);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant measured(k=0);
  Buildings.Controls.OBC.CDL.Logical.Sources.Pulse reset(period=10,width=0.5);
  Buildings.Controls.OBC.CDL.Discrete.Sampler sampler(samplePeriod=10);
equation
  connect(setpoint.y,pid.u_s); connect(measured.y,pid.u_m);
  connect(reset.y,pid.trigger); connect(pid.y,sampler.u);
end SamplerReset;
