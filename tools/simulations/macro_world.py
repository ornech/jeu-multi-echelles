#!/usr/bin/env python3
"""Independent deterministic prototype of the 17-variable macro model.

This is an experiment, not a game rule and not a Rust-kernel component.
Physical relations use world state. Decision relations use delayed observations
from the actor's information view. No individual actor is generated.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import time
try:
    import tomllib
except ModuleNotFoundError:  # Python 3.10; tomli is a test-tool dependency.
    import tomli as tomllib
from dataclasses import dataclass, field
from pathlib import Path

PPM = 1_000_000
ROOT = Path(__file__).resolve().parents[2]


def clamp(value: int, low: int = 0, high: int = PPM) -> int:
    return max(low, min(high, value))


def scaled(value: int, factor_ppm: int) -> int:
    return value * factor_ppm // PPM


def counter_draw(seed: int, scenario: str, week: int, name: str, bound: int = PPM) -> int:
    raw = f"{seed}:{scenario}:{week}:{name}".encode()
    return int.from_bytes(hashlib.sha256(raw).digest()[:8], "big") % bound


@dataclass
class Colony:
    key: str
    name: str
    population: int
    carrying_capacity: int
    stock: int
    nominal_capacity: int
    availability: int
    discontent: int
    cohesion: int
    power: str
    legitimacy: int
    crime_pressure: int
    intervention_capacity: int
    attitude: dict[str, int] = field(default_factory=dict)
    restrictions: dict[str, int] = field(default_factory=dict)
    supply_flow: int = 0
    consumption: int = 0
    price: int = PPM
    technology: int = 500_000


@dataclass
class Model:
    profile: dict
    scenario: str
    colonies: dict[str, Colony]
    history: list[dict] = field(default_factory=list)
    events: list[dict] = field(default_factory=list)
    flows: dict[str, dict[str, int]] = field(default_factory=dict)

    @classmethod
    def from_files(cls, profile: dict, scenario: str) -> "Model":
        with (ROOT / "data/monde-depart/etats.toml").open("rb") as handle:
            states = tomllib.load(handle)["etat"]
        initial = profile["initial"]
        colonies = {}
        for state in states:
            population = int(state["habitants"])
            colonies[state["id"]] = Colony(
                key=state["id"],
                name=state["nom"],
                population=population,
                carrying_capacity=scaled(
                    population, initial["carrying_capacity_factor_ppm"]
                ),
                stock=population * profile["initial"]["stock_weeks"],
                nominal_capacity=scaled(
                    population,
                    profile["nominal_capacity_by_state_ppm"].get(
                        state["id"], initial["nominal_capacity_ppm"]
                    ),
                ),
                availability=initial["availability_ppm"],
                discontent=0,
                cohesion=initial["cohesion_ppm"],
                power=state["id"],
                legitimacy=initial["legitimacy_ppm"],
                crime_pressure=0,
                intervention_capacity=initial["intervention_capacity_ppm"],
                technology=initial["technology_ppm"],
            )
        return cls(profile, scenario, colonies)

    @property
    def laws(self) -> dict:
        return self.profile["laws"]

    def configured_events(self, week: int) -> list[dict]:
        return [
            event for event in self.profile["scenarios"][self.scenario]
            if event["week"] == week
        ]

    def observe(self, key: str, week: int, field_name: str) -> int:
        delay = self.profile["information_delay_periods"]
        observed_week = max(0, week - delay)
        if observed_week == 0:
            return getattr(self.colonies[key], field_name)
        for point in reversed(self.history):
            if point["week"] <= observed_week:
                return point["colonies"][key][field_name]
        return getattr(self.colonies[key], field_name)

    def event(self, week: int, kind: str, detail: dict) -> None:
        self.events.append({"week": week, "type": kind, **detail})

    def apply_external_events(self, week: int) -> None:
        for event in self.configured_events(week):
            kind = event["type"]
            target = self.colonies.get(event.get("target"))
            if kind == "supply_cut" and target:
                target.availability = scaled(target.availability, PPM - event["value_ppm"])
                self.event(week, "industrial_availability_changed", {"target": target.key})
            elif kind == "availability_cut" and target:
                target.availability = event["value_ppm"]
                self.event(week, "industrial_failure", {"target": target.key})
            elif kind == "crime_pressure" and target:
                target.crime_pressure = clamp(target.crime_pressure + event["value_ppm"])
                self.event(week, "crime_wave", {"target": target.key})
            elif kind == "legitimacy_shock" and target:
                target.legitimacy = clamp(target.legitimacy - event["value_ppm"])
                self.event(week, "legitimacy_crisis", {"target": target.key})
            elif kind == "embargo":
                source, destination = self.colonies[event["source"]], self.colonies[event["target"]]
                source.restrictions[destination.key] = event["value_ppm"]
                self.event(week, "trade_embargo", {"source": source.key, "target": destination.key})
            elif kind == "player_supply" and target:
                target.availability = max(target.availability, event["value_ppm"])
                self.event(week, "player_supply_action", {"target": target.key})
            elif kind == "player_intervention" and target:
                target.intervention_capacity = max(
                    target.intervention_capacity, event["value_ppm"]
                )
                target.crime_pressure = max(
                    0, target.crime_pressure - event["value_ppm"] // 2
                )
                self.event(week, "player_security_action", {"target": target.key})

    def decision_step(self, week: int) -> dict[str, dict[str, int]]:
        """Decision relations: only delayed observations are available."""
        decisions = {key: {"imports": 0, "exports": 0, "intervention": 0}
                     for key in self.colonies}
        trade_fraction = self.laws["trade_fraction_ppm"]
        for source in self.colonies.values():
            observed_stock = self.observe(source.key, week, "stock")
            observed_price = self.observe(source.key, week, "price")
            for target in self.colonies.values():
                if source.key == target.key:
                    continue
                restriction = source.restrictions.get(target.key, 0)
                if restriction >= PPM:
                    continue
                surplus = max(0, observed_stock - source.population * 4)
                need = max(0, target.population * 4 - self.observe(target.key, week, "stock"))
                amount = min(surplus, need)
                amount = scaled(amount, trade_fraction)
                amount = scaled(amount, PPM - restriction)
                if observed_price <= self.observe(target.key, week, "price"):
                    decisions[source.key]["exports"] += amount
                    decisions[target.key]["imports"] += amount
        for colony in self.colonies.values():
            observed_crime = self.observe(colony.key, week, "crime_pressure")
            observed_discontent = self.observe(colony.key, week, "discontent")
            if max(observed_crime, observed_discontent) > self.laws["event_threshold_ppm"]:
                decisions[colony.key]["intervention"] = scaled(
                    colony.intervention_capacity, PPM // 2
                )
        return decisions

    def physical_step(self, week: int, decisions: dict[str, dict[str, int]]) -> None:
        """Physical relations: no actor knowledge is consulted here."""
        laws = self.laws
        export_total = {key: 0 for key in self.colonies}
        import_total = {key: 0 for key in self.colonies}
        for key, decision in decisions.items():
            export_total[key] = decision["exports"]
            import_total[key] = decision["imports"]
        for colony in self.colonies.values():
            local_production = scaled(
                colony.nominal_capacity, scaled(colony.availability, colony.technology)
            )
            losses = scaled(colony.stock, laws["loss_ppm"])
            demand = colony.population
            available = colony.stock + local_production + import_total[colony.key]
            effective = min(demand, available)
            colony.stock = max(
                0,
                available - effective - export_total[colony.key] - losses,
            )
            colony.supply_flow = import_total[colony.key]
            colony.consumption = effective
            self.flows[colony.key] = {
                "local_production": local_production,
                "imports": import_total[colony.key],
                "exports": export_total[colony.key],
                "consumption_effective": effective,
                "losses": losses,
            }
            target_price = scaled(PPM, laws["price_floor_ppm"])
            if colony.population:
                coverage = colony.stock * PPM // max(1, colony.population)
                target_price = clamp(
                    PPM + (PPM - min(PPM, coverage * PPM // 8)),
                    laws["price_floor_ppm"],
                    laws["price_ceiling_ppm"],
                )
            colony.price += (target_price - colony.price) // 3
            shortage = max(0, demand - effective)
            price_pressure = max(0, colony.price - PPM)
            colony.discontent = clamp(
                colony.discontent
                + shortage * PPM // max(1, demand)
                + price_pressure // 12
                - scaled(colony.discontent, laws["discontent_recovery_ppm"]),
            )
            cohesion_target = PPM - colony.discontent // 2
            colony.cohesion += (cohesion_target - colony.cohesion) // 5
            colony.legitimacy = clamp(
                colony.legitimacy
                + (colony.cohesion - colony.legitimacy) // 20
                - colony.discontent // 30,
            )
            crime_target = clamp(
                colony.discontent // 2
                + (PPM - colony.cohesion) // 3
            )
            colony.crime_pressure += (
                crime_target - colony.crime_pressure
            ) // 6
            intervention = decisions[colony.key]["intervention"]
            colony.crime_pressure = max(0, colony.crime_pressure - intervention // 4)
            colony.intervention_capacity = clamp(
                colony.intervention_capacity
                + (PPM - colony.intervention_capacity)
                // max(1, PPM // laws["intervention_recovery_ppm"])
                - intervention // 8
            )
            capacity_target = colony.carrying_capacity
            population_delta = (capacity_target - colony.population) * laws[
                "population_adjustment_ppm"
            ] // PPM
            population_delta -= colony.discontent * laws["population_adjustment_ppm"] // PPM
            colony.population = max(1, colony.population + population_delta)

    def record(self, week: int) -> None:
        self.history.append({
            "week": week,
            "colonies": {
                key: {
                    "stock": colony.stock,
                    "supply_flow": colony.supply_flow,
                    "consumption": colony.consumption,
                    "price": colony.price,
                    "nominal_capacity": colony.nominal_capacity,
                    "availability": colony.availability,
                    "discontent": colony.discontent,
                    "cohesion": colony.cohesion,
                    "power": colony.power,
                    "legitimacy": colony.legitimacy,
                    "crime_pressure": colony.crime_pressure,
                    "intervention_capacity": colony.intervention_capacity,
                    "population": colony.population,
                    "carrying_capacity": colony.carrying_capacity,
                    "technology": colony.technology,
                    "flows": self.flows.get(key, {}),
                }
                for key, colony in self.colonies.items()
            },
        })

    def run(self) -> dict:
        self.record(0)
        for week in range(1, self.profile["weeks"] + 1):
            self.apply_external_events(week)
            decisions = self.decision_step(week)
            self.physical_step(week, decisions)
            self.record(week)
            self.significant_events(week)
        return {
            "scenario": self.scenario,
            "weeks": self.profile["weeks"],
            "history": self.history,
            "events": self.events,
            "opportunities": scenario_opportunities(self.scenario),
        }

    def significant_events(self, week: int) -> None:
        current = self.history[-1]["colonies"]
        previous = self.history[-2]["colonies"]
        threshold = self.laws["event_threshold_ppm"]
        for key, state in current.items():
            old = previous[key]
            checks = [
                ("food_shortage", state["consumption"] < state["population"] * 9 // 10),
                ("legitimacy_crisis", state["legitimacy"] < PPM // 3),
                ("criminal_pressure_high", state["crime_pressure"] > threshold),
                ("social_recovery", state["discontent"] < old["discontent"] and old["discontent"] > threshold),
            ]
            for kind, active in checks:
                was_active = {
                    "food_shortage": old["consumption"] < old["population"] * 9 // 10,
                    "legitimacy_crisis": old["legitimacy"] < PPM // 3,
                    "criminal_pressure_high": old["crime_pressure"] > threshold,
                    "social_recovery": False,
                }[kind]
                if active and not was_active:
                    self.event(week, kind, {"target": key})


def load_profile(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def scenario_opportunities(scenario: str) -> list[str]:
    opportunities = {
        "baseline": ["observer les écarts de prix et préparer un premier contrat"],
        "food_shortage": ["ravitailler l'implantation avant l'épuisement du stock"],
        "industrial_failure": ["réparer, remplacer ou protéger l'installation"],
        "trade_embargo": ["négocier une licence ou ouvrir une route de contournement"],
        "crime_wave": ["escorter un flux ou fournir une information aux intervenants"],
        "legitimacy_crisis": ["soutenir, contester ou négocier avec le pouvoir"],
        "crisis_spread": ["empêcher la transmission de la crise à l'implantation voisine"],
        "player_economic_intervention": ["arbitrer entre coût du ravitaillement et récupération"],
        "player_security_intervention": ["déployer une capacité de sécurité avant la saturation"],
        "recovery": ["choisir le moment et la destination d'un soutien de récupération"],
    }
    return opportunities.get(scenario, [])


def markdown_report(results: list[dict], elapsed: float) -> str:
    lines = [
        "# Prototype macroscopique : résultats expérimentaux",
        "",
        "Paramètres expérimentaux, non valeurs définitives. Le prototype est "
        "indépendant du noyau Rust et ne simule aucun individu absent.",
        "",
        f"- Scénarios : {len(results)}",
        f"- Coût total : {elapsed:.3f} s",
        "",
        "| Scénario | événements | population finale | stock final moyen | mécontentement final moyen |",
        "|---|---:|---:|---:|---:|",
    ]
    for result in results:
        final = result["history"][-1]["colonies"].values()
        final = list(final)
        lines.append(
            f"| {result['scenario']} | {len(result['events'])} | "
            f"{sum(x['population'] for x in final) // len(final)} | "
            f"{sum(x['stock'] for x in final) // len(final)} | "
            f"{sum(x['discontent'] for x in final) // len(final)} |"
        )
        lines.append(f"\n**{result['scenario']} — opportunité :** {', '.join(result['opportunities'])}.")
    lines += [
        "",
        "## Trajectoires par scénario",
        "",
        "Les valeurs ci-dessous sont les moyennes des implantations aux semaines "
        "0, 52, 104 et 156. Les trajectoires complètes et les flux détaillés "
        "sont dans le rapport JSON.",
        "",
    ]
    for result in results:
        lines += [f"### {result['scenario']}", "", "| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |",
                  "|---:|---:|---:|---:|---:|---:|"]
        for week in (0, 52, 104, 156):
            point = next(item for item in result["history"] if item["week"] == week)
            values = list(point["colonies"].values())
            lines.append(
                f"| {week} | {sum(x['population'] for x in values) // len(values)} | "
                f"{sum(x['stock'] for x in values) // len(values)} | "
                f"{sum(x['discontent'] for x in values) // len(values)} | "
                f"{sum(x['legitimacy'] for x in values) // len(values)} | "
                f"{sum(x['crime_pressure'] for x in values) // len(values)} |"
            )
        events = ", ".join(
            f"S{event['week']}:{event['type']}" for event in result["events"]
        )
        lines += ["", f"Événements : {events or 'aucun'}.",
                  f"Opportunité : {', '.join(result['opportunities'])}.", ""]
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", default=str(ROOT / "tools/simulations/macro_profile.json"))
    parser.add_argument("--out", default=str(ROOT / "reports/macro-world-results.json"))
    parser.add_argument("--markdown", default=str(ROOT / "docs/rapport-prototype-macroscopique.md"))
    args = parser.parse_args()
    profile = load_profile(Path(args.profile))
    start = time.perf_counter()
    results = [
        Model.from_files(profile, scenario).run()
        for scenario in profile["scenarios"]
    ]
    elapsed = time.perf_counter() - start
    report = {
        "status": "MESURE EXPÉRIMENTALE",
        "profile": args.profile,
        "results": results,
        "cost_seconds": elapsed,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
    Path(args.markdown).write_text(markdown_report(results, elapsed), encoding="utf-8")
    print(f"{len(results)} scénarios, {elapsed:.3f} s, sortie {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
