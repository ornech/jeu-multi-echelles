#!/usr/bin/env python3
"""Experimental campaign for the independent 17-variable macro model."""

from __future__ import annotations

import argparse
import csv
import json
import math
import statistics
import sys
from copy import deepcopy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))

from macro_world import (  # noqa: E402
    Model,
    load_profile,
    opportunities_for_state as macro_world_opportunities_for_state,
)


CRISIS_EVENT_TYPES = {
    "food_shortage",
    "legitimacy_crisis",
    "criminal_pressure_high",
}
OPPORTUNITY_DOMAINS = {
    "livrer": "transport",
    "dépendance d'approvisionnement": "commerce",
    "restriction": "commerce",
    "route commerciale": "commerce",
    "réparer": "industrie",
    "escorter": "sécurité",
    "soutenir": "politique",
    "récupération": "société",
}
KNOWN_DOMAINS = (
    "commerce",
    "transport",
    "industrie",
    "maintenance",
    "sécurité",
    "piraterie",
    "politique",
    "diplomatie",
    "migration",
    "recherche et technologie",
)
EVENT_DIMENSIONS = {
    "food_shortage": ("économie", "société"),
    "industrial_availability_changed": ("industrie",),
    "industrial_failure": ("industrie",),
    "trade_embargo": ("diplomatie", "économie"),
    "crime_wave": ("sécurité",),
    "criminal_pressure_high": ("sécurité",),
    "security_trade_disruption": ("sécurité", "commerce"),
    "legitimacy_crisis": ("politique",),
    "player_delivery": ("économie", "transport"),
    "player_security_action": ("sécurité",),
    "social_recovery": ("société",),
    "relation_cooperation": ("diplomatie", "économie"),
    "relation_negotiation": ("diplomatie", "politique"),
    "relation_competition": ("diplomatie", "économie"),
    "relation_escalation": ("diplomatie", "sécurité"),
}
STRUCTURAL_TENSION_DIMENSIONS = {
    "economic_dependency": ("économie",),
    "political_rivalry": ("politique",),
    "industrial_competition": ("industrie",),
    "technology_dependency": ("technologie",),
    "social_inequality": ("société",),
    "demographic_pressure": ("démographie",),
    "criminality": ("sécurité",),
    "territorial_rivalry": ("diplomatie", "sécurité"),
}
STRUCTURAL_TENSION_TYPES = tuple(STRUCTURAL_TENSION_DIMENSIONS)


def mean(values: list[int]) -> int:
    return round(statistics.fmean(values)) if values else 0


def sampled_points(result: dict, horizon_years: int, periods_per_year: int) -> list[dict]:
    wanted = {year * periods_per_year for year in range(horizon_years + 1)}
    return [
        point for point in result["history"]
        if point["week"] in wanted
    ]


def crisis_episodes(result: dict, profile: dict) -> list[dict]:
    threshold = profile["sampling"]["crisis_threshold_ppm"]
    service_threshold = profile["sampling"]["food_service_threshold_ppm"]
    points = result["history"][1:]
    keys = points[0]["colonies"]
    episodes = []
    for key in keys:
        active = False
        start = 0
        values = []
        for point in points + [None]:
            state = None if point is None else point["colonies"][key]
            is_crisis = bool(
                state
                and (
                    state["discontent"] >= threshold
                    or state["legitimacy"] < 333333
                    or state["crime_pressure"] >= threshold
                    or state["consumption"] * 1_000_000
                    < state["population"] * service_threshold
                )
            )
            if is_crisis and not active:
                active = True
                start = point["week"]
                values = []
            if is_crisis:
                values.append(state)
            if active and not is_crisis:
                episodes.append({
                    "target": key,
                    "start_week": start,
                    "end_week": point["week"] - 1 if point else points[-1]["week"],
                    "duration_weeks": (point["week"] - start) if point else (points[-1]["week"] - start + 1),
                    "intensity": max(
                        max(item["discontent"] for item in values),
                        max(item["crime_pressure"] for item in values),
                        max(max(333333 - item["legitimacy"], 0) for item in values),
                    ),
                })
                active = False
    return episodes


