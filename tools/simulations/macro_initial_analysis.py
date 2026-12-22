#!/usr/bin/env python3
"""Describe contradictions already present in the starting-world data."""

from __future__ import annotations

import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:
    import tomli as tomllib

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))

from macro_world import Model, load_profile  # noqa: E402


def read_toml(path: str) -> dict:
    with (ROOT / path).open("rb") as handle:
        return tomllib.load(handle)


def read_json(path: str) -> dict:
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def unproduced_needs() -> list[dict]:
    """Goods the inhabitants of a place consume and that it does not produce."""
    places = read_json("data/monde-depart/cartographie-economique-t0.json")["implantations"]
    figures = read_json("data/monde-depart/economie-quantification-t0.json")
    demands = figures["demandes_par_habitant_et_par_periode"]
    needs = []
    for place in places:
        goods = place["marchandises"]
        for good in goods["consommation_locale"]:
            consumption = demands[good] * place["population"]
            if good in goods["production_locale"] or consumption == 0:
                continue
            needs.append({
                "establishment": place["id"],
                "good": figures["identifiant_catalogue_par_code"][good],
                "production": 0,
                "consumption": consumption,
                "deficit": consumption,
            })
    return needs


def initial_snapshot(profile: dict) -> dict:
    model = Model.from_files(profile, "baseline")
    scores = model.structural_scores()
    places = {
        key: {
            "power": state.power,
            "population": state.population,
            "capacity": state.carrying_capacity,
            "stock": state.stock,
            "nominal_capacity": state.nominal_capacity,
            "availability": state.availability,
            "technology": state.technology,
            "scores": scores[key],
        }
        for key, state in model.colonies.items()
    }
    return places


def build_analysis(profile: dict) -> dict:
    places_data = read_toml("data/monde-depart/lieux.toml")["etablissement"]
    states_data = read_toml("data/monde-depart/etats.toml")["etat"]
    population_by_state = Counter()
    establishments_by_state = Counter()
    for place in places_data:
        state = place.get("etat", "ceinture")
        population_by_state[state] += int(place.get("habitants", 0))
        establishments_by_state[state] += 1
    states = {
        state["id"]: {
            "name": state["nom"],
            "declared_population": state["habitants"],
            "establishments_population": population_by_state[state["id"]],
            "establishments": establishments_by_state[state["id"]],
        }
        for state in states_data
    }

    organizations = read_toml("data/monde-depart/peuplement.toml")["type"]
    organization_summary = [
        {
            "id": item["id"],
            "family": item["famille"],
            "count": item["nombre"],
            "members_each": item["membres"],
            "ships": item.get("vaisseaux_total", 0),
        }
        for item in organizations
    ]

    attitudes = read_toml("data/monde-depart/attitudes.toml")["attitude"]
    attitude_counts = Counter(item["niveau"] for item in attitudes)
    rivalry_pairs = [
        (item["de"], item["envers"], item["niveau"])
        for item in attitudes
        if item["niveau"] in {"rivalite", "hostilite", "conflit_ouvert"}
    ]
    market_contradictions = unproduced_needs()

    snapshot = initial_snapshot(profile)
    tension_summary = {}
    for tension in next(iter(snapshot.values()))["scores"]:
        ranked = sorted(
            (
                (item["scores"][tension], key)
                for key, item in snapshot.items()
            ),
            reverse=True,
        )
        values = [value for value, _ in ranked]
        tension_summary[tension] = {
            "maximum_ppm": max(values),
            "mean_ppm": round(sum(values) / len(values)),
            "locations_above_350000": [
                {"location": key, "intensity_ppm": value}
                for value, key in ranked
                if value >= 350000
            ],
        }

    return {
        "establishments_count": len(places_data),
        "population_total_in_establishments": sum(population_by_state.values()),
        "states": states,
        "organizations": organization_summary,
        "attitude_counts": dict(attitude_counts),
        "rivalry_pairs": rivalry_pairs,
        "market_deficits": market_contradictions,
        "tensions": tension_summary,
        "places": snapshot,
    }


