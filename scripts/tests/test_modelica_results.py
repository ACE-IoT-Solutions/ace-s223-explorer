"""Signed aliases and parameters must come from actual MAT data blocks."""
import csv
from pathlib import Path
import sys,tempfile,unittest
import numpy as np
from scipy.io import savemat
sys.path.insert(0,str(Path(__file__).parents[1]))
from modelica_results import export_mat_csv


def chars(rows):
    width=max(map(len,rows))
    return np.array([list(row.ljust(width))for row in rows],dtype='U1')


class ResultTests(unittest.TestCase):
    def fixture(self):
        return {'Aclass':chars(['Atrajectory','1.1','','binTrans']),
                'name':np.ascontiguousarray(chars(['time','command','measurement','negative']).T),
                'dataInfo':np.array([[0,1,2,2],[1,2,2,-2],[0,0,0,0],[-1,-1,-1,-1]],dtype=np.int32),
                'data_1':np.array([[0.,2.],[3.,3.]]),
                'data_2':np.array([[0.,1.,2.],[10.,11.,12.]])}

    def test_actual_parameter_and_signed_variable_aliases(self):
        with tempfile.TemporaryDirectory()as folder:
            source=Path(folder)/'actual.mat';target=Path(folder)/'actual.csv'
            savemat(source,self.fixture(),format='4')
            export_mat_csv(source,target,['time','command','measurement','negative'])
            with target.open()as stream:rows=list(csv.DictReader(stream))
            self.assertEqual([float(row['command'])for row in rows],[3.,3.,3.])
            self.assertEqual([float(row['negative'])for row in rows],[-10.,-11.,-12.])
            self.assertEqual([float(row['time'])for row in rows],[0.,1.,2.])

    def test_missing_results_and_nonconstant_parameter_are_rejected(self):
        with tempfile.TemporaryDirectory()as folder:
            source=Path(folder)/'actual.mat';target=Path(folder)/'actual.csv'
            data=self.fixture();savemat(source,data,format='4')
            with self.assertRaisesRegex(ValueError,'Missing executed'):
                export_mat_csv(source,target,['missing'])
            data['data_1'][1,1]=4.;savemat(source,data,format='4')
            with self.assertRaisesRegex(ValueError,'Nonconstant parameter'):
                export_mat_csv(source,target,['command'])
