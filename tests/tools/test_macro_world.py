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

    def test_world_uses_initial_establishments(self):
        result = self.run_scenario("baseline")
        self.assertEqual(len(result["history"][0]["colonies"]), 59)

    def test_merchandise_is_conserved(self):
        for name in self.profile["scenarios"]:
            result = self.run_scenario(name)
            for previous, current in zip(result["history"], result["history"][1:]):
                previous_states = previous["colonies"]
                current_states = current["colonies"]
                total_imports = 0
                total_exports = 0
                for key, state in current_states.items():
                    flows = state["flows"]
                    expected = (
                        previous_states[key]["stock"]
                        + flows["local_production"]
                        + flows["imports"]
                        - flows["exports"]
                        - flows["consumption_effective"]
                        - flows["losses"]
                    )
                    self.assertEqual(state["stock"], expected, (name, key, current["week"]))
                    total_imports += flows["imports"]
                    total_exports += flows["exports"]
                self.assertEqual(total_imports, total_exports, (name, current["week"]))

    def test_scenarios_emit_expected_events(self):
        expected = {
            "food_shortage": ("industrial_availability_changed", 12, "tharsis"),
            "industrial_failure": ("industrial_failure", 10, "hellas"),
            "trade_embargo": ("trade_embargo", 16, None),
            "crime_wave": ("crime_wave", 12, "ceres"),
            "legitimacy_crisis": ("legitimacy_crisis", 12, "tycho"),
            "player_economic_intervention": ("player_delivery", 30, "tharsis"),
            "player_security_intervention": ("player_security_action", 24, "ceres"),
            "recovery": ("player_delivery", 35, "tharsis"),
        }
        for scenario, (event_type, week, target) in expected.items():
            events = self.run_scenario(scenario)["events"]
            self.assertTrue(
                any(
                    event["type"] == event_type
                    and event["week"] == week
                    and (target is None or event.get("target") == target)
                    for event in events
                ),
                scenario,
            )

    def test_delivery_does_not_restore_industrial_capacity(self):
        result = self.run_scenario("player_economic_intervention")
        before = result["history"][29]["colonies"]["tharsis"]["availability"]
        after = result["history"][30]["colonies"]["tharsis"]["availability"]
        self.assertEqual(before, after)

    def test_player_intervention_changes_the_trajectory(self):
        crisis = self.run_scenario("food_shortage")
        intervention = self.run_scenario("player_economic_intervention")
        self.assertNotEqual(
            crisis["history"][30]["colonies"]["tharsis"]["stock"],
            intervention["history"][30]["colonies"]["tharsis"]["stock"],
        )

    def test_report_profile_is_json(self):
        profile = json.loads(
            (ROOT / "tools/simulations/macro_profile.json").read_text()
        )
        self.assertIn("scenarios", profile)


if __name__ == "__main__":
    unittest.main()
