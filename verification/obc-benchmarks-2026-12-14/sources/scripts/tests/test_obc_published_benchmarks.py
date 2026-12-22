"""Negative controls for published-reference parsing and bounded trajectory checks."""
import importlib.util
from pathlib import Path
import unittest

ROOT=Path(__file__).resolve().parents[2]
def module(name, filename):
    spec=importlib.util.spec_from_file_location(name,ROOT/'scripts'/filename)
    loaded=importlib.util.module_from_spec(spec);spec.loader.exec_module(loaded)
    return loaded
benchmark=module('obc_benchmark','check-obc-published-benchmarks.py')
importer=module('g36_importer','import-buildings-g36.py')

class PublishedBenchmarkTests(unittest.TestCase):
    def test_each_series_keeps_its_own_grid_and_every_variable(self):
        endpoints,series=benchmark.read_reference('last-generated=2024-08-08\ntime=[0,4]\nu=[1,1]\ny=[0,1,2,3,4]')
        checks=benchmark.compare([{'timeSeconds':i,'u':True,'y':float(i)} for i in range(5)],endpoints,series,1)
        self.assertEqual([c['samples'] for c in checks],[2,5])
        self.assertTrue(all(c['pass'] for c in checks))
        with self.assertRaises(KeyError):benchmark.compare([{'timeSeconds':i,'u':True} for i in range(5)],endpoints,series,1)

    def test_discrete_roundoff_is_visible_but_raw_discrete_gate_remains_exact(self):
        samples=[{'timeSeconds':0,'y':0},{'timeSeconds':1,'y':0}]
        expected={'y':[0,3.030908857226677e-14]}
        check=benchmark.compare(samples,[0,1],expected,1)[0]
        self.assertTrue(check['pass'])
        self.assertEqual(check['maxReferenceDistanceFromInteger'],expected['y'][1])
        self.assertFalse(benchmark.compare(samples,[0,1],expected,1,exact_discrete=True)[0]['pass'])
        self.assertTrue(benchmark.compare(samples,[0,1],{'y':[0,0]},1,exact_discrete=True)[0]['pass'])
        for exact in [False,True]:
            self.assertFalse(benchmark.compare(samples,[0,1],{'y':[0,1]},1,exact_discrete=exact)[0]['pass'])

    def test_alignment_cannot_hide_late_events_or_real_value_errors(self):
        samples=[{'timeSeconds':t,'y':float(t>=3)} for t in range(5)]
        self.assertFalse(benchmark.compare(samples,[0,4],{'y':[0,1,1,1,1]},1)[0]['pass'])
        self.assertFalse(benchmark.compare([{'timeSeconds':t,'y':.01} for t in range(2)],[0,1],{'y':[0,0]},1)[0]['pass'])
        with self.assertRaises(ValueError):benchmark.compare([{'timeSeconds':0,'y':0.}],[0,10],{'y':[0,0]},1)

    def test_malformed_or_nonfinite_data_fail_closed(self):
        for text in ['time=[0,1]\ny=[0,NaN]','time=[0,1]\ny=[0,1]\ny=[1,0]','time=[0,1]\ny=[]']:
            with self.assertRaises(ValueError):benchmark.read_reference(text)
        with self.assertRaises(ValueError):benchmark.compare([{'timeSeconds':0,'y':float('inf')}],[0,1],{'y':[0,0]},1)

class ModelicaConcatenationTests(unittest.TestCase):
    def test_table_row_and_column_concatenation_and_third_axis(self):
        rows=[importer.concatenate(2,[[t]],[[v]]) for t,v in [(0,0),(5,1),(10,0)]]
        self.assertEqual(importer.concatenate(1,*rows),[[0,0],[5,1],[10,0]])
        self.assertEqual(importer.concatenate(3,[[[1]],[[2]]],[[[3]],[[4]]]),[[[1,3]],[[2,4]]])
        self.assertEqual(importer.concatenate(1,[1,2],[3]),[1,2,3])
    def test_invalid_rank_shape_and_axis_are_rejected(self):
        for args in [(0,[1],[2]),(True,[1],[2]),(2,[1],[2]),(2,[[1]],[[2],[3]]),(1,[[1],[2,3]],[[4]])]:
            with self.assertRaises(ValueError):importer.concatenate(*args)

if __name__=='__main__':unittest.main()
