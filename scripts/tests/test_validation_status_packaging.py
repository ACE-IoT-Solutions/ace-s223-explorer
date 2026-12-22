"""A published pass must retain the actual captured scope and blocked cases."""
import importlib.util,json,unittest
from pathlib import Path
from unittest.mock import patch
ROOT=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('validation_packager',ROOT/'scripts/package-validation-status.py')
package=importlib.util.module_from_spec(spec);spec.loader.exec_module(package)
class ValidationStatusTests(unittest.TestCase):
 def test_selected_summary_matches_source_counts_and_retains_blocked_building(self):
  files=package.package();status=json.loads(files['status.json'])
  self.assertEqual(status['controls']['signals'],63)
  self.assertEqual(status['rooms']['runtimeComparisons'],24)
  self.assertEqual(status['building']['nativePassed'],0)
  self.assertEqual(status['building']['nativeBlocked'],2)
  self.assertEqual(status['thermalEnvelope']['cases'],2)
  self.assertEqual(status['thermalEnvelope']['runtimeComparisons'],8)
  self.assertFalse(status['thermalEnvelope']['hvacCoupled'])
  self.assertFalse(status['wholeBuildingValidated'])
  self.assertNotIn('receiver-health.json',files)
 def test_a_changed_native_building_outcome_requires_scope_review(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path.endswith('/vdi/result.json'):value['wholeBuildingValidated']=True
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Building support changed'):package.package()
 def test_a_failed_independent_check_cannot_be_packaged_as_a_pass(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/obc-benchmarks-2026-12-14/result.json':value['status']='fail'
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Passing room/control receipts'):package.package()
 def test_unrelated_runtime_receipt_cannot_recertify_a_room_run(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path.endswith('/wasm-parity.json'):value['nativeReceiptSha256']='0'*64
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'same captured run'):package.package()
 def test_failed_external_reference_cannot_be_called_a_reference_pass(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path.endswith('/vdi/result.json'):next(iter(value['results'].values()))['referenceStatus']='fail'
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'External building references'):package.package()
 def test_uncertified_hvac_coupling_cannot_be_claimed(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/thermal-envelope-2026-12-15/result.json':value['hvacCoupled']=True
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Thermal envelope scope changed'):package.package()
 def test_failed_thermal_case_cannot_be_packaged_as_a_pass(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/thermal-envelope-2026-12-15/result.json':value['cases']['TestCase1']['status']='fail'
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Incomplete thermal envelope'):package.package()
 def test_nonfinite_thermal_comparison_cannot_be_packaged(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/thermal-envelope-2026-12-15/result.json':value['cases']['TestCase1']['cadences']['60']['maximumHourlyMeanErrorK']=float('nan')
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'nonfinite'):package.package()
 def test_coupled_examples_do_not_establish_whole_building_validation(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/thermal-coupling-2026-12-15/result.json':value['wholeBuildingValidated']=True
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Coupled thermal scope changed'):package.package()
 def test_coupled_runtime_must_match_the_actual_reference_run(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/thermal-coupling-2026-12-15/wasm-parity.json':value['nativeReceiptSha256']='0'*64
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Coupled thermal receipts'):package.package()

class PedagogyScopeTests(unittest.TestCase):
 def test_functional_receipts_cannot_claim_human_learning_validation(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path.endswith('/acceptance.json'):value['humanLearningValidated']=True
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Pedagogy scope'):package.package()
 def test_pending_browser_work_cannot_be_promoted_to_pass(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path.endswith('/acceptance.json'):
    value['status']='pass';value['browser']['development']['status']='pending'
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'browser acceptance'):package.package()
 def test_functional_receipts_cannot_recertify_independent_physics(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path.endswith('/acceptance.json'):value['independentPhysicalValidation']=True
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Pedagogy scope'):package.package()

if __name__=='__main__':unittest.main()
