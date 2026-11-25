# ILLUSTRATIVE SCRIPT, NOT PROJECT DATA.
# All parameters below (station organisation, activity rates, fact sizes) were
# invented by Claude and are NOT sourced. The figures it prints are orders of
# magnitude only; they must be redone with real data (measurement M13c).
# Requires the Python library `zstandard` (pip install zstandard).
# Run: python3 tools/simulations/station_illustrative.py --calibrated
"""Illustrative simulation: one world day of a 1,000-person station, stored three ways.

All activity parameters are INVENTED for illustration (not project data).
Facts are canonical JSON (sorted keys, no spaces), chained by SHA-256 like the project's FactLog.
"""
import hashlib
import json
import random

import zstandard

import sys
CALIBRATED = "--calibrated" in sys.argv
rng = random.Random(42)
TICKS = 24  # one tick = one world hour
K = 24  # world/real time ratio: one world day = one real hour

# --- Station organisation (invented) -------------------------------------------------------
SERVICES = {"mine": 300, "docks": 150, "usines": 250, "commerce": 100, "entretien": 120, "administration": 80}
people = []  # (person_id, service, team)
pid = 100000
for service, size in SERVICES.items():
    for i in range(size):
        people.append((pid, service, f"{service}-{i // 10:02d}"))
        pid += 1
assert len(people) == 1000
VENDORS = [200000 + i for i in range(10)]


