# Décision : moteur macroscopique piloté par les événements

- **Date** : 2026-12-09
- **Statut** : acceptée (JF, 2026-12-09)
- **Concerne** : `docs/feuille-de-route.md`, `docs/architecture.md`,
  `crates/kernel/`, `crates/server/src/observatory.rs`
- **Complète** : `docs/decisions/2026-12-08-economie-decentralisee.md`,
  `docs/decisions/2026-12-08-contrats-autonomes-et-transports.md`

## 1. Objet

Consigner le changement de paradigme demandé par JF le 2026-12-09 : le monde
de Sillage est simulé à l'échelle macroscopique, à partir d'un état T0 et de
boucles de rétroaction, par le moteur déterministe existant, piloté par les
événements.

## 2. Ce qui change

1. Le monde part d'un état T0 (monde de départ, importé dans un état zéro selon
   `2026-12-03-etat-zero-du-monde.md`) et évolue par des boucles de
   rétroaction entre domaines, non par des scripts.
2. La première boucle à faire tourner est : industrie → économie → commerce →
   transport → industrie.
3. L'observatoire est l'instrument principal : on juge une boucle à ce qu'il
   montre (contrats publiés, acceptés, livrés, expirés ; stocks ; pénuries).
4. Une pénurie observée n'est pas corrigée en la masquant : on en cherche la
   cause dans le moteur ou dans les données. Une pénurie réelle (manque de
   transporteurs, de production) est un résultat de la simulation.

## 3. Ce qui ne change pas

- Le noyau Rust reste la seule autorité sur l'état du monde ; PostgreSQL ne
  contient que les données constitutives (catalogues, état initial).
- Pas de second moteur de simulation, pas de stockage parallèle.
- Les règles non négociables du `CLAUDE.md` (déterminisme, faits horodatés,
  entiers, statuts des valeurs) s'appliquent sans exception.

## 4. Premier constat (2026-12-09)

Sur le monde de départ, 57 contrats avaient été publiés dont 43 expirés, sans
aucune livraison. Causes trouvées dans le moteur, toutes corrigées :

1. une arrivée par l'échéance de vol ne soldait jamais le contrat autonome ;
2. le solde automatique n'avait pas les champs du solde manuel et comptait la
   marchandise deux fois ;
3. la quantité d'un contrat dépassait la capacité d'une caisse et bloquait le
   stock de l'offre ; règle donnée par JF : un contrat porte sur ce qu'un
   transporteur peut prendre et se déduit du marché disponible ;
4. les candidats comprenaient des vaisseaux en vol et le transporteur du
   service de ravitaillement, contrairement à la décision du 2026-12-08.

Après correction, la chaîne publication → acceptation → transport → livraison
est complète. Les contrats restants attendent faute de transporteur à quai :
c'est le manque de transporteurs du monde de départ, laissé visible.

## 5. Garantie

Un test de reproductibilité (`crates/server/tests/economic_loop.rs`) fait
tourner la boucle 48 h deux fois depuis T0, et une fois depuis un instantané
pris à 24 h : les trois FactLog doivent être identiques.
