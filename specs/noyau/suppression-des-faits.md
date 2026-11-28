# Composant du noyau : suppression des anciens faits

- Statut : validée par JF le 2026-11-27 (questions fermées) ; code fait le 2026-11-28
- Date : 2026-11-27
- Porte visée : G3
- Met en œuvre `docs/decisions/2026-11-27-faits-conserves-et-acces-du-joueur.md` (acceptée le 2026-11-27)
- Complète `specs/noyau/etat-en-memoire.md` ; réutilise `specs/noyau/chargement-ancre.md` ; amende `specs/noyau/journal-et-instantanes.md` (section 7)

## 1. Objet

Supprimer les anciens faits ordinaires du FactLog sans rien changer à ce que le noyau calcule : photographier l'état du noyau, vérifier la photo, supprimer, et pouvoir repartir de cette photo.

Choix de JF du 2026-11-27 (questions fermées) : mémoire du monde faite des actes des personnages, des transactions d'argent, du Logbook et des événements notables, gardée sans limite ; événements notables : les départs pour privation ; suppression seulement après un instantané vérifié ; cette spécification porte la suppression seule.

Hors périmètre, dans des spécifications suivantes : résumés par semaine, réglages d'accès et de conservation par l'administrateur, écriture sur disque, déclenchement par le serveur. **Aucun monde durable avant les résumés.**

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| anciens faits ordinaires supprimés, récents gardés 7 jours réels | décision, §2 |
| mémoire du monde gardée | décision, §2 et §4.2 |
| suppression après instantané vérifié | décision, §4.1 |
| aucun réglage ne change un calcul | décision, §4.5 |
| intention renvoyée reconnue | `specs/noyau/squelette-protocole.md`, section 3 |
| même racine de hasard, mêmes faits ; aucune horloge dans le noyau | `.claude/rules/noyau.md` |

## 3. Comportement

### 3.1 Faits conservés et faits ordinaires

Un fait est **conservé** dans l'un des deux cas :

1. il est produit par une intention : c'est un acte d'un personnage. Ce cas ne se règle pas, car la reconnaissance d'une intention renvoyée en dépend ;
2. sa sorte figure dans la liste des sortes conservées : un type de fait et, si la liste le précise, un motif comptable.

Tout autre fait est **ordinaire**, définitions de départ comprises : leur effet est dans l'état.

### 3.2 Données

Nouveau fichier de paramètres du monde, `data/monde-reference/parametres/conservation.json`, rangé comme les autres paramètres (`specs/noyau/stockage-du-monde-postgresql.md`) :

| Donnée | Valeur de départ | Statut |
| --- | --- | --- |
| durée de garde des faits ordinaires | 7 jours réels | DÉCISION DE CONCEPTION |
| sortes conservées | `logbook.entry.recorded` ; `cohort.members.left` et `cohort.children.left` au motif `population.emigration` ; `cargo.container.purchased` (ajouté le 2026-11-28, `specs/noyau/service-de-ravitaillement.md`, section 3.8) | DÉCISION DE CONCEPTION |

Le chargeur convertit la durée en temps du monde avec le facteur k de `temps.json` : avec k = 24, 168 jours du monde. Le noyau ne reçoit que des durées du monde. Aucun fait de transaction d'argent n'existe encore dans le noyau : le module qui l'apportera l'ajoutera à la liste.

### 3.3 Faits de définition

| Fait | Contenu | Écrit |
| --- | --- | --- |
| `retention.duration.defined` | durée en millisecondes du monde, motif de création | amorçage |
| `retention.kind.defined` | type de fait, motif comptable facultatif, motif de création | amorçage |

Ils précèdent dans l'amorçage les faits qu'ils visent : une sorte ne vaut que pour les faits inscrits après sa définition. Aucune écriture publique ne les ajoute ensuite.

### 3.4 Empreinte de la mémoire

L'état courant tient une empreinte de la mémoire : à chaque fait conservé, nouvelle empreinte = SHA-256 de l'ancienne suivie de l'empreinte du fait. Elle entre dans l'instantané, donc dans le point de contrôle. Elle prouve qu'aucun fait conservé n'a été retiré, ajouté, modifié ni déplacé.

### 3.5 Instantané du noyau

