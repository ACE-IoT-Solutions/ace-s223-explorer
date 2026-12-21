"""Negative controls for room-temperature and conservation validation."""
import importlib.util
from pathlib import Path
import unittest
import sys
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'scripts'))
spec=importlib.util.spec_from_file_location('building_rooms',ROOT/'scripts/check-building-room-physics.py')
rooms=importlib.util.module_from_spec(spec);spec.loader.exec_module(rooms)
CRITERIA={'temperatureTolerance15sK':.5,'temperatureTolerance1sK':.05,'energyResidualToleranceJ':.001,'massResidualToleranceKg':1e-8}
def native():
 return {'samples':[{'timeSeconds':0,'nodeTemperaturesC':{'air:urn:pid:room-validation:entity:room-a':20.,'air:urn:pid:room-validation:entity:room-b':22.}}],
         'nodeBalances':[{'massResidualKg':0.,'energyResidualJ':0.}], 'combinedEnergyBalanceResidualJ':0.}
def reference():return [{'time':'0','roomA.T':'293.15','roomB.T':'295.15'}]
class BuildingRoomTests(unittest.TestCase):
 def test_kelvin_conversion_and_both_room_identities(self):
  self.assertTrue(rooms.compare_room(native(),reference(),CRITERIA)['pass'])
  rows=reference();rows[0]['roomA.T'],rows[0]['roomB.T']=rows[0]['roomB.T'],rows[0]['roomA.T']
  self.assertFalse(rooms.compare_room(native(),rows,CRITERIA)['pass'])
 def test_temperature_and_energy_errors_cannot_pass_independently(self):
  n=native();n['samples'][0]['nodeTemperaturesC']['air:urn:pid:room-validation:entity:room-a']=21.
  self.assertFalse(rooms.compare_room(n,reference(),CRITERIA)['pass'])
  n=native();n['combinedEnergyBalanceResidualJ']=.01
  self.assertFalse(rooms.compare_room(n,reference(),CRITERIA)['pass'])
  n=native();n['nodeBalances'][0]['massResidualKg']=.01
  self.assertFalse(rooms.compare_room(n,reference(),CRITERIA)['pass'])
 def test_finest_step_has_its_own_predeclared_accuracy_gate(self):
  n=native();n['samples'][0]['nodeTemperaturesC']['air:urn:pid:room-validation:entity:room-a']+=.1
  self.assertTrue(rooms.compare_room(n,reference(),CRITERIA)['pass'])
  self.assertFalse(rooms.compare_room(n,reference(),CRITERIA,fine=True)['pass'])
 def test_missing_room_time_and_nonfinite_values_fail_closed(self):
  with self.assertRaises(ValueError):rooms.compare_room(native(),[],CRITERIA)
  with self.assertRaises(ValueError):rooms.compare_room({'samples':[]},reference(),CRITERIA)
  rows=reference();rows[0]['roomA.T']='nan'
  with self.assertRaises(ValueError):rooms.compare_room(native(),rows,CRITERIA)
  n=native();del n['samples'][0]['nodeTemperaturesC']['air:urn:pid:room-validation:entity:room-b']
  with self.assertRaises(KeyError):rooms.compare_room(n,reference(),CRITERIA)
if __name__=='__main__':unittest.main()
