"""Artifact equality must ignore only RDF bnode names and keyed context order."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('proof', Path(__file__).parents[1] / 'normalize-artifact-proof.py')
proof = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proof)


class ProofTests(unittest.TestCase):
    def test_keyed_context_is_a_multiset_with_opaque_values(self):
        a = dict(key='a', label='A', source='model', value={'sequence': [1, 2]})
        b = dict(key='b', label='B', source='model', value=True)
        normalize = lambda items: proof.normalize({'addedContext': items})
        self.assertEqual(normalize([a, b]), normalize([b, a]))
        self.assertNotEqual(normalize([a, b]), normalize([a]))
        self.assertNotEqual(normalize([a, a, b]), normalize([a, b]))
        changed = dict(a, value={'sequence': [2, 1]})
        self.assertNotEqual(normalize([a, b]), normalize([changed, b]))
        self.assertNotEqual(proof.normalize({'nodes': [a, b]}), proof.normalize({'nodes': [b, a]}))

    def test_rdf_bnode_identity_but_exact_numeric_lexical_forms(self):
        normalize = lambda rdf: proof.normalize({'turtle': rdf})
        self.assertEqual(normalize('_:a <urn:p> "x" .'), normalize('_:b <urn:p> "x" .'))
        datatype = '<http://www.w3.org/2001/XMLSchema#integer>'
        self.assertNotEqual(normalize(f'<urn:s> <urn:p> "01"^^{datatype} .'),
                            normalize(f'<urn:s> <urn:p> "1"^^{datatype} .'))


if __name__ == '__main__':
    unittest.main()
