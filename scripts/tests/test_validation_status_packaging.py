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

class CommunicationsRuntimeScopeTests(unittest.TestCase):
 def test_runtime_review_cannot_promote_shared_physics_or_hosted_verification(self):
  load=package.load
  for key in ['humanLearningValidated','independentPhysicalValidation','publishedVerification','planComplete']:
   def changed(path):
    value=load(path)
    if path=='verification/communications-rust-review-2026-12-21/review.json':value[key]=True
    return value
   with patch.object(package,'load',side_effect=changed):
    with self.assertRaisesRegex(ValueError,'Communications/runtime scope'):package.package()
 def test_timing_receipt_must_match_the_reviewed_runtime(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/communications-rust-review-2026-12-21/browser-medians.json':value['after']['runtimeWasmIdentities']=['0'*64]
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'builds differ'):package.package()

class CommunicationsBrowserCaptureTests(unittest.TestCase):
 def test_changed_raw_browser_report_cannot_retain_passing_receipt(self):
  original=Path.read_bytes
  def changed(path):
   raw=original(path)
   if path.name=='browser-production.json' and path.parent.name=='communications-rust-review-2026-12-21':
    value=json.loads(raw);value['stats']['unexpected']=1
    return json.dumps(value).encode()
   return raw
  with patch.object(Path,'read_bytes',changed):
   with self.assertRaisesRegex(ValueError,'captured browser report differs'):package.package()

class RetainedDatasetScopeTests(unittest.TestCase):
 def test_functional_followup_cannot_claim_human_physics_hosted_or_complete_plan(self):
  load=package.load
  for key in ['humanLearningValidated','independentPhysicalValidation','publishedVerification','planComplete']:
   def changed(path):
    value=load(path)
    if path=='verification/rust-quality-followup-2026-12-22/review.json':value[key]=True
    return value
   with patch.object(package,'load',side_effect=changed):
    with self.assertRaisesRegex(ValueError,'Rust quality follow-up scope'):package.package()
 def test_a_different_runtime_cannot_certify_the_retained_dataset_build(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/rust-quality-followup-2026-12-22/review.json':value['status']='pass'
   if path=='verification/rust-quality-followup-2026-12-22/retained-runtime/result.json':value['wasmSha256']='0'*64
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'runtime evidence incomplete'):package.package()
 def test_performance_must_identify_the_reviewed_runtime(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/rust-quality-followup-2026-12-22/browser-performance.json':value['after']['runtimeWasmIdentities']=['0'*64]
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Dataset performance build differs'):package.package()
 def test_an_empty_lifecycle_result_is_not_operation_validation(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/rust-quality-followup-2026-12-22/review.json':value['status']='pass'
   if path=='verification/rust-quality-followup-2026-12-22/retained-runtime/result.json':value['lifecycle']={}
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'runtime evidence incomplete'):package.package()

class SharedCdlCaptureTests(unittest.TestCase):
 def test_shared_viewer_checks_cannot_certify_unrelated_scope(self):
  load=package.load
  for field in ['humanLearningValidated','independentPhysicalValidation','publishedVerification']:
   def changed(path):
    value=load(path)
    if path=='verification/shared-cdl-0.1.2-2026-12-22/review.json':value[field]=True
    return value
   with patch.object(package,'load',side_effect=changed):
    with self.assertRaisesRegex(ValueError,'Shared CDL capture scope'):package.package()
 def test_shared_capture_must_match_installed_package_pins(self):
  load=package.load
  def changed(path):
   value=load(path)
   if path=='verification/shared-cdl-0.1.2-2026-12-22/review.json':value['packages']['@ace-iot/cdl-diagram']='0.1.1'
   return value
  with patch.object(package,'load',side_effect=changed):
   with self.assertRaisesRegex(ValueError,'Shared CDL capture package pins differ'):package.package()

if __name__=='__main__':unittest.main()