def opportunity_domains(opportunities: list[str]) -> list[str]:
    domains = set()
    for opportunity in opportunities:
        for phrase, domain in OPPORTUNITY_DOMAINS.items():
            if phrase in opportunity:
                domains.add(domain)
    return sorted(domains)


def gameplay_situations(result: dict) -> list[dict]:
    """Turn actual manifestations into situated, constrained opportunities."""
    situations = []
    state_by_week = {
        point["week"]: point["colonies"] for point in result["history"]
    }
    templates = {
        "food_shortage": (
            "approvisionnement alimentaire insuffisant",
            "rétablir un flux de marchandises",
            ["livrer", "acheter", "rationner"],
            ["stock disponible", "route sûre", "restrictions commerciales"],
            ["stock", "prix", "mécontentement", "population"],
        ),
        "industrial_failure": (
            "capacité industrielle indisponible",
            "remettre l'installation en service",
            ["réparer", "acheminer des pièces", "détourner une capacité"],
            ["pièces", "technologie compatible", "sécurité du site"],
            ["production", "stock", "emploi", "prix"],
        ),
        "industrial_availability_changed": (
            "disponibilité industrielle dégradée",
            "maintenir l'approvisionnement malgré la baisse de capacité",
            ["réparer", "organiser un flux de remplacement", "stocker"],
            ["capacité de transport", "pièces", "délai"],
            ["production", "stock", "mécontentement"],
        ),
        "trade_embargo": (
            "restriction commerciale entre deux pouvoirs",
            "obtenir une licence ou une route de contournement",
            ["négocier", "contourner", "faire appliquer"],
            ["juridiction", "surveillance", "risque de saisie"],
            ["flux", "prix", "attitude", "sécurité"],
        ),
        "crime_wave": (
            "pression criminelle localisée",
            "protéger les personnes et les flux",
            ["escorter", "enquêter", "intervenir"],
            ["capacité d'intervention", "information", "attribution"],
            ["flux", "sécurité", "attitude", "légitimité"],
        ),
        "legitimacy_crisis": (
            "crise de légitimité du pouvoir",
            "obtenir une décision reconnue ou contester le pouvoir",
            ["soutenir", "négocier", "contester"],
            ["reconnaissance", "cohésion", "répression possible"],
            ["légitimité", "cohésion", "restrictions"],
        ),
        "structural_tension_manifested": (
            "tension structurelle devenue manifeste",
            "réduire la dépendance sans supprimer sa cause",
            ["ravitailler", "réparer", "négocier", "protéger"],
            ["cause persistante", "information", "moyens disponibles"],
            ["état de la tension", "stocks", "prix", "légitimité"],
        ),
        "relation_cooperation": (
            "coopération entre organisations",
            "maintenir un accord utile aux deux parties",
            ["proposer un échange", "protéger le canal", "tenir l'engagement"],
            ["confiance", "capacité disponible", "information"],
            ["flux", "intervention", "attitude"],
        ),
        "relation_negotiation": (
            "négociation entre organisations",
            "obtenir un arrangement vérifiable",
            ["négocier", "offrir une garantie", "faire constater"],
            ["mandat", "délai", "rapport de force"],
            ["restriction", "légitimité", "attitude"],
        ),
        "relation_competition": (
            "rivalité entre organisations",
            "préserver l'accès ou modifier le rapport de force",
            ["concurrencer", "négocier", "soutenir un allié"],
            ["restriction", "capacité industrielle", "information"],
            ["prix", "flux", "attitude"],
        ),
        "relation_escalation": (
            "escalade entre organisations",
            "éviter l'extension de la confrontation",
            ["désamorcer", "escorter", "imposer une restriction"],
            ["capacité d'intervention", "attribution", "délai"],
            ["sécurité", "commerce", "légitimité"],
        ),
    }
    for event in result["events"]:
        if event["type"] not in templates:
            continue
        states = state_by_week.get(event["week"])
        target = event.get("location") or event.get("target")
        if not states or target not in states:
            continue
        state = states[target]
        title, objective, actions, constraints, consequences = templates[event["type"]]
        situations.append({
            "week": event["week"],
            "type": event["type"],
            "tension": event.get("tension"),
            "location": target,
            "organization": state["power"],
            "title": title,
            "objective": objective,
            "actions": actions,
            "constraints": constraints,
            "potential_consequences": consequences,
        })
    return situations


