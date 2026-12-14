within;
model PhysicsHarness
  extends ReferenceBalances(closedLoop=false, fixedCommand=1.0, targetC=21.0, waterBoundaryC=6.0, initialWaterC=6.0, ratio=1000000.0, ratedWaterFlow=0.8, gain=0.1, integralTime=600.0, couplingScale=1.0, leak=0.0, airVolume=120.0, waterVolume=0.15);
end PhysicsHarness;
