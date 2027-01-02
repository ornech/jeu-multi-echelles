#!/usr/bin/env python3
"""Plot the read-only J1 lot B native XYZ contour sweep CSV exports."""

import argparse
import csv
from pathlib import Path

import matplotlib.pyplot as plt


PROFILES = [(1, "C01"), (2, "C02"), (5, "C05"), (10, "C10"), (15, "C15")]
COLORS = {1: "#3dd6c6", 2: "#6aa8ff", 5: "#f4c15d", 10: "#f28e5b", 15: "#dc79bd"}
PRIMARY = "ceres_ahuna"


def rows(path):
    with path.open(newline="", encoding="utf-8") as source:
        return list(csv.DictReader(source))


def save(fig, output, name):
    fig.tight_layout()
    fig.savefig(output / name, dpi=160, facecolor="#0b1720")
    plt.close(fig)


def style(ax):
    ax.set_facecolor("#0b1720")
    ax.tick_params(colors="#b8cbd5")
    ax.xaxis.label.set_color("#d9e7ed")
    ax.yaxis.label.set_color("#d9e7ed")
    ax.title.set_color("#e8f1f5")
    for edge in ax.spines.values():
        edge.set_color("#36505d")
    ax.grid(color="#29404b", alpha=0.7)


def plot_sweep_summaries(summaries, output):
    for column, ylabel, name, scale in [
        ("duration_real_s", "Durée réelle = simulée (s)", "duree-par-degagement.png", 1),
        ("length_m", "Longueur (km)", "longueur-par-degagement.png", 0.001),
    ]:
        fig, ax = plt.subplots(figsize=(11, 6))
        style(ax)
        scenarios = sorted({row["scenario_id"] for row in summaries})
        for scenario in scenarios:
            selected = [row for row in summaries if row["scenario_id"] == scenario]
            selected.sort(key=lambda row: int(row["clearance_percent"]))
            ax.plot(
                [int(row["clearance_percent"]) for row in selected],
                [float(row[column]) * scale for row in selected],
                marker="o",
                label=scenario.replace("_", " → "),
            )
        ax.set(title="J1 Lot B — comparaison des cinq dégagements", xlabel="Dégagement demandé (%)", ylabel=ylabel)
        ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=8)
        save(fig, output, name)


def plot_primary_samples(samples, output):
    primary = [row for row in samples if row["scenario_id"] == PRIMARY]
    for column, ylabel, name, transform in [
        ("altitude_m", "Altitude (m)", "ceres-ahuna-altitude.png", lambda x: float(x) / 1000),
        ("ground_vx_m_s", "Vitesse relative au sol (m/s)", "ceres-ahuna-vitesse-xyz.png", float),
        ("accel_x_m_s2", "Accélération totale (m/s²)", "ceres-ahuna-acceleration-xyz.png", float),
        ("euler_pitch_deg", "Tangage Euler (°)", "ceres-ahuna-attitude-euler.png", float),
        ("angular_vx_deg_s", "Vitesse angulaire X (°/s)", "ceres-ahuna-vitesse-angulaire.png", float),
    ]:
        fig, ax = plt.subplots(figsize=(11, 6))
        style(ax)
        for clearance, profile in PROFILES:
            selected = [row for row in primary if row["profile_id"] == profile]
            selected.sort(key=lambda row: int(row["elapsed_ms"]))
            if column == "ground_vx_m_s":
                values = [
                    sum(float(row[f"ground_v{axis}_m_s"]) ** 2 for axis in "xyz") ** 0.5
                    for row in selected
                ]
                label = "vitesse relative au sol"
            elif column == "accel_x_m_s2":
                values = [
                    sum(float(row[f"accel_{axis}_m_s2"]) ** 2 for axis in "xyz") ** 0.5
                    for row in selected
                ]
                label = "accélération totale"
            elif column == "euler_pitch_deg":
                values = [transform(row[column]) for row in selected]
                ax.plot([int(row["elapsed_ms"]) / 1000 for row in selected], values, color=COLORS[clearance], label=f"Tangage {profile}")
                ax.plot([int(row["elapsed_ms"]) / 1000 for row in selected], [float(row["euler_roll_deg"]) for row in selected], color=COLORS[clearance], linestyle="--", label=f"Roulis {profile}")
                ax.plot([int(row["elapsed_ms"]) / 1000 for row in selected], [float(row["euler_yaw_deg"]) for row in selected], color=COLORS[clearance], linestyle=":", label=f"Lacet {profile}")
                continue
            elif column == "angular_vx_deg_s":
                values = [sum(float(row[f"angular_v{axis}_deg_s"]) ** 2 for axis in "xyz") ** 0.5 for row in selected]
                label = "vitesse angulaire totale"
            else:
                values = [transform(row[column]) for row in selected]
                label = ylabel
            ax.plot([int(row["elapsed_ms"]) / 1000 for row in selected], values, color=COLORS[clearance], label=f"{profile} — {label}")
        ax.set(title=f"Cérès → Ahuna — {ylabel}", xlabel="Temps réel = simulé depuis le départ (s)", ylabel=ylabel)
        ax.legend(facecolor="#13222c", labelcolor="#d9e7ed", fontsize=8)
        save(fig, output, name)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    summaries = rows(args.input / "clearance-summary.csv")
    samples = rows(args.input / "clearance-samples.csv")
    plot_sweep_summaries(summaries, args.output)
    plot_primary_samples(samples, args.output)
    print(f"wrote 7 charts under {args.output}")


if __name__ == "__main__":
    main()
