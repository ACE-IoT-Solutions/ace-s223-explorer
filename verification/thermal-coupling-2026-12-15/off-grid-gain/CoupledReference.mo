within;
model CoupledReference
  "Independent published mixing volumes coupled to explicit thermal mass"
  extends RoomReference(supplyC=16,loadA=0,loadB=0);
  parameter Real massCapacity=1000000;
  parameter Real massInitialC=30;
  parameter Real massAirConductance=50;
  parameter Real interzoneConductance=0;
  parameter Real massGain=100;
  parameter Real gainStart=0;
  Modelica.Thermal.HeatTransfer.Components.HeatCapacitor internalMass(
    C=massCapacity,T(start=273.15+massInitialC,fixed=true));
  Modelica.Thermal.HeatTransfer.Components.ThermalConductor massToAir(G=massAirConductance);
  Modelica.Thermal.HeatTransfer.Components.ThermalConductor interzone(G=interzoneConductance);
  Modelica.Blocks.Sources.Step gain(height=massGain,startTime=gainStart);
  Modelica.Thermal.HeatTransfer.Sources.PrescribedHeatFlow massLoad;
  Real massInputEnergyJ(start=0,fixed=true);
  Real combinedStorageChangeJ=storageChangeJ+massCapacity*(internalMass.T-273.15-massInitialC);
  Real combinedEnergyResidualJ=combinedStorageChangeJ-externalEnergyJ-massInputEnergyJ;
equation
  connect(internalMass.port,massToAir.port_a);
  connect(massToAir.port_b,roomA.heatPort);
  connect(roomA.heatPort,interzone.port_a);
  connect(interzone.port_b,roomB.heatPort);
  connect(gain.y,massLoad.Q_flow);
  connect(massLoad.port,internalMass.port);
  der(massInputEnergyJ)=gain.y;
end CoupledReference;