def markdown_report(analysis: dict) -> str:
    lines = [
        "# Analyse des contradictions du monde initial",
        "",
        "Analyse descriptive des données du monde de départ. Les intensités "
        "macroscopiques sont des lectures expérimentales des variables existantes, "
        "pas de nouvelles variables de monde.",
        "",
        f"- implantations analysées : **{analysis['establishments_count']}**",
        f"- population déclarée dans les implantations : **{analysis['population_total_in_establishments']}**",
        "",
        "## Répartition géographique",
        "",
        "| État | Implantations | Population des implantations | Population déclarée de l'État | Écart |",
        "|---|---:|---:|---:|---:|",
    ]
    for state, data in analysis["states"].items():
        difference = data["declared_population"] - data["establishments_population"]
        lines.append(
            f"| {state} | {data['establishments']} | "
            f"{data['establishments_population']} | {data['declared_population']} | "
            f"{difference} |"
        )
    outside_state = analysis["population_total_in_establishments"] - sum(
        data["establishments_population"] for data in analysis["states"].values()
    )
    lines += [
        "",
        f"Les implantations hors État représentent **{outside_state}** habitants "
        "dans la ceinture. Ce rattachement politique incomplet est conservé "
        "comme tension de départ ; il n'est pas corrigé par le prototype.",
        "",
        "## Organisations et moyens relationnels",
        "",
        "| Type | Famille | Nombre | Membres par organisation | Vaisseaux |",
        "|---|---|---:|---:|---:|",
    ]
    for organization in analysis["organizations"]:
        lines.append(
            f"| {organization['id']} | {organization['family']} | "
            f"{organization['count']} | {organization['members_each']} | "
            f"{organization['ships']} |"
        )
    lines += [
        "",
        "Les organisations criminelles, pirates, industrielles, scientifiques, "
        "syndicales et militaires sont donc présentes dans les données initiales. "
        "Le prototype n'en fait pas encore des propriétaires ou acteurs distincts "
        "dans les lois macroscopiques : leurs effets sont seulement représentés "
        "par les états d'implantation.",
        "",
        "## Tensions initiales dérivées",
        "",
        "| Tension | Intensité maximale | Intensité moyenne | Implantations au-dessus du seuil |",
        "|---|---:|---:|---:|",
    ]
    labels = {
        "economic_dependency": "dépendance économique",
        "political_rivalry": "rivalité politique",
        "industrial_competition": "concurrence industrielle",
        "technology_dependency": "dépendance technologique",
        "social_inequality": "inégalité sociale",
        "demographic_pressure": "pression démographique",
        "criminality": "criminalité",
        "territorial_rivalry": "rivalité territoriale",
    }
    for key, label in labels.items():
        data = analysis["tensions"][key]
        lines.append(
            f"| {label} | {data['maximum_ppm']} | {data['mean_ppm']} | "
            f"{', '.join(item['location'] for item in data['locations_above_350000']) or 'aucune'} |"
        )
    lines += [
        "",
        "### Interprétation",
        "",
        "- L'hétérogénéité industrielle est directement visible dans les capacités "
        "nominales différentes par État, mais aucune relation de concurrence "
        "industrielle n'est présente dans les données relationnelles de départ.",
        "- La dépendance économique apparaît dans les implantations dont la "
        "production disponible ne couvre pas la demande ou le stock de sécurité.",
        "- La pression démographique initiale reste faible tant que la population "
        "reste sous la capacité d'accueil.",
        "- La dépendance technologique et l'inégalité sociale ne sont pas "
        "différenciées par les données initiales du prototype.",
        "- La criminalité, les rivalités politiques et territoriales existent dans "
        "les données relationnelles, mais ne sont pas toutes projetées dans les "
        "états macroscopiques initiaux.",
        "",
        "## Contradictions relationnelles déjà présentes",
        "",
        f"- attitudes initiales par niveau : `{dict(analysis['attitude_counts'])}` ;",
        f"- rivalités ou hostilités explicites : `{analysis['rivalry_pairs']}` ;",
        "- les 30 bandes pirates et 16 syndicats criminels du catalogue "
        "organisationnel existent, mais la pression criminelle macroscopique "
        "commence à zéro ;",
        "- les relations d'attitude de Tycho, Serenitatis, Tharsis, Hellas et "
        "Cérès ne sont pas encore reliées à une restriction ou à une capacité "
        "d'intervention dans le prototype.",
        "",
        "## Dépendances économiques explicites",
        "",
        "| Implantation | Bien | Production | Consommation | Déficit |",
        "|---|---|---:|---:|---:|",
    ]
    for item in analysis["market_deficits"]:
        lines.append(
            f"| {item['establishment']} | {item['good']} | {item['production']} | "
            f"{item['consumption']} | {item['deficit']} |"
        )
    lines += [
        "",
        "Le monde initial décrit donc déjà des situations de ravitaillement, "
        "de concurrence industrielle, de rivalité politique et de sécurité. "
        "Leur absence dans certaines trajectoires provient principalement du "
        "pont causal manquant entre les données relationnelles et les états "
        "macroscopiques, plutôt que d'un seuil à abaisser.",
        "",
        "## Configurations contrastées",
        "",
        "Le profil `macro_initial_conditions_profile.json` compare la référence "
        "à trois configurations compatibles avec les contradictions observées : "
        "rivalités politiques et sécurité, dépendance économique et industrielle, "
        "inégalités/démographie/technologie. Les lois restent inchangées ; seuls "
        "les états initiaux existants et les relations de restriction sont "
        "contrastés.",
        "",
        "Les situations exploitables sont produites seulement lorsqu'une "
        "manifestation fournit effectivement un lieu, une organisation, un "
        "objectif, des actions, des contraintes et des conséquences. Aucun quota "
        "de crise ou de mission n'est appliqué.",
    ]
    return "\n".join(lines) + "\n"


def main() -> int:
    profile = load_profile(ROOT / "tools/simulations/macro_profile.json")
    analysis = build_analysis(profile)
    output = ROOT / "docs/rapport-analyse-monde-initial.md"
    output.write_text(markdown_report(analysis), encoding="utf-8")
    (ROOT / "reports/macro-initial-analysis.json").write_text(
        json.dumps(analysis, ensure_ascii=False, indent=2),
        encoding="utf-8",
    )
    print(f"{analysis['establishments_count']} implantations analysées")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
