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
    player_deliveries: list[tuple[str, str, int]] = field(default_factory=list)
    shipments: list[tuple[str, str, int]] = field(default_factory=list)
    relation_facts: list[dict] = field(default_factory=list)

    @classmethod
    def from_files(cls, profile: dict, scenario: str) -> "Model":
        with (ROOT / "data/monde-depart/etats.toml").open("rb") as handle:
            world = tomllib.load(handle)
        states = {state["id"]: state for state in world["etat"]}
        with (ROOT / "data/monde-depart/lieux.toml").open("rb") as handle:
            establishments = tomllib.load(handle)["etablissement"]
        with (ROOT / "data/monde-depart/attitudes.toml").open("rb") as handle:
            relation_facts = tomllib.load(handle)["attitude"]
        initial = profile["initial"]
        overrides = profile.get("initial_overrides", {})
        colonies = {}
        for place in establishments:
            population = int(place.get("habitants", 0))
            state_id = place.get("etat", "ceinture")
            state = states.get(state_id, {"id": state_id, "nom": state_id})
            override = {
                **overrides.get(state_id, {}),
                **overrides.get(place["id"], {}),
            }
            stock_weeks = override.get(
                "stock_weeks", profile["initial"]["stock_weeks"]
            )
            capacity_factor = override.get(
                "carrying_capacity_factor_ppm",
                initial["carrying_capacity_factor_ppm"],
            )
            colonies[place["id"]] = Colony(
                key=place["id"],
                name=place["nom"],
                population=population,
                carrying_capacity=scaled(
                    population, capacity_factor
                ),
                stock=population * stock_weeks,
                nominal_capacity=scaled(
                    population,
                    override.get(
                        "nominal_capacity_ppm",
                        profile["nominal_capacity_by_state_ppm"].get(
                            state_id, initial["nominal_capacity_ppm"]
                        ),
                    ),
                ),
                availability=override.get(
                    "availability_ppm", initial["availability_ppm"]
                ),
                discontent=override.get("discontent_ppm", 0),
                cohesion=override.get("cohesion_ppm", initial["cohesion_ppm"]),
                power=state["id"],
                legitimacy=override.get(
                    "legitimacy_ppm", initial["legitimacy_ppm"]
                ),
                crime_pressure=override.get("crime_pressure_ppm", 0),
                intervention_capacity=override.get(
                    "intervention_capacity_ppm",
                    initial["intervention_capacity_ppm"],
                ),
                technology=override.get(
                    "technology_ppm", initial["technology_ppm"]
                ),
            )
        for relation in profile.get("initial_restrictions", []):
            for source in colonies.values():
                if source.power != relation["source"]:
                    continue
                for target in colonies.values():
                    if target.power == relation["target"]:
                        source.restrictions[target.key] = relation["value_ppm"]
        return cls(profile, scenario, colonies, relation_facts=relation_facts)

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
        if observed_week < len(self.history):
            return self.history[observed_week]["colonies"][key][field_name]
        return getattr(self.colonies[key], field_name)

    def event(self, week: int, kind: str, detail: dict) -> None:
        self.events.append({"week": week, "type": kind, **detail})

    def structural_scores(self) -> dict[str, dict[str, int]]:
        """Derive persistent tensions from existing state, without new state."""
        values = list(self.colonies.values())
        mean_discontent = sum(item.discontent for item in values) // max(1, len(values))
        mean_capacity = sum(
            item.nominal_capacity * PPM // max(1, item.population)
            for item in values
        ) // max(1, len(values))
        scores = {}
        for colony in values:
            demand = colony.population
            production = scaled(
                colony.nominal_capacity,
                scaled(colony.availability, colony.technology),
            )
            economic_dependency = clamp(
                max(0, demand - production) * PPM // max(1, demand)
                + max(0, demand * 4 - colony.stock) * PPM // max(1, demand * 4)
            )
            political_rivalry = 0
            capacity_per_person = (
                colony.nominal_capacity * PPM // max(1, colony.population)
            )
            industrial_competition = 0
            technology_dependency = 0
            social_inequality = 0
            demographic_pressure = clamp(
                max(0, colony.population - colony.carrying_capacity)
                * PPM // max(1, colony.carrying_capacity)
                + colony.discontent // 2
            )
            criminality = colony.crime_pressure
            territorial_rivalry = 0
            scores[colony.key] = {
                "economic_dependency": economic_dependency,
                "political_rivalry": political_rivalry,
                "industrial_competition": industrial_competition,
                "technology_dependency": technology_dependency,
                "social_inequality": social_inequality,
                "demographic_pressure": demographic_pressure,
                "criminality": criminality,
                "territorial_rivalry": territorial_rivalry,
            }
        return scores

    def relation_colonies(self, selector: str) -> list[str]:
        if selector.startswith("type:"):
            organization_type = selector.removeprefix("type:")
            if organization_type == "bande_pirate":
                return [
                    key for key, colony in self.colonies.items()
                    if colony.power in {"ceres", "ceinture"}
                ]
            return list(self.colonies)
        if selector == "marines":
            return [
                key for key, colony in self.colonies.items()
                if colony.power != "ceinture"
            ]
        if selector in {"son-etat", "autres-etats"}:
            return list(self.colonies)
        return [
            key for key, colony in self.colonies.items()
            if colony.power == selector
        ]

    def apply_relation_dynamics(self, week: int) -> None:
        """Use initial attitude facts as relation dynamics, not local scores."""
        parameters = self.profile.get("structural", {}).get("relations")
        if not parameters:
            return
        level_probability = {
            "alliance": parameters["cooperation_probability_ppm"],
            "neutralite": parameters["cooperation_probability_ppm"] // 2,
            "mefiance": parameters["negotiation_probability_ppm"],
            "rivalite": parameters["competition_probability_ppm"],
            "hostilite": parameters["escalation_probability_ppm"],
        }
        level_event = {
            "alliance": "relation_cooperation",
            "neutralite": "relation_cooperation",
            "mefiance": "relation_negotiation",
            "rivalite": "relation_competition",
            "hostilite": "relation_escalation",
        }
        for relation in self.relation_facts:
            level = relation["niveau"]
            if level not in level_event or relation["envers"] == "autres-etats":
                continue
            probability = level_probability[level]
            source_keys = self.relation_colonies(relation["de"])
            target_keys = self.relation_colonies(relation["envers"])
            if not source_keys or not target_keys:
                continue
            relation_id = f"{relation['de']}->{relation['envers']}:{level}"
            recent = [
                event for event in self.events
                if event["type"].startswith("relation_")
                and event.get("relation") == relation_id
            ]
            if recent and week - recent[-1]["week"] < parameters["cooldown_weeks"]:
                continue
            if counter_draw(
                self.profile["seed"], self.scenario, week, f"relation:{relation_id}"
            ) >= probability:
                continue
            source_key = source_keys[0]
            target_key = target_keys[0]
            event_type = level_event[level]
            self.event(
                week,
                event_type,
                {
                    "relation": relation_id,
                    "source": relation["de"],
                    "target": relation["envers"],
                    "location": target_key,
                    "level": level,
                },
            )
            if event_type in {"relation_competition", "relation_escalation"}:
                if relation["de"] in self.colonies and relation["envers"] in self.colonies:
                    self.colonies[relation["de"]].restrictions[
                        self.colonies[relation["envers"]].key
                    ] = parameters["restriction_on_competition_ppm"]
                for key in target_keys:
                    self.colonies[key].crime_pressure = clamp(
                        self.colonies[key].crime_pressure
                        + parameters["escalation_response_ppm"]
                    )
            elif event_type == "relation_negotiation":
                for key in target_keys:
                    self.colonies[key].legitimacy = clamp(
                        self.colonies[key].legitimacy
                        + parameters["negotiation_response_ppm"]
                    )
            elif event_type == "relation_cooperation":
                for key in target_keys:
                    self.colonies[key].intervention_capacity = clamp(
                        self.colonies[key].intervention_capacity
                        + parameters["cooperation_response_ppm"]
                    )

    def apply_structural_tensions(self, week: int) -> None:
        """Conditionally manifest derived tensions; no event quota is used."""
        parameters = self.profile.get("structural")
        if not parameters:
            return
        threshold = parameters["activation_threshold_ppm"]
        cooldown = parameters["cooldown_weeks"]
        scores = self.structural_scores()
        for key, tensions in scores.items():
            for tension_type, intensity in tensions.items():
                if intensity < threshold:
                    continue
                recent = [
                    event for event in self.events
                    if event["type"] == "structural_tension_manifested"
                    and event.get("target") == key
                    and event.get("tension") == tension_type
                ]
                if recent and week - recent[-1]["week"] < cooldown:
                    continue
                probability = min(
                    PPM,
                    parameters["base_probability_ppm"]
                    + intensity * parameters["intensity_probability_ppm"] // PPM,
                )
                if counter_draw(
                    self.profile["seed"], self.scenario, week,
                    f"structural:{key}:{tension_type}",
                ) >= probability:
                    continue
                self.event(
                    week,
                    "structural_tension_manifested",
                    {"target": key, "tension": tension_type, "intensity": intensity},
                )
                colony = self.colonies[key]
                if tension_type == "economic_dependency":
                    colony.discontent = clamp(
                        colony.discontent + parameters["economic_response_ppm"]
                    )
                elif tension_type == "industrial_competition":
                    colony.availability = max(
                        0, colony.availability - parameters["industrial_response_ppm"]
                    )
                elif tension_type == "political_rivalry":
                    colony.legitimacy = max(
                        0, colony.legitimacy - parameters["political_response_ppm"]
                    )
                elif tension_type == "criminality":
                    colony.crime_pressure = clamp(
                        colony.crime_pressure + parameters["criminal_response_ppm"]
                    )
                elif tension_type == "territorial_rivalry":
                    colony.discontent = clamp(
                        colony.discontent + parameters["territorial_response_ppm"]
                    )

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
            elif kind == "player_delivery" and target:
                self.player_deliveries.append(
                    (event["source"], target.key, event["value"])
                )
                self.event(
                    week,
                    "player_delivery",
                    {"source": event["source"], "target": target.key},
                )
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
        self.shipments = []
        trade_fraction = self.laws["trade_fraction_ppm"]
        for source in self.colonies.values():
            observed_stock = self.observe(source.key, week, "stock")
            observed_price = self.observe(source.key, week, "price")
            for target in self.colonies.values():
                if source.key == target.key:
                    continue
                restriction = source.restrictions.get(target.key, 0)
                political_factor = (PPM + source.legitimacy) // 2
                security_risk = (
                    self.observe(source.key, week, "crime_pressure")
                    + self.observe(target.key, week, "crime_pressure")
                ) // 2
                restriction = clamp(
                    restriction + (PPM - political_factor) // 2
                )
                if restriction >= PPM:
                    continue
                surplus = max(0, observed_stock - source.population * 4)
                need = max(0, target.population * 4 - self.observe(target.key, week, "stock"))
                amount = min(surplus, need)
                amount = scaled(amount, trade_fraction)
                amount = scaled(amount, PPM - restriction)
                amount = scaled(amount, PPM - security_risk // 2)
                if (
                    amount
                    and security_risk > self.laws["event_threshold_ppm"]
                    and counter_draw(
                        self.profile["seed"], self.scenario, week,
                        f"security:{source.key}:{target.key}",
                    ) < self.laws["security_disruption_probability_ppm"]
                ):
                    amount = 0
                    self.event(
                        week,
                        "security_trade_disruption",
                        {"source": source.key, "target": target.key},
                    )
                if observed_price <= self.observe(target.key, week, "price"):
                    decisions[source.key]["exports"] += amount
                    decisions[target.key]["imports"] += amount
                    self.shipments.append((source.key, target.key, amount))
        for colony in self.colonies.values():
            observed_crime = self.observe(colony.key, week, "crime_pressure")
            observed_discontent = self.observe(colony.key, week, "discontent")
            observed_legitimacy = self.observe(colony.key, week, "legitimacy")
            if max(observed_crime, observed_discontent) > self.laws["event_threshold_ppm"]:
                decisions[colony.key]["intervention"] = scaled(
                    scaled(colony.intervention_capacity, observed_legitimacy),
                    PPM // 2,
                )
        for source, target, amount in self.player_deliveries:
            decisions[source]["exports"] += amount
            decisions[target]["imports"] += amount
            self.shipments.append((source, target, amount))
        self.player_deliveries.clear()
        return decisions

    def physical_step(self, week: int, decisions: dict[str, dict[str, int]]) -> None:
        """Physical relations: no actor knowledge is consulted here."""
        laws = self.laws
        export_total = {key: 0 for key in self.colonies}
        import_total = {key: 0 for key in self.colonies}
        planned_by_source = {key: [] for key in self.colonies}
        for source, target, amount in self.shipments:
            planned_by_source[source].append((target, amount))
        for source_key, planned in planned_by_source.items():
            source = self.colonies[source_key]
            local_production = scaled(
                source.nominal_capacity,
                scaled(source.availability, source.technology),
            )
            export_capacity = max(
                0,
                source.stock
                + local_production
                - scaled(
                    source.population,
                    self.profile["laws"]["per_capita_demand_ppm"],
                ),
            )
            planned_total = sum(amount for _, amount in planned)
            for target_key, amount in planned:
                actual = (
                    amount
                    if planned_total <= export_capacity
                    else amount * export_capacity // max(1, planned_total)
                )
                export_total[source_key] += actual
                import_total[target_key] += actual
        for colony in self.colonies.values():
            opening_stock = colony.stock
            local_production = scaled(
                colony.nominal_capacity, scaled(colony.availability, colony.technology)
            )
            demand = scaled(
                colony.population, self.profile["laws"]["per_capita_demand_ppm"]
            )
            available = opening_stock + local_production + import_total[colony.key]
            effective = min(demand, available)
            actual_exports = export_total[colony.key]
            remaining = available - effective - actual_exports
            losses = min(remaining, scaled(opening_stock, laws["loss_ppm"]))
            colony.stock = remaining - losses
            colony.supply_flow = import_total[colony.key]
            colony.consumption = effective
            self.flows[colony.key] = {
                "local_production": local_production,
                "imports": import_total[colony.key],
                "exports": actual_exports,
                "consumption_effective": effective,
                "losses": losses,
                "unserved_demand": demand - effective,
                "unfulfilled_exports": export_total[colony.key] - actual_exports,
                "opening_stock": opening_stock,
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
            annual_adjustment = laws["annual_population_adjustment_ppm"]
            population_delta = (
                (capacity_target - colony.population) * annual_adjustment // PPM
                - colony.discontent * annual_adjustment // PPM
            ) // self.profile["demographic_periods_per_year"]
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
            self.apply_structural_tensions(week)
            self.apply_relation_dynamics(week)
            decisions = self.decision_step(week)
            self.physical_step(week, decisions)
            self.record(week)
            self.significant_events(week)
        result = {
            "scenario": self.scenario,
            "weeks": self.profile["weeks"],
            "history": self.history,
            "events": self.events,
        }
        result["opportunities"] = opportunities_for(result)
        return result

    def significant_events(self, week: int) -> None:
        current = self.history[-1]["colonies"]
        previous = self.history[-2]["colonies"]
        threshold = self.laws["event_threshold_ppm"]
        for key, state in current.items():
            old = previous[key]
            checks = {
                "food_shortage": (
                    state["consumption"] < state["population"] * 9 // 10,
                    old["consumption"] < old["population"] * 9 // 10,
                ),
                "legitimacy_crisis": (
                    state["legitimacy"] < PPM // 3,
                    old["legitimacy"] < PPM // 3,
                ),
                "criminal_pressure_high": (
                    state["crime_pressure"] > threshold,
                    old["crime_pressure"] > threshold,
                ),
                "social_recovery": (
                    state["discontent"] < threshold // 2
                    and old["discontent"] >= threshold // 2,
                    False,
                ),
            }
            for kind, (active, was_active) in checks.items():
                if active and not was_active and (
                    counter_draw(
                        self.profile["seed"], self.scenario, week, f"event:{kind}:{key}"
                    )
                    < self.laws["conditional_event_probability_ppm"]
                ):
                    self.event(week, kind, {"target": key})


def load_profile(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def opportunities_for_state(states: dict, events: list[dict]) -> list[str]:
    """Derive opportunities from state, never from a scenario name."""
    event_types = {event["type"] for event in events}
    final = states.values()
    minimum_stock = min(state["stock"] for state in final)
    minimum_coverage = min(
        state["stock"] * PPM // max(1, state["population"])
        for state in final
    )
    minimum_availability = min(state["availability"] for state in final)
    minimum_legitimacy = min(state["legitimacy"] for state in final)
    maximum_discontent = max(state["discontent"] for state in final)
    maximum_crime = max(state["crime_pressure"] for state in final)
    threshold = PPM * 2 // 3
    opportunities = []
    if "food_shortage" in event_types or minimum_coverage < 4:
        opportunities.append("livrer une implantation avant l'épuisement du stock")
    if "industrial_failure" in event_types or minimum_availability < PPM // 2:
        opportunities.append("réparer, remplacer ou protéger une capacité industrielle")
    if "trade_embargo" in event_types:
        opportunities.append("négocier une restriction ou ouvrir une route commerciale")
    if (
        "security_trade_disruption" in event_types
        or "player_security_action" in event_types
        or maximum_crime > threshold
    ):
        opportunities.append("escorter un flux ou fournir une information de sécurité")
    if (
        "legitimacy_crisis" in event_types
        or minimum_legitimacy < PPM // 3
        or maximum_discontent > threshold
    ):
        opportunities.append("soutenir, contester ou négocier avec le pouvoir")
    if "social_recovery" in event_types:
        opportunities.append("consolider la récupération avant une nouvelle perturbation")
    structural_types = {
        event.get("tension") for event in events
        if event["type"] == "structural_tension_manifested"
    }
    if "economic_dependency" in structural_types:
        opportunities.append("sécuriser une dépendance d'approvisionnement")
    if "industrial_competition" in structural_types:
        opportunities.append("réparer, remplacer ou protéger une capacité industrielle")
    if "political_rivalry" in structural_types:
        opportunities.append("soutenir, contester ou négocier avec le pouvoir")
    if "criminality" in structural_types:
        opportunities.append("escorter un flux ou fournir une information de sécurité")
    if "territorial_rivalry" in structural_types:
        opportunities.append("négocier une restriction ou ouvrir une route commerciale")
    if "relation_competition" in event_types:
        opportunities.append("négocier une restriction ou ouvrir une route commerciale")
    if "relation_negotiation" in event_types:
        opportunities.append("soutenir, contester ou négocier avec le pouvoir")
    if "relation_escalation" in event_types:
        opportunities.append("escorter un flux ou fournir une information de sécurité")
    if "relation_cooperation" in event_types:
        opportunities.append("sécuriser une dépendance d'approvisionnement")
    return opportunities or ["observer les écarts locaux et préparer une décision"]


def opportunities_for(result: dict) -> list[str]:
    return opportunities_for_state(
        result["history"][-1]["colonies"],
        [
            event for event in result["events"]
            if event["week"] == result["weeks"]
        ],
    )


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
