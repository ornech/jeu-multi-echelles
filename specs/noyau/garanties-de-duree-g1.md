# Composant du noyau : garanties de durée et de portabilité de la porte G1

- Statut : validée par JF le 2026-11-24 (réponses Q1 à Q4, §8)
- Date : 2026-11-24
- Porte visée : G1
- Réalise deux critères de la porte G1 de `docs/feuille-de-route.md` (phase 1) : « les invariants de conservation tiennent sur une longue exécution : 10 ans du monde sur 20 racines de hasard, avec une version d'un an du monde en intégration continue » et « même racine de hasard = même FactLog », ce dernier ancré sur une empreinte de référence figée (réponses de JF du 2026-11-24, §7). Aucune décision acceptée n'est modifiée ; `specs/noyau/banc-g1.md` (validée) n'est pas modifiée : sa mesure M8 reste telle quelle (§2).
- Aucun `.feature` : ce sont des garanties techniques du noyau et du monde jouet, sans comportement propre pour le joueur ; elles sont des tests Rust et un contrôle de dépôt (`docs/decisions/2026-11-22-methode-juste-a-temps.md`, section 6).
- Tout le code visé est dans `crates/toy-world/tests/`, `tests/toy-world/`, `tools/` et `.github/workflows/` : aucun fichier du banc (`crates/g1_bench`, `tests/g1-bench`) ni du noyau n'est touché, la règle BG-T01 est donc respectée sans lot séparé.

## 1. Objet

Les tests actuels du noyau et du monde jouet (`specs/noyau/monde-jouet.md`, D5) tournent sur 20 racines de hasard mais sur une heure de monde. Le banc G1 mesure la conservation sur 24 ticks et 3 racines de hasard. Aucun test ne montre donc que les lois de conservation tiennent sur la durée de la porte, ni que la même racine de hasard donne la même chaîne d'empreintes sur une autre machine. Cette spécification comble ces deux écarts :

1. **Conservation longue** : 20 racines de hasard, 10 ans du monde, bloquante pour G1.
2. **Empreinte de référence figée** : la tête de chaîne d'une exécution complète du monde jouet est enregistrée une fois et comparée à chaque exécution.
3. **Intégration continue Rust** sur x86_64, en compilation debug et release, qui rejoue ces tests, dont la version d'un an de la conservation. La portabilité ARM est reportée (§7).

## 2. Exigences couvertes et relation avec le banc

| Exigence | Renvoi |
| --- | --- |
| Conservation sur longue exécution | porte G1 ; `specs/noyau/conservation.md` (CO-T11) ; `specs/noyau/monde-jouet.md` (MJ-T01, MJ-I3) |
| Même racine de hasard = même FactLog | porte G1 ; `docs/decisions/2026-11-20-format-des-faits.md` ; `specs/noyau/journal-et-instantanes.md` (JI-I1) |
| Rejeu depuis instantané = rejeu complet | porte G1 ; MJ-T04, JI-T04 (étendus à la durée) |

La mesure M8 du banc (conservation au niveau du banc, sur les profils du banc) reste inchangée. Les tests de cette spécification s'exécutent sur le monde jouet avec ses propres paramètres (§3) : ils ne dépendent pas du banc et ne le remplacent pas. Un fait à un seul endroit : la **durée** de la porte est définie ici et dans la feuille de route ; le banc n'en reprend pas la valeur.

## 3. Paramètres (données)

Fichiers de paramètres du monde jouet, au même format que `tests/toy-world/small.json`, sous `tests/toy-world/` :

| Fichier | Rôle | Valeurs propres |
| --- | --- | --- |
| `duree-1-an.json` | version d'un an (intégration continue et chaque commit) | tick de 1 h (3 600 000 ms), **8 760 ticks** |
| `duree-10-ans.json` | version de la porte | tick de 1 h, **87 600 ticks** |

Autres champs communs : 3 régions, 6 détenteurs par région, probabilités et soldes initiaux de `small.json` (inchangés), `checkpoint_every` de **24** ticks (un jour du monde). La racine de hasard est fournie par le test : 1 à 20 (`seeds()`, D5).

| Valeur | Statut | Source |
| --- | --- | --- |
| Une année = 365 jours ; donc 1 an = 8 760 ticks d'une heure, 10 ans = 87 600 ticks | DÉCISION DE CONCEPTION | convention de JF du 2026-11-21 : `specs/noyau/temps-logique-et-ticks.md` §7, Q5 |
| Tick d'une heure | CHOIX FICTIF (provisoire) | échelle du banc P2 ; aucune règle ne le fixe avant la phase 2 |
| `checkpoint_every` = 24 | DÉCISION DE CONCEPTION | compromis entre contrôle fréquent et volume du FactLog ; remplaçable sans toucher au reste |
| 20 racines de hasard | DÉCISION DE CONCEPTION | feuille de route, porte G1 ; D5 |

`@simplification` : le monde jouet n'a que six détenteurs par région et aucune dynamique réaliste ; ces garanties valent pour les lois de conservation et le déterminisme du noyau, pas pour une règle du jeu. Le remplaçant de cette simplification est le monde de la phase 2 (`provisoire` : monde jouet, sortie : porte G1 franchie).

## 4. Invariants

