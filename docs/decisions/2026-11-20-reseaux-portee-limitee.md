# Décision : réseaux de données à portée limitée

- **Date** : 2026-11-20
- **Statut** : acceptée
- **Concerne** : `2026-11-20-transmission-journal.md` (synchronisation du robot) ; principe d'architecture « délais d'information »

## Décision

- Les réseaux de données ont une portée spatiale limitée : station, planète, orbite proche, zone de relais.
- À l'intérieur d'une zone, la transmission est quasi instantanée (délai physique négligeable).
- Entre zones, les données passent par des liaisons à la vitesse de la lumière, avec leur délai réel (exemple : Terre-Mars, environ 3 à 22 minutes selon les positions), lorsqu'une liaison existe ; sinon, par transport physique (messager, vaisseau).
- Certains lieux n'ont aucune couverture.
- Aucune exception à la physique.

## Délais d'information

- Entre zones : délais physiques (lumière, transport).
- Partout : délais organisationnels et sociaux (observer, rapporter, analyser, être cru ; rumeurs ; coût d'accès ; chiffrement, censure, surveillance, pannes).
- Le point technique de la décision 1.5 reste valable : le lookahead entre régions vient des délais physiques de communication et de transport.

## Le réseau comme enjeu

Relais, propriétaires, couverture, interception, surveillance, censure, sabotage, pannes : enjeu géopolitique, économique et criminel. Analogue réel à sourcer : géopolitique des câbles sous-marins et des télécommunications.

## Robot

- Robot et journal dans la même zone : synchronisation quasi instantanée.
- Zones reliées : synchronisation avec le délai de la liaison.
- Hors couverture : synchronisation au retour dans une zone couverte.
- Robot détruit : perte de ce qui n'avait pas encore été synchronisé.
