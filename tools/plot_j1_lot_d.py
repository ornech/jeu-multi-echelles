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
    "lot_d_bis_2_5": "#e85873",
    "lot_d_bis_5": "#d985e8",
    "lot_d_bis_10": "#88d36b",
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
    parser.add_argument(
        "--initial-lot-d",
        type=Path,
        default=Path("artifacts/j1-lot-d-kinematics"),
        help="existing initial Lot D summary/samples used as a comparison baseline",
    )
    parser.add_argument("--clearance", default="C15")
    args = parser.parse_args()
    output = args.input
    rows = load_csv(output / "lot-d-bis-samples.csv")
    summary = load_csv(output / "lot-d-bis-summary.csv")
    initial_summary_path = args.initial_lot_d / "lot-d-summary.csv"
    initial_samples_path = args.initial_lot_d / "lot-d-samples.csv"
    if initial_summary_path.is_file():
        summary.extend(
            row for row in load_csv(initial_summary_path)
            if row["variant"].startswith("lot_d_")
        )
    if initial_samples_path.is_file():
        rows.extend(
            row for row in load_csv(initial_samples_path)
            if row["scenario_id"] == PRIMARY and row["profile_id"] == args.clearance
            and row["variant"].startswith("lot_d_")
        )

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

    # Phase bars are available for the kernel-calculated Lot C and Lot D bis rows.
    phase_rows = [
        row for row in summary
        if row["scenario_id"] == PRIMARY and row["profile_id"] == args.clearance
        and row["variant"] in ("lot_c", "lot_d_bis_2_5", "lot_d_bis_5", "lot_d_bis_10")
        and row.get("d1_lift_duration_s", "")
    ]
    phase_rows.sort(key=lambda row: row["variant"])
    if phase_rows:
        fig, ax = plt.subplots(figsize=(12, 5))
        style(ax)
        phase_names = (
            ("d1_lift_duration_s", "D1 dégagement"),
            ("d2_alignment_duration_s", "D2 orientation"),
            ("d3_transition_duration_s", "D3 transition"),
            ("d4_transit_approach_duration_s", "D4 trajet"),
        )
        bottoms = [0.0] * len(phase_rows)
        x = list(range(len(phase_rows)))
        for field, label in phase_names:
            values = [float(row[field]) for row in phase_rows]
            ax.bar(x, values, bottom=bottoms, label=label)
            bottoms = [bottom + value for bottom, value in zip(bottoms, values)]
        ax.set_xticks(x, [row["variant"] for row in phase_rows], rotation=20, ha="right")
        ax.set(title=f"Cérès → Ahuna {args.clearance} — durée par phase", ylabel="Temps réel = simulé (s)")
        ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=8)
        fig.tight_layout()
        fig.savefig(output / "duree-par-phase.png", dpi=160, facecolor="#0b1720")
        plt.close(fig)

    limiter_rows = [
        row for row in rows
        if row["scenario_id"] == PRIMARY and row["profile_id"] == args.clearance
        and row["variant"].startswith("lot_d_bis_") and row["phase"] == "D4_xyz_route"
    ]
    if limiter_rows:
        fig, ax = plt.subplots(figsize=(13, 5))
        style(ax)
        limiter_y = {
            "propulsion": 0,
            "curvature": 1,
            "jerk": 2,
            "terminal_braking": 3,
            "terminal_conditions": 4,
        }
        for variant in ("lot_d_bis_2_5", "lot_d_bis_5", "lot_d_bis_10"):
            selected = sorted(
                (row for row in limiter_rows if row["variant"] == variant),
                key=lambda row: int(row["elapsed_ms"]),
            )
            points = [row for row in selected if row["speed_constraint"] in limiter_y]
            if points:
                ax.scatter(
                    [int(row["elapsed_ms"]) / 1000 for row in points],
                    [limiter_y[row["speed_constraint"]] for row in points],
                    s=8,
                    color=COLORS[variant],
                    label=variant,
                )
        ax.set_yticks(list(limiter_y.values()), list(limiter_y.keys()))
        ax.set(title=f"Cérès → Ahuna {args.clearance} — limiteur actif (échantillons)", xlabel="Temps réel = simulé (s)")
        ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=8)
        fig.tight_layout()
        fig.savefig(output / "limiteur-actif.png", dpi=160, facecolor="#0b1720")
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

    results = json.loads((output / "lot-d-bis-results.json").read_text(encoding="utf-8"))
    variant_order = (
        "historical", "lot_c", "lot_d_2_5", "lot_d_5", "lot_d_10",
        "lot_d_bis_2_5", "lot_d_bis_5", "lot_d_bis_10",
    )
    variant_names = {
        "historical": "Historique",
        "lot_c": "Lot C",
        "lot_d_2_5": "Lot D initial · 2,5 m/s³",
        "lot_d_5": "Lot D initial · 5 m/s³",
        "lot_d_10": "Lot D initial · 10 m/s³",
        "lot_d_bis_2_5": "Lot D bis · 2,5 m/s³",
        "lot_d_bis_5": "Lot D bis · 5 m/s³",
        "lot_d_bis_10": "Lot D bis · 10 m/s³",
    }
    lines = [
        "# J1 Lot D bis — planificateur cinématique D4",
        "",
        "Mesures calculées par le noyau Rust. Les 25 couples scénario/contour sont comparés entre historique, Lot C, Lot D initial et Lot D bis aux jerks 2,5, 5 et 10 m/s³.",
        "Les maxima D4 de position, vitesse, accélération et jerk sont validés au pas interne de 10 ms pour les profils Lot D; les CSV de courbes restent échantillonnés selon `--sample-step-ms`.",
        "",
        f"- Scénarios : {results['scenario_count']}",
        f"- Configurations acceptées : {len(accepted)}",
        f"- Configurations refusées par le noyau ou les bornes : {len(rejected)}",
        f"- Cadence CSV : {results['sample_step_ms']} ms",
        f"- Temps : ×{results['time_factor']}",
        "- Référence temporelle : ×1.",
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
    lot_d = [row for row in accepted if row["variant"].startswith("lot_d_bis_")]
    reference = next(
        row for row in summary
        if row["scenario_id"] == PRIMARY and row["profile_id"] == "C15"
        and row["variant"] == "lot_d_bis_10" and row["status"] == "accepted"
    )
    rejected_by_scenario = {}
    for row in rejected:
        rejected_by_scenario[row["scenario_id"]] = rejected_by_scenario.get(row["scenario_id"], 0) + 1
    lines += [
        "",
        "Les médianes portent uniquement sur les configurations acceptées. Aucune configuration refusée n’est remplacée.",
        f"Sur les routes Lot D bis acceptées, les maxima mesurés sont : accélération nette D4 {max(float(row['max_d4_acceleration_m_s2']) for row in lot_d):.3f} m/s², tangentielle {max(float(row['max_d4_tangential_acceleration_m_s2']) for row in lot_d):.3f} m/s², normale {max(float(row['max_d4_normal_acceleration_m_s2']) for row in lot_d):.3f} m/s² et jerk {max(float(row['max_d4_jerk_m_s3']) for row in lot_d):.3f} m/s³.",
        f"Cérès → Ahuna C15, jerk demandé 10 m/s³ : {float(reference['duration_real_s']):.3f} s, vitesse max {float(reference['max_surface_speed_m_s']):.3f} m/s, accélération tangentielle max {float(reference['max_d4_tangential_acceleration_m_s2']):.3f} m/s², accélération D4 totale max {float(reference['max_d4_acceleration_m_s2']):.3f} m/s², jerk vectoriel max {float(reference['max_d4_jerk_m_s3']):.3f} m/s³, freinage terminal {float(reference['braking_duration_s']):.3f} s. Cible <600 s : {'atteinte' if float(reference['duration_real_s']) < 600 else 'non atteinte'}.",
        "Le planificateur D bis autorise l’accélération tangentielle jusqu’à la capacité physique totale et borne localement la vitesse par la courbure. Il n’applique pas de plafond global de vitesse. Le jerk tangent est ajusté uniquement sur les segments dont le jerk vectoriel mesuré dépasse la limite ; les autres segments conservent le jerk demandé. Les valeurs effectives par jambe sont enregistrées dans le JSON et le CSV de synthèse.",
        "Le freinage vers l’installation terminale est propagé en amont depuis la contrainte d’amarrage. Les autres limitations sont l’enveloppe locale de courbure, le jerk vectoriel et la capacité physique de poussée. Les échantillons conservent la contrainte active. Les temps d’exposition du graphique sont estimés à la cadence CSV et non issus des durées exactes internes.",
        "Les refus `travel_bad_acceleration` restent des refus du noyau. Son API ne distingue pas encore si l’échec vient du budget vectoriel d’accélération, d’un raccordement, du contour, de l’état terminal ou du jerk ; aucune cause plus précise n’est inventée dans ce rapport.",
        "",
        "## Refus",
        "",
    ]
    if rejected:
        lines.extend(f"- {scenario}: {count} configuration(s) refusée(s)." for scenario, count in sorted(rejected_by_scenario.items()))
        lines.append("")
        lines.extend(f"- {row['scenario_id']} {row['profile_id']} {row['variant']}: {row.get('error_code', 'borne physique')}." for row in rejected)
    else:
        lines.append("Aucun.")
    lines += [
        "",
        "## Fichiers",
        "",
        "- `lot-d-bis-summary.csv`: indicateurs pour toutes les variantes et configurations.",
        "- `lot-d-bis-samples.csv`: échantillons physiques du noyau, incluant la contrainte active, quaternion et vecteurs angulaires.",
        "- `lot-d-bis-results.json`: métadonnées et mesures complètes.",
        "- `sweep-25-configurations.png`: durée, jerk et vitesse sur les 25 couples scénario/contour.",
        "- `duree-par-phase.png`: comparaison des durées D1 à D4 à Cérès → Ahuna.",
        "- `limiteur-actif.png`: limiteur déclaré par les échantillons D4; cadence identique aux CSV.",
        "- Les autres PNG superposent historique, Lot C et les profils Lot D pour Cérès → Ahuna, dont vitesses, altitudes, accélérations et attitude de guidage.",
        "",
        "Le planificateur utilise l'enveloppe locale de courbure et de jerk ainsi que la propagation avant/arrière des contraintes de freinage. Il n'applique ni facteur global de vitesse ni plafond permanent de vitesse. Le jerk tangent est réglé segment par segment à partir du maximum vectoriel observé au pas de 10 ms. Le freinage est anticipé vers les contraintes identifiées, dont l'amarrage terminal. Les temps d'exposition du limiteur sont estimés à la cadence des échantillons CSV (`sample-step-ms`), non calculés à partir des durées internes des phases.",
    ]
    (output / "README.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote comparative charts and README under {output}")


if __name__ == "__main__":
    main()
