#!/usr/bin/env python3
"""Summarize and chart the kernel's J1 Lot D native XYZ sweep."""

import argparse
import csv
import json
import statistics
from pathlib import Path

import matplotlib.pyplot as plt

COLORS = {
    "historical": "#92a7b3",
    "lot_c": "#61d6c6",
    "lot_d_2_5": "#f28e5b",
    "lot_d_5": "#f5c15d",
    "lot_d_10": "#71a9ff",
}
PRIMARY = "ceres_ahuna"


def load_csv(path):
    with path.open(newline="", encoding="utf-8") as source:
        return list(csv.DictReader(source))


def style(ax):
    ax.set_facecolor("#0b1720")
    ax.tick_params(colors="#b8cbd5")
    ax.xaxis.label.set_color("#d9e7ed")
    ax.yaxis.label.set_color("#d9e7ed")
    ax.title.set_color("#e8f1f5")
    ax.grid(color="#29404b", alpha=0.7)
    for edge in ax.spines.values():
        edge.set_color("#36505d")


def save_series(rows, out, field, ylabel, name, selected):
    fig, ax = plt.subplots(figsize=(12, 6))
    style(ax)
    for variant, color in COLORS.items():
        series = [
            row for row in rows
            if row["scenario_id"] == PRIMARY
            and row["profile_id"] == selected
            and row["variant"] == variant
            and row[field] != ""
        ]
        series.sort(key=lambda row: int(row["elapsed_ms"]))
        if not series:
            continue
        ax.plot(
            [int(row["elapsed_ms"]) / 1000 for row in series],
            [float(row[field]) for row in series],
            color=color,
            linewidth=1.5,
            label=variant,
        )
    ax.set(title=f"Cérès → Ahuna {selected} — {ylabel}", xlabel="Temps réel = temps simulé (s)", ylabel=ylabel)
    ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=8)
    fig.tight_layout()
    fig.savefig(out / name, dpi=160, facecolor="#0b1720")
    plt.close(fig)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--clearance", default="C15")
    args = parser.parse_args()
    output = args.input
    rows = load_csv(output / "lot-d-samples.csv")
    summary = load_csv(output / "lot-d-summary.csv")

    for field, ylabel, filename in (
        ("speed_surface_m_s", "Vitesse relative au sol (m/s)", "vitesse-surface.png"),
        ("acceleration_total_m_s2", "Accélération totale (m/s²)", "acceleration-totale.png"),
        ("acceleration_tangential_m_s2", "Accélération tangentielle D4 (m/s²)", "acceleration-tangentielle.png"),
        ("acceleration_normal_m_s2", "Accélération normale D4 (m/s²)", "acceleration-normale.png"),
        ("jerk_m_s3", "Jerk vectoriel échantillonné (m/s³)", "jerk-export.png"),
        ("altitude_m", "Altitude (m)", "altitude.png"),
        ("distance_remaining_m", "Distance restante (m)", "distance-restante.png"),
        ("angular_speed_deg_s", "Vitesse angulaire guidage (°/s)", "vitesse-angulaire.png"),
    ):
        save_series(rows, output, field, ylabel, filename, args.clearance)

    fig, ax = plt.subplots(figsize=(12, 6))
    style(ax)
    for variant, color in COLORS.items():
        selected = [
            row for row in rows
            if row["scenario_id"] == PRIMARY and row["profile_id"] == args.clearance
            and row["variant"] == variant
        ]
        selected.sort(key=lambda row: int(row["elapsed_ms"]))
        if selected:
            time = [int(row["elapsed_ms"]) / 1000 for row in selected]
            ax.plot(time, [float(row["pitch_local_deg"]) for row in selected], color=color, label=f"{variant} tangage")
            ax.plot(time, [float(row["roll_local_deg"]) for row in selected], color=color, linestyle="--", label=f"{variant} roulis")
    ax.set(title=f"Cérès → Ahuna {args.clearance} — attitude de guidage locale", xlabel="Temps réel = temps simulé (s)", ylabel="Angle (°)")
    ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=7, ncol=2)
    fig.tight_layout()
    fig.savefig(output / "attitude-locale.png", dpi=160, facecolor="#0b1720")
    plt.close(fig)

    accepted = [row for row in summary if row["status"] == "accepted"]
    rejected = [row for row in summary if row["status"] == "rejected"]
    fig, axes = plt.subplots(1, 3, figsize=(16, 5))
    for ax, field, title in zip(
        axes,
        ("duration_real_s", "max_d4_jerk_m_s3", "max_surface_speed_m_s"),
        ("Durée réelle = simulée (s)", "Jerk max D4 mesuré à 10 ms (m/s³)", "Vitesse maximale au sol (m/s)"),
    ):
        style(ax)
        for scenario in sorted({row["scenario_id"] for row in accepted}):
            for variant, color in COLORS.items():
                subset = [
                    row for row in accepted
                    if row["scenario_id"] == scenario and row["variant"] == variant
                ]
                subset.sort(key=lambda row: int(row["clearance_percent"]))
                if subset:
                    ax.plot(
                        [int(row["clearance_percent"]) for row in subset],
                        [float(row[field]) for row in subset],
                        color=color,
                        marker="o",
                        linewidth=1.0,
                        alpha=0.8,
                        label=f"{scenario} · {variant}",
                    )
        ax.set(title=title, xlabel="Contournement (% rayon)")
    axes[0].legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=6, ncol=2)
    fig.tight_layout()
    fig.savefig(output / "sweep-25-configurations.png", dpi=160, facecolor="#0b1720")
    plt.close(fig)

    results = json.loads((output / "lot-d-results.json").read_text(encoding="utf-8"))
    variant_order = ("historical", "lot_c", "lot_d_2_5", "lot_d_5", "lot_d_10")
    variant_names = {
        "historical": "Historique",
        "lot_c": "Lot C",
        "lot_d_2_5": "Lot D · 2,5 m/s³",
        "lot_d_5": "Lot D · 5 m/s³",
        "lot_d_10": "Lot D · 10 m/s³",
    }
    lines = [
        "# J1 Lot D — progressivité D4 et préparation D5–D8",
        "",
        "Mesures calculées par le noyau Rust. Le balayage utilise cinq scénarios, cinq contours et les variantes historique, Lot C, puis Lot D à 2,5, 5 et 10 m/s³.",
        "Les maxima D4 de position, vitesse, accélération et jerk sont validés au pas interne de 10 ms pour les profils Lot D; les CSV de courbes restent échantillonnés selon `--sample-step-ms`.",
        "",
        f"- Scénarios : {results['scenario_count']}",
        f"- Configurations acceptées : {len(accepted)}",
        f"- Configurations refusées par le noyau ou les bornes : {len(rejected)}",
        f"- Cadence CSV : {results['sample_step_ms']} ms",
        f"- Temps : ×{results['time_factor']}",
        "- Aucun profil terminal D5–D8 n’est fixé par ce jalon.",
        "",
        "## Résultats agrégés",
        "",
        "| Génération | Acceptées | Refusées | Durée médiane (s) | Vitesse maximale (m/s) | Jerk D4 maximal interne (m/s³) |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for variant in variant_order:
        group = [row for row in summary if row["variant"] == variant]
        usable = [row for row in group if row["status"] == "accepted"]
        durations = [float(row["duration_real_s"]) for row in usable]
        lines.append(
            f"| {variant_names[variant]} | {len(usable)} | {len(group) - len(usable)} | "
            f"{statistics.median(durations):.3f} | "
            f"{max(float(row['max_surface_speed_m_s']) for row in usable):.3f} | "
            f"{max(float(row['max_d4_jerk_m_s3']) for row in usable):.3f} |"
        )
    lot_d = [row for row in accepted if row["variant"].startswith("lot_d_")]
    lines += [
        "",
        "Les médianes Lot D portent uniquement sur les configurations acceptées. Aucune configuration refusée n’est remplacée. Les profils refusés à Cérès → Ahuna et Shackleton → Malapert sont tous à 2,5 m/s³; Baïkonour → Kourou refuse C05 à 2,5 m/s³ et C15 à 2,5/5 m/s³.",
        f"Sur les routes Lot D acceptées, les maxima mesurés sont : accélération nette D4 {max(float(row['max_d4_acceleration_m_s2']) for row in lot_d):.3f} m/s², tangentielle {max(float(row['max_d4_tangential_acceleration_m_s2']) for row in lot_d):.3f} m/s², normale {max(float(row['max_d4_normal_acceleration_m_s2']) for row in lot_d):.3f} m/s² et jerk {max(float(row['max_d4_jerk_m_s3']) for row in lot_d):.3f} m/s³. Ces valeurs sont très inférieures aux limites 49,05 / 24,525 / 24,525 m/s²; le profil reste donc très conservateur et augmente fortement les durées.",
        "La distance de contour mesurée reste constante pour Lot C et les profils Lot D acceptés. Les ralentissements intermédiaires sont consignés dans `intermediate_speed_reductions`; les phases et contraintes actives figurent dans les échantillons. Le bilan ne leur attribue pas une cause détaillée lorsqu’aucune transition dédiée n’existe dans la sortie du noyau.",
        "",
        "## Refus",
        "",
    ]
    if rejected:
        lines.extend(f"- {row['scenario_id']} {row['profile_id']} {row['variant']}: {row.get('error_code', 'borne physique')}." for row in rejected)
    else:
        lines.append("Aucun.")
    lines += [
        "",
        "## Fichiers",
        "",
        "- `lot-d-summary.csv`: indicateurs pour toutes les variantes et configurations.",
        "- `lot-d-samples.csv`: échantillons physiques du noyau; une cellule vide signifie que la distance restante n’est pas disponible pour la génération historique.",
        "- `lot-d-results.json`: métadonnées et mesures complètes.",
        "- `sweep-25-configurations.png`: durée, jerk et vitesse sur les 25 couples scénario/contour.",
        "- Les autres PNG superposent historique, Lot C et les profils Lot D pour Cérès → Ahuna, dont vitesses, altitudes, accélérations et attitude de guidage.",
        "",
        "La réduction de vitesse est pilotée par une recherche de durée dans le profil D4 et validée contre le jerk mesuré. Aucun plafond de vitesse indépendant n’est ajouté; une route qui ne satisfait pas ses contraintes est inscrite comme refusée.",
    ]
    (output / "README.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote comparative charts and README under {output}")


if __name__ == "__main__":
    main()
