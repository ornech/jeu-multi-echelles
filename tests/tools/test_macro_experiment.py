import json
import sys
import unittest
from copy import deepcopy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/simulations"))
import macro_experiment  # noqa: E402
import macro_world  # noqa: E402


class MacroExperimentTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.experiment_profile = macro_experiment.load_profile(
            ROOT / "tools/simulations/macro_experiment_profile.json"
        )
        cls.base_profile = macro_experiment.load_profile(
            ROOT / "tools/simulations/macro_profile.json"
        )

    def small_profile(self):
        profile = deepcopy(self.experiment_profile)
        profile["horizons_years"] = [1]
        profile["seeds"] = [20261208, 20261209]
        profile["configurations"] = {
            "sans_intervention": ["baseline"],
            "perturbations_conditionnelles": ["crime_wave"],
            "interventions_joueurs": ["player_security_intervention"],
        }
        return profile

    def test_campaign_is_deterministic(self):
        profile = self.small_profile()
        first = macro_experiment.run_campaign(profile, self.base_profile)
        second = macro_experiment.run_campaign(profile, self.base_profile)
        self.assertEqual(first, second)

    def test_campaign_contains_three_configurations_and_implantations(self):
        summaries, trajectories, events = macro_experiment.run_campaign(
            self.small_profile(), self.base_profile
        )
        self.assertEqual({item["configuration"] for item in summaries}, {
            "sans_intervention",
            "perturbations_conditionnelles",
            "interventions_joueurs",
        })
        self.assertEqual({item["implantations"] for item in summaries}, {59})
        self.assertTrue(trajectories)
        self.assertTrue(events)

    def test_profile_covers_requested_horizons_and_multiple_seeds(self):
        self.assertEqual(self.experiment_profile["horizons_years"], [1, 5, 10, 20])
        self.assertGreaterEqual(len(self.experiment_profile["seeds"]), 2)

    def test_player_configuration_changes_an_observed_trajectory(self):
        profile = self.small_profile()
        profile["configurations"]["perturbations_conditionnelles"] = ["crime_wave"]
        summaries, _, _ = macro_experiment.run_campaign(profile, self.base_profile)
        disturbed = next(
            item for item in summaries
            if item["configuration"] == "perturbations_conditionnelles"
        )
        player = next(
            item for item in summaries
            if item["configuration"] == "interventions_joueurs"
        )
        self.assertNotEqual(
            disturbed["final_discontent_mean"],
            player["final_discontent_mean"],
        )

    def test_opportunity_domains_report_absences(self):
        result = macro_world.Model.from_files(self.base_profile, "baseline").run()
        domains = macro_experiment.opportunity_domains(result["opportunities"])
        self.assertIn("industrie", domains)
        self.assertNotIn("piraterie", domains)

    def test_crisis_duration_is_non_negative(self):
        profile = self.small_profile()
        summaries, _, _ = macro_experiment.run_campaign(profile, self.base_profile)
        self.assertTrue(all(item["crisis_duration_weeks"] >= 0 for item in summaries))

    def test_structural_tension_survives_beyond_old_event_horizon(self):
        structural = macro_experiment.load_profile(
            ROOT / "tools/simulations/macro_structural_experiment_profile.json"
        )
        base = deepcopy(self.base_profile)
        base["weeks"] = 288
        base["seed"] = structural["seeds"][0]
        base["structural"] = deepcopy(structural["structural"])
        base["structural"]["activation_threshold_ppm"] = 0
        base["structural"]["base_probability_ppm"] = macro_world.PPM
        base["structural"]["cooldown_weeks"] = 286
        result = macro_world.Model.from_files(base, "baseline").run()
        self.assertTrue(
            any(
                event["type"] == "structural_tension_manifested"
                and event["week"] > 286
                for event in result["events"]
            )
        )
        episodes = macro_experiment.crisis_episodes(result, structural)
        self.assertTrue(all(item["start_week"] >= 1 for item in episodes))


if __name__ == "__main__":
    unittest.main()
