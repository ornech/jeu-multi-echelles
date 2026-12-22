import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/simulations"))
import macro_initial_analysis  # noqa: E402
import macro_world  # noqa: E402


class MacroInitialAnalysisTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.profile = macro_world.load_profile(
            ROOT / "tools/simulations/macro_profile.json"
        )
        cls.analysis = macro_initial_analysis.build_analysis(cls.profile)

    def test_all_initial_establishments_are_examined(self):
        self.assertEqual(self.analysis["establishments_count"], 51)

    def test_initial_relational_contradictions_are_detected(self):
        pairs = self.analysis["rivalry_pairs"]
        self.assertIn(("tycho", "serenitatis", "rivalite"), pairs)
        self.assertIn(("tharsis", "hellas", "rivalite"), pairs)

    def test_goods_consumed_without_local_production_are_deficits(self):
        deficits = {
            (item["establishment"], item["good"]): item["deficit"]
            for item in self.analysis["market_deficits"]
        }
        # Kourou drinks 2 kg of water per inhabitant and period and produces none.
        self.assertEqual(deficits[("kourou", "water")], 48000)
        self.assertNotIn(("kourou", "sugar"), deficits)

    def test_initial_tensions_are_not_fabricated(self):
        tensions = self.analysis["tensions"]
        self.assertEqual(tensions["technology_dependency"]["maximum_ppm"], 0)
        self.assertEqual(tensions["criminality"]["maximum_ppm"], 0)

    def test_initial_override_changes_only_existing_state(self):
        profile = dict(self.profile)
        profile["initial_overrides"] = {
            "ceres": {"technology_ppm": 400000, "crime_pressure_ppm": 450000}
        }
        model = macro_world.Model.from_files(profile, "baseline")
        ceres = model.colonies["ceres"]
        self.assertEqual(ceres.technology, 400000)
        self.assertEqual(ceres.crime_pressure, 450000)
        self.assertFalse(hasattr(ceres, "structural_tension"))

    def test_relations_are_separate_from_local_scores(self):
        structural = macro_world.load_profile(
            ROOT / "tools/simulations/macro_structural_experiment_profile.json"
        )
        profile = dict(self.profile)
        profile["structural"] = structural["structural"]
        model = macro_world.Model.from_files(profile, "baseline")
        self.assertIn(
            ("tycho", "serenitatis", "rivalite"),
            {
                (item["de"], item["envers"], item["niveau"])
                for item in model.relation_facts
            },
        )
        self.assertEqual(model.structural_scores()["tycho"]["political_rivalry"], 0)


if __name__ == "__main__":
    unittest.main()