def summarize(
    result: dict,
    configuration: str,
    scenario: str,
    seed: int,
    horizon_years: int,
    experiment_profile: dict,
) -> tuple[dict, list[dict], list[dict]]:
    periods = experiment_profile["sampling"]["periods_per_year"]
    points = sampled_points(result, horizon_years, periods)
    final = points[-1]["colonies"]
    final_values = list(final.values())
    episodes = crisis_episodes(result, experiment_profile)
    recovery_events = [
        event for event in result["events"] if event["type"] == "social_recovery"
    ]
    dimensions = set()
    for event in result["events"]:
        dimensions.update(EVENT_DIMENSIONS.get(event["type"], ()))
        if event["type"] == "structural_tension_manifested":
            dimensions.update(
                STRUCTURAL_TENSION_DIMENSIONS.get(event["tension"], ())
            )
    historical_opportunities = set()
    active_weeks = []
    for point in result["history"][1:]:
        current_opportunities = macro_world_opportunities_for_state(
            point["colonies"],
            [
                event for event in result["events"]
                if event["week"] == point["week"]
            ],
        )
        historical_opportunities.update(current_opportunities)
        if current_opportunities == [
            "observer les écarts locaux et préparer une décision"
        ]:
            historical_opportunities.discard(
                "observer les écarts locaux et préparer une décision"
            )
        active_weeks.append(
            not current_opportunities == ["observer les écarts locaux et préparer une décision"]
        )
    longest_gap = 0
    gap = 0
    for active in active_weeks:
        gap = 0 if active else gap + 1
        longest_gap = max(longest_gap, gap)
    active_opportunities = result["opportunities"]
    situations = gameplay_situations(result)
    signatures = {
        (
            state["stock"] // 1000,
            state["discontent"] // 1000,
            state["legitimacy"] // 1000,
            state["crime_pressure"] // 1000,
        )
        for state in final_values
    }
    discontent_values = [state["discontent"] for state in final_values]
    stock_values = [state["stock"] for state in final_values]
    summary = {
        "configuration": configuration,
        "scenario": scenario,
        "seed": seed,
        "horizon_years": horizon_years,
        "implantations": len(final_values),
        "crisis_count": len(episodes),
        "crisis_duration_weeks": sum(item["duration_weeks"] for item in episodes),
        "crisis_max_intensity": max(
            (item["intensity"] for item in episodes), default=0
        ),
        "crisis_targets": len({item["target"] for item in episodes}),
        "recovery_event_count": len(recovery_events),
        "recovered_crisis_count": sum(
            item["end_week"] < result["weeks"] for item in episodes
        ),
        "propagated_dimensions": sorted(dimensions),
        "propagated_dimension_count": len(dimensions),
        "structural_tensions_manifested": sorted(
            {
                event["tension"]
                for event in result["events"]
                if event["type"] == "structural_tension_manifested"
            }
        ),
        "final_degraded_implantations": sum(
            state["discontent"] >= experiment_profile["sampling"]["crisis_threshold_ppm"]
            for state in final_values
        ),
        "final_stock_mean": mean(stock_values),
        "final_discontent_mean": mean(discontent_values),
        "final_discontent_spread": max(discontent_values) - min(discontent_values),
        "trajectory_signature_count": len(signatures),
        "event_count": len(result["events"]),
        "event_frequency_per_year": len(result["events"]) / max(1, horizon_years),
        "crisis_frequency_per_year": len(episodes) / max(1, horizon_years),
        "average_crisis_duration_weeks": (
            sum(item["duration_weeks"] for item in episodes) / len(episodes)
            if episodes else 0
        ),
        "opportunity_domains": opportunity_domains(sorted(historical_opportunities)),
        "active_opportunity_domains": opportunity_domains(active_opportunities),
        "opportunity_active_weeks": sum(active_weeks),
        "longest_opportunity_gap_weeks": longest_gap,
        "historical_opportunities": sorted(historical_opportunities),
        "active_opportunities": active_opportunities,
        "situation_count": len(situations),
        "situations": situations,
    }
    trajectory_rows = []
    for point in points:
        for key, state in point["colonies"].items():
            trajectory_rows.append({
                "configuration": configuration,
                "scenario": scenario,
                "seed": seed,
                "horizon_years": horizon_years,
                "year": point["week"] // periods,
                "implantation": key,
                "population": state["population"],
                "stock": state["stock"],
                "price": state["price"],
                "availability": state["availability"],
                "discontent": state["discontent"],
                "cohesion": state["cohesion"],
                "legitimacy": state["legitimacy"],
                "crime_pressure": state["crime_pressure"],
                "intervention_capacity": state["intervention_capacity"],
                "technology": state["technology"],
            })
    event_rows = [
        {
            "configuration": configuration,
            "scenario": scenario,
            "seed": seed,
            "horizon_years": horizon_years,
            **event,
        }
        for event in result["events"]
    ]
    return summary, trajectory_rows, event_rows


