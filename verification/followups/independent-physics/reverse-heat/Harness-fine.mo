within;
model PhysicsHarness
  extends ReferenceBalances(closedLoop=false, fixedCommand=1.0, targetC=21.0, waterBoundaryC=45.0, initialWaterC=45.0, ratio=0.8, couplingScale=1.0, leak=0.0, airVolume=120.0, waterVolume=0.15);
end PhysicsHarness;