- **GD-I1** Sur chaque racine de hasard de 1 à 20 et chaque région, à chaque point de contrôle et à l'état final : le grand livre est cohérent (`Ledger::check_all`), le total de chaque unité égale la somme initiale plus les créations moins les destructions **recomptées à partir des faits du FactLog**, et aucun solde n'est négatif.
- **GD-I2** Sur les mêmes exécutions, le rejeu complet du FactLog donne le même état et la même tête de chaîne que la génération ; le rejeu depuis le dernier instantané donne le même état que le rejeu complet.
- **GD-I3** La tête de chaîne de chaque région d'une exécution de référence est égale à la valeur enregistrée dans le fichier de références, en compilation debug comme en release.
- **GD-I4** La même suite Rust (format, lints, tests unitaires, d'intégration, d'acceptation hors `@wip`) passe en intégration continue sur x86_64, en debug et en release ; la version de 10 ans n'y est pas jouée (durée), celle d'un an l'est.
- **GD-I5** Les références figées ne changent que par une décision enregistrée : un test qui échoue sur une référence ne se corrige jamais en réécrivant la valeur sans que la cause (changement de format, de hasard, de règle) soit consignée.

## 5. Tests

Tous dans `crates/toy-world/tests/` sauf indication. Les tests de durée partagent le même code ; seul le fichier de paramètres change.

| Id | Invariant | Énoncé |
| --- | --- | --- |
| GD-T01 | GD-I1 | Version d'un an, 20 racines de hasard, 3 régions : conservation vérifiée à chaque point de contrôle et à l'état final (tourne à chaque commit). |
| GD-T02 | GD-I1 | Version de 10 ans, 20 racines de hasard, 3 régions : même vérification. Marqué `#[ignore]` pour la suite courante ; exécuté en mode release par `tools/verifier.sh` (voir Q3) ; **bloquant pour G1**. |
| GD-T03 | GD-I2 | Pour chaque racine de hasard de GD-T01 : rejeu complet = génération (état, tête) ; rejeu depuis le dernier instantané = rejeu complet. |
| GD-T04 | GD-I2 | Idem sur la version de 10 ans, 20 racines de hasard (`#[ignore]`, avec GD-T02). |
| GD-T05 | GD-I1 | Négatif : une anomalie injectée dans le décompte (un fait de création ignoré du recomptage) est signalée par le contrôle de GD-T01 ; sans ce test, un contrôle qui ne contrôle rien passerait. |
| GD-T06 | GD-I3, GD-I5 | La tête de chaque région d'une exécution complète de `small.json` (racine de hasard 1) égale la valeur du fichier `tests/toy-world/empreintes-de-reference.json`, ainsi que celle de la version d'un an (racine de hasard 1). |
| GD-T07 | GD-I3 | Négatif : une autre racine de hasard, ou un autre paramètre, donne une tête différente de la référence (la référence ne peut pas être constante). |
| GD-T08 | GD-I4 | `tools/` : un contrôle de dépôt vérifie que le flux de travail Rust lance format, lints et tests en debug et en release ; ajouté à `tools/verifier.sh`. |

La valeur de référence de GD-T06 est calculée une fois sur la machine de développement (x86_64), consignée dans le fichier de références avec la date et la révision de calcul, puis **constatée par la première exécution de l'intégration continue** (debug et release). **Constatation faite le 2026-11-24** : le flux `Rust` (exécution 45339825151, révision `b75d716`, ubuntu-latest, x86_64) est vert : format, lints, tests en debug (22 min au total pour le job, dont GD-T01, T03, T05, T06, T07 en debug) et en release ; GD-T06 passe dans les deux profils, donc les empreintes figées sur la machine de développement sont retrouvées sur celle de GitHub (GD-I3, GD-I4 constatés). Les tests de 10 ans (GD-T02, GD-T04) ne sont pas joués par ce flux (§1, point 3) mais par `tools/verifier.sh`. Coût : le job dure environ 22 minutes, dont 17 pour la compilation et les tests en release ; à surveiller, sans exigence.

## 6. Coût mesuré et conséquences

Mesures du 2026-11-24 (machine de développement x86_64, 20 racines de hasard × 3 régions) :

- une région de 10 ans en release : 0,57 s et environ 242 000 faits ;
- les 7 tests de `duration.rs` en release, 10 ans inclus (GD-T01 à GD-T07) : **73 s** de bout en bout dans `tools/verifier.sh`, sous le seuil de 3 minutes fixé par JF (Q3) ; le vérificateur complet passe de l'ordre de 1 min 20 s à 2 min 35 s ;
- les tests d'un an en debug : 86 s ; ils ne tournent donc pas dans le vérificateur en debug, mais dans l'intégration continue (§1, point 3).

Conséquence : `tools/verifier.sh` exclut `duration.rs` de la passe debug et le lance une fois en release avec les tests `#[ignore]` (GD-T02, GD-T04). Si le coût dépasse 3 minutes, on revient à JF.

## 7. Origine des exigences et report

Réponses de JF du 2026-11-24 : conservation de 10 ans sur 20 racines de hasard **bloquante** ; intégration continue Rust avec empreinte de référence figée (la première réponse demandait aussi l'ARM ; JF l'a **reportée** le même jour, le serveur tournant sur Linux et aucune spécification ne prévoyant une autre cible : l'ARM reprendra quand une spécification prévoira un serveur, un client ou un transfert de région hors x86_64) ; évolution de format (convertisseur de la version 1 vers la version 2 des faits, `docs/decisions/2026-11-20-format-des-faits.md` §4) **reportée à G2** : aucun test de ce type n'est exigé pour G1. Ce report est consigné dans `docs/feuille-de-route.md`.

## 8. Questions fermées pour JF

Réponses de JF du 2026-11-24 : **Q1** oui (10 ans = 87 600 ticks d'une heure, 3 régions de 6 détenteurs, point de contrôle toutes les 24 ticks) ; **Q2** ARM reporté ; **Q3** GD-T02 et GD-T04 lancés par `tools/verifier.sh` à chaque commit, tant que le coût mesuré reste sous 3 minutes ; **Q4** ci-dessous.

- **Q4** Références figées : `small.json` (60 ticks) et la version d'un an, racine de hasard 1, sans la version de 10 ans : **oui** (réponse de JF du 2026-11-24).
