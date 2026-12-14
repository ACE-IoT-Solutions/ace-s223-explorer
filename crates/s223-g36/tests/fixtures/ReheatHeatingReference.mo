within ;
block ReheatHeatingReference
  "Heating specialization of the unmodified pinned Buildings terminal controller"
  Buildings.Controls.OBC.ASHRAE.G36.TerminalUnits.Reheat.Controller controller(
    venStd=Buildings.Controls.OBC.ASHRAE.G36.Types.VentilationStandard.ASHRAE62_1,
    have_winSen=false, have_occSen=false, have_CO2Sen=false,
    VOccMin_flow=0, VAreMin_flow=0,
    VAreBreZon_flow=0.006, VPopBreZon_flow=0.009,
    VMin_flow=0.12, VCooMax_flow=0.5, VHeaMin_flow=0, VHeaMax_flow=0.3,
    TiCooCon=900, TiHeaCon=900, TiDam=30, TiVal=60);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant room(k=291.15);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant cooling(k=297.15);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant heating(k=293.15);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant supply(k=286.15);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant primaryFlow(k=0.12);
  Buildings.Controls.OBC.CDL.Reals.Sources.Ramp discharge(
    height=10, duration=3600, offset=285.15, startTime=1800);
  Buildings.Controls.OBC.CDL.Integers.Sources.Constant occupied(k=1);
  Buildings.Controls.OBC.CDL.Integers.Sources.Constant noOverride(k=0);
  Buildings.Controls.OBC.CDL.Logical.Sources.Constant enabled(k=true);
  Buildings.Controls.OBC.CDL.Logical.Sources.Constant disabled(k=false);
equation
  connect(room.y, controller.TZon);
  connect(cooling.y, controller.TCooSet);
  connect(heating.y, controller.THeaSet);
  connect(supply.y, controller.TSup);
  connect(supply.y, controller.TSupSet);
  connect(discharge.y, controller.TDis);
  connect(primaryFlow.y, controller.VDis_flow);
  connect(occupied.y, controller.uOpeMod);
  connect(noOverride.y, controller.oveFloSet);
  connect(noOverride.y, controller.oveDamPos);
  connect(disabled.y, controller.uHeaOff);
  connect(enabled.y, controller.u1Fan);
  connect(enabled.y, controller.u1HotPla);
  annotation(experiment(StopTime=7200, Tolerance=1e-9));
end ReheatHeatingReference;
