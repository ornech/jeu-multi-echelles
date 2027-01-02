#!/usr/bin/env python3
"""Plot the kernel's historical and corrected J1 Lot C native XYZ exports."""

import argparse
import csv
from pathlib import Path

import matplotlib.pyplot as plt

COLORS = {"C01": "#61d6c6", "C02": "#71a9ff", "C05": "#f5c15d", "C10": "#f28e5b", "C15": "#d887da"}
PRIMARY = "ceres_ahuna"


def load(path):
    with path.open(newline="", encoding="utf-8") as source:
        return list(csv.DictReader(source))


def chart_style(ax):
    ax.set_facecolor("#0b1720")
    ax.tick_params(colors="#b8cbd5")
    ax.xaxis.label.set_color("#d9e7ed")
    ax.yaxis.label.set_color("#d9e7ed")
    ax.title.set_color("#e8f1f5")
    ax.grid(color="#29404b", alpha=0.7)
    for edge in ax.spines.values():
        edge.set_color("#36505d")


def plot(rows, output):
    primary = [row for row in rows if row["scenario_id"] == PRIMARY]
    specs = [
        ("altitude_m", "Altitude au-dessus de la surface (m)", "altitude.png"),
        ("speed_surface_m_s", "Vitesse relative au sol (m/s)", "vitesse-surface.png"),
        ("acceleration_total_m_s2", "Accélération nette XYZ totale (m/s²)", "acceleration-totale.png"),
        ("acceleration_tangential_m_s2", "Accélération tangentielle D4 (m/s²)", "acceleration-tangentielle.png"),
        ("acceleration_normal_m_s2", "Accélération normale D4 (m/s²)", "acceleration-normale.png"),
        ("jerk_m_s3", "Jerk de l’accélération nette (m/s³)", "jerk.png"),
        ("distance_remaining_m", "Distance restante sur la trajectoire (m)", "distance-restante.png"),
        ("angular_speed_deg_s", "Vitesse angulaire du guidage (°/s)", "vitesse-angulaire.png"),
    ]
    for field, ylabel, name in specs:
        fig, ax = plt.subplots(figsize=(12, 6))
        chart_style(ax)
        for clearance, color in COLORS.items():
            for variant, linestyle in (("historical", "--"), ("corrected", "-")):
                selected = [r for r in primary if r["profile_id"] == clearance and r["variant"] == variant]
                selected.sort(key=lambda r: int(r["elapsed_ms"]))
                if not selected:
                    continue
                ax.plot([int(r["elapsed_ms"]) / 1000 for r in selected], [float(r[field]) for r in selected],
                        color=color, linestyle=linestyle, linewidth=1.6,
                        label=f"{clearance} {variant}")
        ax.set(title=f"Cérès → Ahuna — {ylabel}", xlabel="Temps réel = temps simulé (s)", ylabel=ylabel)
        ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=8, ncol=2)
        fig.tight_layout()
        fig.savefig(output / name, dpi=160, facecolor="#0b1720")
        plt.close(fig)

    fig, ax = plt.subplots(figsize=(12, 6))
    chart_style(ax)
    for clearance, color in COLORS.items():
        for variant, linestyle in (("historical", "--"), ("corrected", "-")):
            selected = [r for r in primary if r["profile_id"] == clearance and r["variant"] == variant]
            selected.sort(key=lambda r: int(r["elapsed_ms"]))
            ax.plot([int(r["elapsed_ms"]) / 1000 for r in selected], [float(r["pitch_local_deg"]) for r in selected],
                    color=color, linestyle=linestyle, label=f"{clearance} {variant} tangage")
            ax.plot([int(r["elapsed_ms"]) / 1000 for r in selected], [float(r["roll_local_deg"]) for r in selected],
                    color=color, linestyle=":" if variant == "corrected" else "-.", alpha=0.8,
                    label=f"{clearance} {variant} roulis")
            ax.plot([int(r["elapsed_ms"]) / 1000 for r in selected], [float(r["heading_local_deg"]) for r in selected],
                    color=color, linestyle="-", alpha=0.4, label=f"{clearance} {variant} cap")
    ax.set(title="Cérès → Ahuna — attitude de guidage dans le repère local", xlabel="Temps réel = temps simulé (s)", ylabel="Angle local (°)")
    ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=7, ncol=3)
    fig.tight_layout()
    fig.savefig(output / "attitude-locale.png", dpi=160, facecolor="#0b1720")
    plt.close(fig)

    fig, ax = plt.subplots(figsize=(12, 4))
    chart_style(ax)
    selected = [r for r in primary if r["profile_id"] == "C15" and r["variant"] == "corrected"]
    selected.sort(key=lambda r: int(r["elapsed_ms"]))
    times = [int(r["elapsed_ms"]) / 1000 for r in selected]
    phases = {"D1_vertical_clearance": 0, "D2_heading_alignment": 1, "D3_departure_acceleration": 2, "D4_xyz_route": 3}
    ax.step(times, [phases.get(r["phase"], -1) for r in selected], where="post", color="#61d6c6", label="phase")
    with (output / "comparison-summary.csv").open(newline="", encoding="utf-8") as source:
        summary = next(
            row for row in csv.DictReader(source)
            if row["scenario_id"] == PRIMARY and row["profile_id"] == "C15" and row["variant"] == "corrected"
        )
    if summary["braking_start_ms"]:
        ax.axvline(
            int(summary["braking_start_ms"]) / 1000,
            color="#f5c15d",
            linestyle="--",
            label="début du freinage terminal planifié",
        )
    ax.set_yticks([0, 1, 2, 3], ["D1 dégagement", "D2 mise en cap", "D3 transition", "D4 transit"])
    ax.set(title="Cérès → Ahuna C15 corrigé — phases et freinage terminal", xlabel="Temps réel = temps simulé (s)", ylabel="Phase")
    ax.legend(facecolor="#13222c", labelcolor="#d9e7ed")
    fig.tight_layout()
    fig.savefig(output / "phases-freinage.png", dpi=160, facecolor="#0b1720")
    plt.close(fig)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", type=Path, required=True)
    args = parser.parse_args()
    plot(load(args.input / "comparison-samples.csv"), args.input)
    print(f"wrote 10 charts under {args.input}")


if __name__ == "__main__":
    main()