def run_campaign(experiment_profile: dict, base_profile: dict) -> tuple[list[dict], list[dict], list[dict]]:
    summaries = []
    trajectories = []
    events = []
    for configuration, scenarios in experiment_profile["configurations"].items():
        if isinstance(scenarios, dict):
            configuration_spec = scenarios
            scenarios = configuration_spec["scenarios"]
            initial_overrides = configuration_spec.get("initial_overrides", {})
            initial_restrictions = configuration_spec.get(
                "initial_restrictions", []
            )
        else:
            configuration_spec = {}
            initial_overrides = {}
            initial_restrictions = []
        for scenario in scenarios:
            for seed in experiment_profile["seeds"]:
                for horizon_years in experiment_profile["horizons_years"]:
                    profile = deepcopy(base_profile)
                    profile["seed"] = seed
                    profile["weeks"] = horizon_years * experiment_profile["sampling"]["periods_per_year"]
                    profile["initial_overrides"] = initial_overrides
                    profile["initial_restrictions"] = initial_restrictions
                    if (
                        configuration == "tensions_structurelles"
                        or configuration_spec.get("structural", False)
                    ):
                        profile["structural"] = experiment_profile["structural"]
                    result = Model.from_files(profile, scenario).run()
                    summary, trajectory_rows, event_rows = summarize(
                        result,
                        configuration,
                        scenario,
                        seed,
                        horizon_years,
                        experiment_profile,
                    )
                    summaries.append(summary)
                    trajectories.extend(trajectory_rows)
                    events.extend(event_rows)
    return summaries, trajectories, events


def write_csv(path: Path, rows: list[dict]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    if not rows:
        path.write_text("", encoding="utf-8")
        return
    fields = sorted({key for row in rows for key in row})
    with path.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)