L'instantané contient tout l'état dont les appels suivants dépendent : catalogue, entités, marché, population, règles, durée et sortes de conservation, empreinte de la mémoire, rang des faits (l'ordre de deux refus en dépend). Les index reconstruits depuis les faits conservés (intentions traitées, entrées des Logbooks) n'y entrent pas.

La demande se fait à un tick, après l'avance du temps jusqu'à ce tick. Elle inscrit le point de contrôle, dernier fait du tick (JI-I10) : aucune écriture n'est plus admise à ce tick. Elle est refusée si une échéance de ce tick reste à traiter ou si des réactions n'ont pas encore été rendues à l'appelant.

L'instantané est une valeur en mémoire. Sa forme écrite et sa relecture depuis un stockage relèvent de la persistance.

### 3.6 Vérification

Un instantané est **vérifié** quand un noyau restauré depuis lui et depuis le FactLog réunit les trois conditions :

1. l'empreinte de l'état restauré est celle que porte le point de contrôle ;
2. l'empreinte recalculée sur les faits conservés antérieurs au point de contrôle est celle de l'état ;
3. la chaîne est intacte sur la partie continue du FactLog, jusqu'à la tête.

La suppression n'accepte qu'un instantané vérifié : l'interface ne permet pas d'en passer un autre. La vérification détecte une photo abîmée ; elle ne détecte pas une erreur de calcul déjà présente dans l'état.

### 3.7 Suppression

Elle retire, en une fois ou pas du tout, chaque fait qui réunit les trois conditions :

- il est ordinaire ;
- il précède le point de contrôle de l'instantané vérifié ;
- son tick est antérieur à celui du point de contrôle diminué de la durée de garde.

L'âge se mesure depuis l'instantané, non depuis l'appel : une suppression tardive garde plus, jamais moins. Après elle, le FactLog se compose des faits conservés anciens, qui ne se chaînent plus entre eux, puis d'une **partie continue**, chaînée jusqu'à la tête, qui contient le point de contrôle. La cause d'un fait gardé peut désigner un fait supprimé.

Les anciens points de contrôle sont des faits ordinaires.

La suppression rend un **résumé** (ajout validé par JF le 2026-11-28, `docs/decisions/2026-11-28-passe-detruit.md`) : le nombre de faits retirés et, par type de fait, dans l'ordre des noms, le nombre de faits retirés qu'aucune série ne garde, avec le premier et le dernier de leurs ticks. Une série garde un fait de son type inscrit dans une période à partir de son début (`series-des-regles.md`, section 3.3). Les points de contrôle, sans effet sur l'état, ne figurent pas au résumé. Le noyau rend des noms et des nombres ; le résumé est destiné au log technique du serveur, qui ne déclenche pas encore la suppression.

### 3.8 Restauration

Un noyau se restaure depuis un instantané, un FactLog et la tête attendue fournie par l'appelant. Il vérifie les trois conditions de la section 3.6, reconstruit les index depuis les faits conservés, puis suit les faits postérieurs au point de contrôle. Il se comporte ensuite comme le noyau qui n'a jamais été arrêté.

Après une suppression, le rejeu depuis le premier fait n'est plus possible : toute demande est refusée, au lieu de rendre un état faux.

### 3.9 Refus

| Code | Cas |
| --- | --- |
| `retention_bad_duration` | durée nulle ou négative |
| `retention_duration_exists` | seconde durée |
| `retention_kind_exists` | sorte définie deux fois |
| `retention_unknown_type` | type de fait inconnu du noyau |
| `unknown_reason` | motif de création ou motif comptable absent du registre |
| `retention_undefined` | suppression dans un monde sans durée de garde : rien n'est supprimé |
| `snapshot_deadlines_pending` | instantané demandé avant le traitement des échéances du tick |
| `snapshot_reactions_pending` | instantané demandé avec des réactions non rendues |
| `checkpoint_missing` | point de contrôle absent du FactLog |
| `snapshot_state_mismatch` | l'état ne correspond pas au point de contrôle |
| `snapshot_memory_mismatch` | les faits conservés ne correspondent pas à l'empreinte de la mémoire |
| `chain_broken` | partie continue altérée ou tête différente de la tête attendue |
| `replay_after_deletion` | rejeu depuis le premier fait d'un FactLog amputé |

Tout refus laisse le noyau et le FactLog inchangés.

## 4. Invariants

- **SF-I1** Après un instantané, une suppression ou une restauration, la même suite d'appels donne les mêmes faits octet par octet, les mêmes réponses et les mêmes refus qu'un noyau qui n'a rien supprimé.
- **SF-I2** Aucun fait conservé n'est supprimé ni modifié.
- **SF-I3** Rien n'est supprimé sans instantané vérifié ; seuls sont supprimés les faits de la section 3.7.
- **SF-I4** Une intention renvoyée reçoit le même statut avant et après suppression et restauration.
- **SF-I5** Tout fait conservé, tout fait de la partie continue et tout instantané altérés sont détectés à la vérification et à la restauration. Dans la partie continue, la rupture désigne le fait ; dans la mémoire, elle est signalée sans le désigner.
- **SF-I6** Après une suppression, le nombre de faits ordinaires gardés ne dépend plus de l'âge du monde.
- **SF-I7** La durée de garde et les sortes conservées ne changent aucun calcul : les faits suivants ont les mêmes contenus quelle que soit leur valeur.
- **SF-I8** Sans durée de garde, le FactLog n'est jamais amputé.
- **SF-I9** Les mêmes appels donnent le même instantané, la même empreinte et le même FactLog amputé.

## 5. Critères d'acceptation

| Id | Exigence | Test | Nature |
| --- | --- | --- | --- |
| SF-T01 | SF-I1 | Sur N mondes et suites d'appels tirés au hasard, instantané, suppression et restauration à des ticks tirés au hasard donnent les mêmes faits, réponses et refus qu'un noyau témoin. | métamorphique |
| SF-T02 | SF-I2, SF-I3 | Après suppression, les faits retirés sont exactement ceux de la section 3.7 : bornes au tick près, faits conservés intacts, actes, entrées de Logbook et départs pour privation présents, départs d'un autre motif retirés. | propriété |
| SF-T03 | SF-I3 | Un instantané altéré, d'une autre région ou au point de contrôle absent n'est pas vérifié ; le FactLog reste entier. | négatif |
| SF-T04 | SF-I4 | Une intention envoyée il y a plus longtemps que la durée de garde est reconnue identique, ou différente, après suppression et restauration. | propriété |
| SF-T05 | SF-I5 | Retirer, ajouter, modifier ou permuter un fait conservé, altérer un fait de la partie continue ou donner une autre tête attendue est refusé avec le code de la section 3.9. | négatif |
| SF-T06 | §3.5 | Chaque refus de la demande d'instantané ; après l'instantané, une écriture au même tick est refusée. | négatif |
| SF-T07 | §3.9 | Chaque refus de définition, et la suppression sans durée de garde, laisse tout inchangé. | négatif |
| SF-T08 | SF-I6 | Sur des mondes d'âges différents, tous plus vieux que la durée de garde, le nombre de faits ordinaires après suppression est le même. | propriété |
| SF-T09 | SF-I7 | Deux mondes aux conservations différentes écrivent ensuite les mêmes contenus de faits. | métamorphique |
| SF-T10 | §3.8 | Le rejeu depuis le premier fait d'un FactLog amputé est refusé. | négatif |
| SF-T11 | SF-I9, noyau | Même racine de hasard et mêmes appels : même instantané et même FactLog amputé. | métamorphique |
| SF-T12 | §3.2 | Le chargeur donne la durée convertie avec k et les sortes du fichier ; la base et les fichiers donnent les mêmes octets de FactLog. | propriété |
| SF-T13 | non-régression | Les tests et scénarios existants passent ; un monde sans définition de conservation garde les mêmes empreintes de tête qu'aujourd'hui. | non-régression |
| SF-T14 | §3.7 | Le résumé d'une suppression égale un calcul fait sur les faits retirés, avec une série ouverte en cours de partie ; une suppression sans rien à retirer rend un résumé vide. Test : `crates/kernel/tests/rule_series.rs`. | propriété |

## 6. Cas limites

| Cas | Comportement attendu |
| --- | --- |
| monde plus jeune que la durée de garde | suppression acceptée, rien de retiré |
| deuxième suppression avec le même instantané | acceptée, rien de plus |
| instantané plus ancien que la dernière suppression, point de contrôle retiré | `checkpoint_missing` |
| instantané ancien dont le point de contrôle subsiste | vérifiable si les faits suivants sont là ; il ne fait pas supprimer davantage |
| fait dont la sorte précise un motif, inscrit avec un autre motif | ordinaire |
| restauration sans aucun fait après le point de contrôle | admise |
| intention soumise au tick de l'instantané | refus du FactLog, tick clos ; l'appelant la soumet au tick suivant |

## 7. Amendements à `specs/noyau/journal-et-instantanes.md`

Appliqués le 2026-11-27, à la validation de la présente spécification :

| Élément | Nouvelle rédaction |
| --- | --- |
| JI-I1 | Un fait inscrit n'est jamais modifié. Seule la suppression des faits ordinaires (`suppression-des-faits.md`) en retire. |
| JI-I2 | Chaque fait désigne l'empreinte du fait précédent ; après suppression, la chaîne se vérifie sur la partie continue et la mémoire par son empreinte. |
| JI-T03 | Toute tentative de modifier un fait inscrit, ou d'en retirer un hors de la suppression, est refusée. |

La mémoire des intentions traitées reste le FactLog (`squelette-protocole.md`, section 3, inchangée) : les actes sont conservés.

## 8. Questions ouvertes

Choix de Claude validés par JF avec la spécification : un acte d'un personnage est un fait produit par une intention ; les définitions de départ sont des faits ordinaires ; la liste de conservation n'est donnée qu'à l'amorçage, son changement en cours de partie viendra avec les réglages de l'administrateur ; l'âge d'un fait se mesure depuis l'instantané vérifié.

Choix techniques (tranchés par Claude, signalés) : l'empreinte de la mémoire est dans l'état, sans nouveau type de fait ; la vérification relit la valeur en mémoire, faute de persistance ; aucune bibliothèque nouvelle.

Renvoyé aux spécifications suivantes : résumés par semaine et leurs 52 semaines, réglages de l'administrateur, forme écrite de l'instantané, rythme des instantanés et des suppressions côté serveur. La mémoire du monde croît sans limite : ses durées sont à fixer avant le multijoueur massif.

## 9. Sources

Aucune : composant technique, sans règle de jeu.
