within ;
block AhuControllerReference
  "Actual full Buildings AHU controller with explicit synthetic boundary inputs"
  // Keep the warm-phase signal away from exact3Kplant-request decision boundaries.
  Buildings.Controls.OBC.ASHRAE.G36.AHUs.MultiZone.VAV.Controller controller(
    eneStd=Buildings.Controls.OBC.ASHRAE.G36.Types.EnergyStandard.ASHRAE90_1,
    venStd=Buildings.Controls.OBC.ASHRAE.G36.Types.VentilationStandard.ASHRAE62_1,
    minOADes=Buildings.Controls.OBC.ASHRAE.G36.Types.OutdoorAirSection.SingleDamper,
    buiPreCon=Buildings.Controls.OBC.ASHRAE.G36.Types.PressureControl.BarometricRelief,
    have_frePro=false, pMaxSet=450, pNumIgnReq=0, ignReqSupTem=0,
    VUncDesOutAir_flow=0.03, VDesTotOutAir_flow=0.03);
  Buildings.Controls.OBC.CDL.Integers.Sources.Constant input_uAhuOpeMod(k=1);
  Buildings.Controls.OBC.CDL.Integers.Sources.Pulse input_uZonPreResReq(amplitude=6, offset=0, period=7200, shift=1800, width=0.5);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_dpDuc(k=100.0);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_TOut(k=303.15);
  Buildings.Controls.OBC.CDL.Integers.Sources.Pulse input_uZonTemResReq(amplitude=6, offset=0, period=7200, shift=1800, width=0.5);
  Buildings.Controls.OBC.CDL.Logical.Sources.Constant input_u1SupFan(k=true);
  Buildings.Controls.OBC.CDL.Reals.Sources.Pulse input_TAirSup(amplitude=16.4, offset=273.15, period=7200, width=0.5);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_VSumAdjPopBreZon_flow(k=0.018);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_VSumAdjAreBreZon_flow(k=0.012);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_VSumZonPri_flow(k=0.4);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_uOutAirFra_max(k=0.2);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_VAirOut_flow(k=0.08);
  Buildings.Controls.OBC.CDL.Reals.Sources.Constant input_TAirMix(k=299.15);
equation
  connect(input_uAhuOpeMod.y, controller.uAhuOpeMod);
  connect(input_uZonPreResReq.y, controller.uZonPreResReq);
  connect(input_dpDuc.y, controller.dpDuc);
  connect(input_TOut.y, controller.TOut);
  connect(input_uZonTemResReq.y, controller.uZonTemResReq);
  connect(input_u1SupFan.y, controller.u1SupFan);
  connect(input_TAirSup.y, controller.TAirSup);
  connect(input_VSumAdjPopBreZon_flow.y, controller.VSumAdjPopBreZon_flow);
  connect(input_VSumAdjAreBreZon_flow.y, controller.VSumAdjAreBreZon_flow);
  connect(input_VSumZonPri_flow.y, controller.VSumZonPri_flow);
  connect(input_uOutAirFra_max.y, controller.uOutAirFra_max);
  connect(input_VAirOut_flow.y, controller.VAirOut_flow);
  connect(input_TAirMix.y, controller.TAirMix);
  annotation(experiment(StopTime=7200, Tolerance=1e-9));
end AhuControllerReference;