def svg_graph(path: Path, series: dict[str, list[tuple[float, float]]], title: str, y_label: str) -> None:
    width, height = 1000, 500
    margin = 60
    all_values = [value for points in series.values() for _, value in points]
    maximum = max(all_values, default=1) or 1
    maximum *= 1.05
    all_x = [x for points in series.values() for x, _ in points]
    max_x = max(all_x, default=1) or 1
    colors = ["#2455a4", "#b44b35", "#3b7d4a", "#8a5ba8", "#bd7a22"]
    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        f'<rect width="100%" height="100%" fill="white"/>',
        f'<text x="{margin}" y="28" font-family="sans-serif" font-size="18">{title}</text>',
        f'<text x="12" y="{height // 2}" transform="rotate(-90 12 {height // 2})" font-family="sans-serif" font-size="12">{y_label}</text>',
        f'<line x1="{margin}" y1="{height-margin}" x2="{width-20}" y2="{height-margin}" stroke="#333"/>',
        f'<line x1="{margin}" y1="45" x2="{margin}" y2="{height-margin}" stroke="#333"/>',
    ]
    for index, (name, points) in enumerate(series.items()):
        color = colors[index % len(colors)]
        coords = []
        for x, value in points:
            px = margin + (width - margin - 30) * x / max_x
            py = height - margin - (height - margin - 55) * value / maximum
            coords.append(f"{px:.1f},{py:.1f}")
        lines.append(f'<polyline points="{" ".join(coords)}" fill="none" stroke="{color}" stroke-width="2"/>')
        lx = width - 260
        ly = 55 + index * 22
        lines.append(f'<line x1="{lx}" y1="{ly}" x2="{lx+20}" y2="{ly}" stroke="{color}" stroke-width="3"/>')
        lines.append(f'<text x="{lx+26}" y="{ly+4}" font-family="sans-serif" font-size="12">{name}</text>')
    lines.append("</svg>")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines), encoding="utf-8")


