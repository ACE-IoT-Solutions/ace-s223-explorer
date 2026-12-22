within;
model RoomReference
  "Independent sensible room-air storage and serial ventilation reference"
  package SensibleAir
    constant Modelica.Media.Interfaces.Types.Basic.FluidConstants[1] constants(
      each chemicalFormula="Air", each structureFormula="Air",
      each casRegistryNumber="132259-10-0", each iupacName="air", each molarMass=0.02897);
    extends Modelica.Media.Interfaces.PartialSimpleMedium(
      mediumName="Declared constant-density sensible air", cp_const=1006,
      cv_const=1006, d_const=1.2, eta_const=1.8e-5, lambda_const=0.026,
      a_const=343, T_min=180, T_max=450, T0=273.15, MM_const=0.02897,
      fluidConstants=constants);
  end SensibleAir;
  parameter Real volumeA=100;
  parameter Real volumeB=200;
  parameter Real initialC=24;
  parameter Real supplyC=20;
  parameter Real massFlow=0.1;
  parameter Real loadA=500;
  parameter Real loadB=250;
  Buildings.Fluid.Sources.MassFlowSource_T inlet(
    redeclare package Medium=SensibleAir, m_flow=massFlow, T=273.15+supplyC, nPorts=1);
  Buildings.Fluid.Sources.Boundary_pT outlet(
    redeclare package Medium=SensibleAir, T=273.15+initialC, nPorts=1);
  Buildings.Fluid.MixingVolumes.MixingVolume roomA(
    redeclare package Medium=SensibleAir, V=volumeA, nPorts=2,
    T_start=273.15+initialC, m_flow_nominal=max(massFlow,0.01),
    energyDynamics=Modelica.Fluid.Types.Dynamics.FixedInitial,
    massDynamics=Modelica.Fluid.Types.Dynamics.SteadyState);
  Buildings.Fluid.MixingVolumes.MixingVolume roomB(
    redeclare package Medium=SensibleAir, V=volumeB, nPorts=2,
    T_start=273.15+initialC, m_flow_nominal=max(massFlow,0.01),
    energyDynamics=Modelica.Fluid.Types.Dynamics.FixedInitial,
    massDynamics=Modelica.Fluid.Types.Dynamics.SteadyState);
  Modelica.Thermal.HeatTransfer.Sources.FixedHeatFlow gainsA(Q_flow=loadA);
  Modelica.Thermal.HeatTransfer.Sources.FixedHeatFlow gainsB(Q_flow=loadB);
  Real externalEnergyJ(start=0, fixed=true) "Integrated sensible energy entering both rooms";
  Real storageChangeJ=1.2*1006*(volumeA*(roomA.T-273.15-initialC)+volumeB*(roomB.T-273.15-initialC));
  Real energyResidualJ=storageChangeJ-externalEnergyJ;
equation
  der(externalEnergyJ)=massFlow*1006*(273.15+supplyC-roomB.T)+loadA+loadB;
  connect(inlet.ports[1],roomA.ports[1]);
  connect(roomA.ports[2],roomB.ports[1]);
  connect(roomB.ports[2],outlet.ports[1]);
  connect(gainsA.port,roomA.heatPort);
  connect(gainsB.port,roomB.heatPort);
end RoomReference;
