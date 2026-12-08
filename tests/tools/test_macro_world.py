import json
import unittest
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/simulations"))
import macro_world  # noqa: E402


class MacroWorldTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        profile = macro_world.load_profile(
            ROOT / "tools/simulations/macro_profile.json"
        )
        cls.profile = profile

    def run_scenario(self, name):
        return macro_world.Model.from_files(self.profile, name).run()

    def test_all_scenarios_are_deterministic(self):
        for name in self.profile["scenarios"]:
            first = self.run_scenario(name)
            second = self.run_scenario(name)
            self.assertEqual(first, second, name)

    def test_state_values_remain_bounded(self):
        for name in self.profile["scenarios"]:
            result = self.run_scenario(name)
            for point in result["history"]:
                for state in point["colonies"].values():
                    self.assertGreaterEqual(state["stock"], 0)
                    for field in (
                        "availability", "discontent", "cohesion", "legitimacy",
                        "crime_pressure", "intervention_capacity", "technology",
                    ):
                        self.assertGreaterEqual(state[field], 0)
                        self.assertLessEqual(state[field], macro_world.PPM)

    def test_scenarios_emit_expected_significant_events(self):
        self.assertTrue(self.run_scenario("food_shortage")["events"])
        self.assertTrue(self.run_scenario("trade_embargo")["events"])
        self.assertTrue(self.run_scenario("crime_wave")["events"])
        self.assertTrue(self.run_scenario("legitimacy_crisis")["events"])

    def test_player_intervention_changes_the_trajectory(self):
        crisis = self.run_scenario("food_shortage")
        intervention = self.run_scenario("player_economic_intervention")
        self.assertNotEqual(
            crisis["history"][-1]["colonies"]["tharsis"]["stock"],
            intervention["history"][-1]["colonies"]["tharsis"]["stock"],
        )

    def test_report_profile_is_json(self):
        profile = json.loads(
            (ROOT / "tools/simulations/macro_profile.json").read_text()
        )
        self.assertIn("scenarios", profile)


if __name__ == "__main__":
    unittest.main()
