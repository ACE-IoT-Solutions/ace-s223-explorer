import importlib.util
import json
from pathlib import Path
import unittest

from rdflib import Graph


SCRIPT = Path(__file__).resolve().parents[1] / "generate-catalog.py"
SPEC = importlib.util.spec_from_file_location("catalog_generator", SCRIPT)
GENERATOR = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GENERATOR)


class CatalogShapeExtractionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.graph = Graph().parse(GENERATOR.TTL, format="turtle")

    def test_non_s223_namespace_subclasses_are_not_editor_classes(self):
        classes = GENERATOR.declared_s223_classes(self.graph)
        for name in ("ChilledWaterCoil", "ChilledWaterValve", "HotWaterCoil",
                     "HotWaterValve", "ElectricHeatingCoil", "FanWithVFD",
                     "TwoPositionDamper"):
            self.assertNotIn(GENERATOR.S223[name], classes)
        catalog = json.loads(GENERATOR.JSON.read_text())
        self.assertFalse(any(item["s223_class"] in {
            "ChilledWaterCoil", "ChilledWaterValve", "HotWaterCoil", "HotWaterValve",
            "ElectricHeatingCoil", "FanWithVFD", "TwoPositionDamper"
        } for item in catalog["templates"]))

    def test_base_sensor_is_in_sensor_subclass_closure(self):
        self.assertIn(GENERATOR.S223.Sensor, GENERATOR.sensor_classes(self.graph))
        catalog = json.loads(GENERATOR.JSON.read_text())
        base_sensor = next(item for item in catalog["templates"] if item["s223_class"] == "Sensor")
        self.assertTrue(base_sensor["sensor"])

    def test_point_minimum_and_pair_requirements_are_extracted(self):
        reqs = GENERATOR.shape_requirements(self.graph, GENERATOR.S223.AirHeatExchanger)
        inlets = [item for item in reqs if item["pointClass"] == "InletConnectionPoint"]
        outlets = [item for item in reqs if item["pointClass"] == "OutletConnectionPoint"]
        self.assertTrue(any(item["minimum"] == 2 and item["mediumClass"] == "Fluid-Air"
                            and item["pairedPointClass"] == "OutletConnectionPoint" for item in inlets))
        self.assertTrue(any(item["minimum"] == 2 and item["pairedPointClass"] == "InletConnectionPoint"
                            for item in outlets))
        storage = GENERATOR.shape_requirements(self.graph, GENERATOR.S223.ThermalEnergyStorageUnit)
        self.assertTrue(any(item["minimum"] == 2 and item["pointClass"] == "ConnectionPoint"
                            for item in storage))

    def test_role_contains_and_alternative_constraints_are_exposed(self):
        radiator = GENERATOR.S223.Radiator
        self.assertIn({"minimum": 1, "allowedRoles": ["Role-Heating"]},
                      GENERATOR.role_requirements(self.graph, radiator))
        fan_coil = GENERATOR.S223.FanCoilUnit
        contains = GENERATOR.contains_requirements(self.graph, fan_coil)
        self.assertTrue({"minimum": 1, "class": "Fan"} in contains)
        self.assertTrue({"minimum": 1, "class": "Coil"} in contains)
        element_alternatives = GENERATOR.alternative_requirements(
            self.graph, GENERATOR.S223.ElectricResistanceElement)
        self.assertTrue(any(item["operator"] == "xone" and item["branches"] == 2
                            for item in element_alternatives))

    def test_availability_requires_recipe_roles_pairs_and_contained_members(self):
        hints = json.loads(GENERATOR.HINTS.read_text())
        air = next(item for item in hints["templates"] if item["id"] == "air-heat-exchanger")
        ports = [{"id": item[0], "medium": item[1], "role": item[2]} for item in air["ports"]]
        requirements = GENERATOR.shape_requirements(self.graph, GENERATOR.S223.AirHeatExchanger)
        available, _ = GENERATOR.template_availability(
            self.graph, air, ports, requirements,
            GENERATOR.role_requirements(self.graph, GENERATOR.S223.AirHeatExchanger), [])
        self.assertTrue(available)
        air_without_pairs = dict(air, paired_ports=[])
        available, reason = GENERATOR.template_availability(
            self.graph, air_without_pairs, ports, requirements, [], [])
        self.assertFalse(available)
        self.assertIn("pairedConnectionPoint", reason)

        radiator = next(item for item in hints["templates"] if item["id"] == "radiator")
        radiator_class = GENERATOR.S223.Radiator
        ports = [{"id": item[0], "medium": item[1], "role": item[2]} for item in radiator["ports"]]
        available, reason = GENERATOR.template_availability(
            self.graph, dict(radiator, equipment_roles=[]), ports,
            GENERATOR.shape_requirements(self.graph, radiator_class),
            GENERATOR.role_requirements(self.graph, radiator_class), [])
        self.assertFalse(available)
        self.assertIn("Role-Heating", reason)

        fan_coil = next(item for item in hints["templates"] if item["id"] == "fan-coil-unit")
        available, reason = GENERATOR.template_availability(
            self.graph, fan_coil, [], [], [],
            GENERATOR.contains_requirements(self.graph, GENERATOR.S223.FanCoilUnit))
        self.assertFalse(available)
        self.assertIn("contained equipment", reason)

    def test_sensor_standalone_create_requires_measurement_context(self):
        hints = json.loads(GENERATOR.HINTS.read_text())
        sensor = next(item for item in hints["templates"]
                      if item["id"] == "differential-pressure-sensor")
        available, reason = GENERATOR.template_availability(
            self.graph, sensor, [], [], [], [], sensor=True)
        self.assertFalse(available)
        self.assertIn("observed Property", reason)
        self.assertIn("reference location", reason)
        catalog = json.loads(GENERATOR.JSON.read_text())
        for item in catalog["templates"]:
            if item["sensor"]:
                self.assertFalse(item["authoringAvailable"], item["id"])


if __name__ == "__main__":
    unittest.main()