def canon(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


class Log:
    def __init__(self):
        self.prev = "0" * 64
        self.seq = 0
        self.facts = []  # (tick, bytes)

    def add(self, tick, ftype, body):
        fact = {"v": 1, "region": 1, "tick": tick, "seq": self.seq, "type": ftype, "prev": self.prev, "body": body}
        if CALIBRATED:  # envelope fields so a simple fact weighs about what the G1 bench measured (~490 B on disk)
            fact.update({"id": "%064x" % rng.getrandbits(256), "cause": "%064x" % rng.getrandbits(256),
                         "by": "%064x" % rng.getrandbits(256), "wt": 1_700_000_000_000 + tick * 3_600_000})
        raw = canon(fact)
        self.prev = hashlib.sha256(raw).hexdigest()
        self.seq += 1
        self.facts.append((tick, raw))


# --- Events of the day (invented frequencies) ----------------------------------------------
wages = {p: rng.randint(80, 160) for p, _, _ in people}
purchases = []  # (tick, buyer, vendor, amount)
for p, _, _ in people:
    for _ in range(3):
        purchases.append((rng.randrange(TICKS), p, rng.choice(VENDORS), rng.randint(1, 40)))
manifests = []  # (tick, ship, [(good, qty)])
for s in range(30):
    manifests.append((rng.randrange(TICKS), 300000 + s, [(rng.randrange(50), rng.randint(1, 500)) for _ in range(8)]))
cycles = []  # (tick, line, inputs, output)
for c in range(60):
    cycles.append((rng.randrange(TICKS), 400000 + c % 10, [(rng.randrange(50), rng.randint(1, 100)) for _ in range(4)],
                   (rng.randrange(50), rng.randint(1, 100))))


def simple_events(log):
    """Events that are single facts in every scenario."""
    for s in range(30):  # docks: arrival + departure
        log.add(rng.randrange(TICKS), "vessel.arrival.occurred", {"vessel": 300000 + s, "dock": 7})
        log.add(rng.randrange(TICKS), "vessel.departure.occurred", {"vessel": 300000 + s, "dock": 7})
    for i in range(9):  # mine extraction batches
        log.add(i * 8 % TICKS, "mine.batch.extracted", {"site": 500000 + i % 3, "ore": rng.randint(100, 900)})
    for i in range(80):  # haul trips (departure + arrival)
        log.add(rng.randrange(TICKS), "haul.trip.step", {"hauler": 510000 + i % 10, "load": rng.randint(10, 90)})
    for i in range(45):  # 15 breakdowns x (failure, repair started, repair done)
        log.add(rng.randrange(TICKS), "equipment.state.changed", {"equipment": 600000 + i // 3, "state": i % 3})
    for i in range(50):  # population events (hiring, leaving...)
        log.add(rng.randrange(TICKS), "person.status.changed", {"person": 100000 + rng.randrange(1000), "status": "x"})
    for i in range(1000):  # player intents turned into facts
        log.add(rng.randrange(TICKS), "player.action.done", {"character": 700000 + i % 20, "action": rng.randrange(30)})


def flat():
    log = Log()
    for p, _, _ in people:
        log.add(8, "money.transfer.done", {"from": 900000, "to": p, "amount": wages[p]})
    for t, b, v, a in purchases:
        log.add(t, "market.purchase.done", {"buyer": b, "vendor": v, "amount": a})
    for t, ship, lines in manifests:
        for g, q in lines:
            log.add(t, "cargo.line.transferred", {"ship": ship, "good": g, "qty": q})
    for t, line, ins, (og, oq) in cycles:
        for g, q in ins:
            log.add(t, "factory.input.consumed", {"line": line, "good": g, "qty": q})
        log.add(t, "factory.output.produced", {"line": line, "good": og, "qty": oq})
    simple_events(log)
    return log


def tree():
    log = Log()
    # payroll: station -> services -> teams -> individuals (interior hashes recomputed, not stored)
    services = []
    for service in SERVICES:
        teams = {}
        for p, s, team in people:
            if s == service:
                teams.setdefault(team, []).append([p, wages[p]])
        tnodes = [{"n": team, "s": sum(w for _, w in leaves), "c": leaves} for team, leaves in sorted(teams.items())]
        services.append({"n": service, "s": sum(t["s"] for t in tnodes), "c": tnodes})
    log.add(8, "station.payroll.settled", {"payer": 900000, "s": sum(s["s"] for s in services), "c": services})
    # market: one clearing per hour -> vendors -> purchases
    for t in range(TICKS):
        by_vendor = {}
        for tt, b, v, a in purchases:
            if tt == t:
                by_vendor.setdefault(v, []).append([b, a])
        vnodes = [{"n": v, "s": sum(a for _, a in l), "c": sorted(l)} for v, l in sorted(by_vendor.items())]
        log.add(t, "market.hour.cleared", {"s": sum(v["s"] for v in vnodes), "c": vnodes})
    for t, ship, lines in manifests:
        log.add(t, "cargo.manifest.transferred", {"ship": ship, "lines": lines})
    for t, line, ins, out in cycles:
        log.add(t, "factory.cycle.completed", {"line": line, "in": ins, "out": list(out)})
    simple_events(log)
    return log


ROW_OVERHEAD = 110  # bytes per stored row, APPROXIMATION: tuple header + keys + index share


def measure(log):
    n = len(log.facts)
    payload = sum(len(r) for _, r in log.facts)
    disk = payload + n * ROW_OVERHEAD
    cctx = zstandard.ZstdCompressor(level=3)
    compressed = 0
    for t in range(TICKS):  # one compressed block per region per tick, one row per block
        block = b"\n".join(r for tt, r in log.facts if tt == t)
        if block:
            compressed += len(cctx.compress(block)) + ROW_OVERHEAD
    return n, payload, disk, compressed


rows = []
for name, log in [("A. à plat, détail individuel", flat()), ("B. arbre (Merkle), détail individuel", tree())]:
    n, payload, disk, comp = measure(log)
    rows.append((name, n, disk, comp))
    print(f"  {name}: taille disque moyenne par fait ≈ {disk/n:.0f} o")
print("enveloppe calibrée sur le banc" if CALIBRATED else "enveloppe minimale")
for name, n, disk, comp in rows:
    print(f"{name}: {n} faits/jour du monde, disque ≈ {disk/1e6:.2f} Mo/jour du monde "
          f"→ {disk*K/1e6:.0f} Mo/jour réel ; compressé par tick ≈ {comp*K/1e6:.1f} Mo/jour réel "
          f"({comp*K*365/1e9:.1f} Go/an) ; ratio compression {disk/comp:.1f}")
ref = 1800 * 490
print(f"Référence d'hier (groupes, 1800 faits x 490 o) : {ref*K/1e6:.0f} Mo/jour réel")
