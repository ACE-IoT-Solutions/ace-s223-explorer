within ;
block ParameterShapeFixture
  "Importer test: preserve composite enums, arrays and parameter expressions"
  type Season = enumeration(Heating, Cooling);
  parameter Season season=Season.Heating;
  parameter Real weights[2]={1.0,2.0};
  parameter Real scale=2;
  parameter Real scaled[2]=scale*weights;
  Buildings.Controls.OBC.CDL.Interfaces.RealInput u[2];
  Buildings.Controls.OBC.CDL.Interfaces.RealOutput y[2];
equation
  connect(u,y);
end ParameterShapeFixture;
