within;
model ReferenceBalances
  "Independent physical reference: published MSL components solved by DASSL"
  parameter Boolean closedLoop=false;
  parameter Boolean equalPercentage=true;
  parameter Real fixedCommand=1;
  parameter Real targetC=21;
  parameter Real gain=0.5, integralTime=60;
  parameter Real outdoorC=30;
  parameter Real returnC=24;
  parameter Real waterBoundaryC=6;
  parameter Real initialAirC=30;
  parameter Real initialWaterC=6;
  parameter Real ratio=0.8;
  parameter Real airFlow=1;
  parameter Real ratedWaterFlow=0.2;
  parameter Real outdoorFraction=0.2;
  parameter Real airVolume=120;
  parameter Real waterVolume=0.15;
  parameter Real couplingScale=1 "Zero only for deliberately broken negative control";
  parameter Real leak=0 "Positive only for deliberately leaking negative control";
  parameter Real cpAir=1006, cpWater=4182, rhoAir=1.2, rhoWater=998;
  parameter Real initialAir[7]={outdoorC,returnC,initialAirC,initialAirC,initialAirC,initialAirC,initialAirC};
  Modelica.Thermal.HeatTransfer.Components.HeatCapacitor air[7](
    each C=rhoAir*airVolume*cpAir/7,
    T(start=initialAir+fill(273.15,7),each fixed=true));
  Modelica.Thermal.HeatTransfer.Components.HeatCapacitor water[2](
    each C=rhoWater*waterVolume*cpWater/2,
    each T(start=initialWaterC+273.15,fixed=true));
  Modelica.Thermal.HeatTransfer.Sources.PrescribedHeatFlow airAdvection[7];
  Modelica.Thermal.HeatTransfer.Sources.PrescribedHeatFlow waterAdvection[2];
  Modelica.Thermal.HeatTransfer.Components.Convection coil;
  // Electrical current/voltage is the exact linear mass-flow/head analogue.
  // The three edges are pump->valve, valve->coil, coil->pump, each resistance1.
  Modelica.Electrical.Analog.Sources.ConstantVoltage pump(V=3*ratedWaterFlow);
  Modelica.Electrical.Analog.Basic.Ground ground;
  Modelica.Electrical.Analog.Basic.VariableConductor valve;
  Modelica.Electrical.Analog.Basic.Conductor supply(G=1), back(G=1);
  Buildings.Controls.OBC.CDL.Reals.PID controller(
    controllerType=Buildings.Controls.OBC.CDL.Types.SimpleController.PI,
    k=gain, Ti=integralTime, r=1, reverseActing=false, yMin=0, yMax=1) if closedLoop;
  Real command, waterFlow, supplyAirC, waterCoilC, coilHeatW, mixedAirC;
  Real externalRateW, externalEnergyJ(start=0,fixed=true), storageEnergyJ, energyResidualJ;
equation
  if closedLoop then
    controller.u_s=targetC;
    controller.u_m=air[6].T-273.15;
    command=controller.y;
  else
    command=fixedCommand;
  end if;
  valve.G=(if equalPercentage then Buildings.Fluid.Actuators.BaseClasses.equalPercentage(command,50,0,0.01) else command)+leak;
  connect(pump.n,ground.p);
  connect(pump.p,valve.p);
  connect(valve.n,supply.p);
  connect(supply.n,back.p);
  connect(back.n,pump.n);
  waterFlow=supply.i;
  for i in 1:7 loop
    connect(airAdvection[i].port,air[i].port);
  end for;
  for i in 1:2 loop
    connect(waterAdvection[i].port,water[i].port);
  end for;
  airAdvection[1].Q_flow=outdoorFraction*airFlow*cpAir*(outdoorC+273.15-air[1].T);
  airAdvection[2].Q_flow=(1-outdoorFraction)*airFlow*cpAir*(returnC+273.15-air[2].T);
  airAdvection[3].Q_flow=airFlow*cpAir*(outdoorFraction*air[1].T+(1-outdoorFraction)*air[2].T-air[3].T);
  for i in 4:7 loop
    airAdvection[i].Q_flow=airFlow*cpAir*(air[i-1].T-air[i].T);
  end for;
  waterAdvection[1].Q_flow=waterFlow*cpWater*(waterBoundaryC+273.15-water[1].T);
  waterAdvection[2].Q_flow=waterFlow*cpWater*(water[1].T-water[2].T);
  coil.Gc=couplingScale*ratio*min(airFlow*cpAir,waterFlow*cpWater);
  connect(coil.solid,air[5].port);
  connect(coil.fluid,water[2].port);
  supplyAirC=air[6].T-273.15;
  mixedAirC=air[3].T-273.15;
  waterCoilC=water[2].T-273.15;
  coilHeatW=coil.Q_flow;
  externalRateW=airFlow*cpAir*(outdoorFraction*(outdoorC+273.15)+(1-outdoorFraction)*(returnC+273.15)-air[7].T)
    +waterFlow*cpWater*(waterBoundaryC+273.15-water[2].T);
  der(externalEnergyJ)=externalRateW;
  storageEnergyJ=sum(air[i].C*(air[i].T-initialAir[i]-273.15) for i in 1:7)
    +sum(water[i].C*(water[i].T-initialWaterC-273.15) for i in 1:2);
  energyResidualJ=storageEnergyJ-externalEnergyJ;
end ReferenceBalances;
