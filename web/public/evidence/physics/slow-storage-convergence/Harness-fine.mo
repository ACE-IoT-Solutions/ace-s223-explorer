within;
model PhysicsHarness
  extends ReferenceBalances(closedLoop=false, fixedCommand=1.0, targetC=21.0, waterBoundaryC=6.0, initialWaterC=6.0, ratio=0.8, couplingScale=1.0, leak=0.0, airVolume=1200.0, waterVolume=1.5);
end PhysicsHarness;