def build_report(summaries: list[dict], experiment_profile: dict) -> str:
    trajectory_path = experiment_profile["outputs"]["trajectories"]
    event_path = experiment_profile["outputs"]["events"]
    trajectory_graph = Path(
        experiment_profile["outputs"]["trajectory_graph"]
    ).relative_to("docs")
    diversity_graph = Path(
        experiment_profile["outputs"]["diversity_graph"]
    ).relative_to("docs")
    lines = [
        "# Rapport d'expérimentation macroscopique",
        "",
        "Campagne expérimentale du modèle à 17 variables. Les coefficients restent",
        "des paramètres d'essai ; aucune conclusion de réalisme économique n'est tirée.",
        "",
        f"- configurations : {len(experiment_profile['configurations'])}",
        f"- graines : {len(experiment_profile['seeds'])}",
        f"- horizons : {', '.join(str(item) + ' ans' for item in experiment_profile['horizons_years'])}",
        f"- implantations : {summaries[0]['implantations'] if summaries else 0}",
        "",
        "Les tensions structurelles sont des lectures dérivées des états existants "
        "(stocks, capacités, disponibilité, légitimité, mécontentement, population, "
        "criminalité et restrictions). Elles ne sont pas ajoutées comme jauges. "
        "Une manifestation conditionnelle est tirée seulement si une tension "
        "dépasse son seuil ; elle peut modifier un état existant et la cause "
        "structurelle reste présente. Les crises sont évaluées à partir de la "
        "semaine 1 : l'état initial non évalué est exclu.",
        "",
        "## Domaines effectivement produits",
        "",
    ]
    domains = set(domain for summary in summaries for domain in summary["opportunity_domains"])
    for domain in KNOWN_DOMAINS:
        lines.append(f"- **{domain}** : {'produit' if domain in domains else 'aucune situation produite'}.")
    manifested_tensions = {
        tension
        for item in summaries
        for tension in item["structural_tensions_manifested"]
    }
    lines += [
        "",
        "## Tensions structurelles effectivement manifestées",
        "",
    ]
    for tension in STRUCTURAL_TENSION_TYPES:
        lines.append(
            f"- **{tension}** : "
            f"{'manifestée' if tension in manifested_tensions else 'aucune manifestation'}."
        )
    lines += [
        "",
        "## Agrégats par configuration et horizon",
        "",
        "| Configuration | Horizon | crises/an | durée moyenne (semaines) | récupérations | dimensions | implantations dégradées | signatures finales moyennes | dispersion sociale | semaines actives | plus longue période vide | domaines |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|",
    ]
    for configuration in experiment_profile["configurations"]:
        for horizon in experiment_profile["horizons_years"]:
            group = [
                item for item in summaries
                if item["configuration"] == configuration
                and item["horizon_years"] == horizon
            ]
            lines.append(
                f"| {configuration} | {horizon} | "
                f"{statistics.fmean(item['crisis_frequency_per_year'] for item in group):.1f} | "
                f"{statistics.fmean(item['average_crisis_duration_weeks'] for item in group):.1f} | "
                f"{statistics.fmean(item['recovered_crisis_count'] for item in group):.1f} | "
                f"{statistics.fmean(item['propagated_dimension_count'] for item in group):.1f} | "
                f"{statistics.fmean(item['final_degraded_implantations'] for item in group):.1f} | "
                f"{statistics.fmean(item['trajectory_signature_count'] for item in group):.1f} | "
                f"{statistics.fmean(item['final_discontent_spread'] for item in group):.0f} | "
                f"{statistics.fmean(item['opportunity_active_weeks'] for item in group):.1f} | "
                f"{statistics.fmean(item['longest_opportunity_gap_weeks'] for item in group):.1f} | "
                f"{', '.join(sorted({domain for item in group for domain in item['opportunity_domains']})) or 'aucun'} |"
            )
    lines += [
        "",
        "## Influence mesurée des interventions",
        "",
        "Comparaison à graine et horizon identiques avec le scénario perturbé correspondant :",
        "",
    ]
    comparisons = (
        ("player_economic_intervention", "food_shortage", "livraison économique"),
        ("player_security_intervention", "crime_wave", "intervention sécuritaire"),
        ("recovery", "food_shortage", "livraison de récupération"),
    )
    for intervention, disturbed, label in comparisons:
        available = {
            (item["scenario"], item["horizon_years"], item["seed"])
            for item in summaries
        }
        for horizon in experiment_profile["horizons_years"]:
            if not all(
                (scenario, horizon, seed) in available
                for scenario in (intervention, disturbed)
                for seed in experiment_profile["seeds"]
            ):
                continue
            deltas = []
            for seed in experiment_profile["seeds"]:
                left = next(
                    item for item in summaries
                    if item["scenario"] == intervention
                    and item["horizon_years"] == horizon
                    and item["seed"] == seed
                )
                right = next(
                    item for item in summaries
                    if item["scenario"] == disturbed
                    and item["horizon_years"] == horizon
                    and item["seed"] == seed
                )
                deltas.append((
                    left["final_discontent_mean"] - right["final_discontent_mean"],
                    left["crisis_duration_weeks"] - right["crisis_duration_weeks"],
                ))
            lines.append(
                f"- **{label}, {horizon} ans** : écart moyen de mécontentement "
                f"`{statistics.fmean(item[0] for item in deltas):.0f}` et de durée "
                f"de crise `{statistics.fmean(item[1] for item in deltas):.1f}` semaines "
                f"(valeur négative = amélioration)."
            )
    lines += [
        "",
        "## Situations concrètes observées",
        "",
    ]
    by_intensity = sorted(summaries, key=lambda item: item["crisis_max_intensity"], reverse=True)
    for item in by_intensity[:5]:
        lines.append(
            f"- À l'horizon **{item['horizon_years']} ans**, dans "
            f"`{item['configuration']}/{item['scenario']}` avec la graine "
            f"`{item['seed']}`, {item['crisis_count']} crises couvrent "
            f"{item['crisis_targets']} implantations ; intensité maximale "
            f"`{item['crisis_max_intensity']}`. Opportunités : "
            f"{', '.join(item['historical_opportunities'])}."
        )
    situations = [
        situation
        for item in summaries
        for situation in item["situations"]
    ]
    lines += [
        "",
        "## Situations exploitables effectivement générées",
        "",
        "Une opportunité générique n'est retenue ici que si une manifestation "
        "lui donne un lieu, un pouvoir concerné, un objectif, des actions, des "
        "contraintes et des conséquences possibles.",
        "",
    ]
    seen = set()
    shown = 0
    for situation in situations:
        identity = (
            situation["type"],
            situation["location"],
            situation.get("tension"),
        )
        if identity in seen:
            continue
        seen.add(identity)
        lines.append(
            f"- **S{ situation['week']} — {situation['title']}** à "
            f"`{situation['location']}`, organisation concernée "
            f"`{situation['organization']}` : objectif — {situation['objective']} ; "
            f"actions — {', '.join(situation['actions'])} ; contraintes — "
            f"{', '.join(situation['constraints'])} ; conséquences — "
            f"{', '.join(situation['potential_consequences'])}."
        )
        shown += 1
        if shown >= 12:
            break
    if not situations:
        lines.append("- Aucune situation exploitable n'a été générée.")
    lines += [
        "",
        f"Les trajectoires annuelles complètes sont dans `{trajectory_path}`, "
        f"les événements dans `{event_path}`. Les graphiques sont insérés "
        "ci-dessous.",
        "",
        f"![Trajectoires moyennes]({trajectory_graph})",
        "",
        f"![Diversité des implantations]({diversity_graph})",
        "",
        "## Limites observées",
        "",
        "Les domaines maintenance, piraterie, diplomatie, migration et recherche "
        "et technologie ne produisent aucune opportunité autonome dans cette "
        "expérience. Ils restent donc hors démonstration ludique actuelle.",
    ]
    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", default=str(ROOT / "tools/simulations/macro_experiment_profile.json"))
    parser.add_argument("--base-profile", default=str(ROOT / "tools/simulations/macro_profile.json"))
    args = parser.parse_args()
    experiment_profile = load_profile(Path(args.profile))
    base_profile = load_profile(Path(args.base_profile))
    summaries, trajectories, events = run_campaign(experiment_profile, base_profile)
    outputs = experiment_profile["outputs"]
    summary_path = ROOT / outputs["summary"]
    summary_path.parent.mkdir(parents=True, exist_ok=True)
    summary_path.write_text(json.dumps(summaries, ensure_ascii=False, indent=2), encoding="utf-8")
    write_csv(ROOT / outputs["trajectories"], trajectories)
    write_csv(ROOT / outputs["events"], events)
    trajectory_series = {}
    diversity_series = {}
    for configuration in experiment_profile["configurations"]:
        points = []
        diversity = []
        for horizon in experiment_profile["horizons_years"]:
            group = [
                item for item in summaries
                if item["configuration"] == configuration
                and item["horizon_years"] == horizon
            ]
            points.append((horizon, statistics.fmean(item["final_discontent_mean"] for item in group)))
            diversity.append((horizon, statistics.fmean(item["trajectory_signature_count"] for item in group)))
        trajectory_series[configuration] = points
        diversity_series[configuration] = diversity
    svg_graph(
        ROOT / outputs["trajectory_graph"],
        trajectory_series,
        "Mécontentement moyen final selon l'horizon",
        "niveau (ppm)",
    )
    svg_graph(
        ROOT / outputs["diversity_graph"],
        diversity_series,
        "Diversité des signatures d'implantations",
        "nombre de signatures",
    )
    (ROOT / outputs["report"]).write_text(
        build_report(summaries, experiment_profile), encoding="utf-8"
    )
    print(f"{len(summaries)} campagnes, {len(trajectories)} trajectoires annuelles")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
