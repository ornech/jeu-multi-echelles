# Composant du noyau : chargement d'un instantané ancré au point de contrôle

- Statut : à valider par JF
- Date : 2026-11-23
- Porte visée : G1
- Complète `specs/noyau/journal-et-instantanes.md` (validée) sans en modifier un invariant ; aucune décision acceptée n'est modifiée (voir section 6).

## 1. Objet

Aujourd'hui, charger un instantané revérifie toute la chaîne du FactLog depuis l'en-tête (`Snapshot::checked_index`, `crates/kernel/src/snapshot.rs`). Le premier rapport du banc G1 (premier rapport du banc dans `docs/rapports/`, §4.2) montre que la durée de « charge de l'instantané » égale celle de la vérification complète : 29,99 s contre 30,7 s à 1 000 000 d'entités. Le coût croît avec tout l'historique, alors que la cible G1 vise un temps qui croît avec la suite seule (feuille de route, porte G1).

Cette spécification fait dépendre le coût du chargement de la **suite** (les faits postérieurs au point de contrôle) et non du préfixe, sans affaiblir ce qui est garanti sur l'état chargé.

Choix de JF du 2026-11-23, parmi les options présentées : ancre au point de contrôle avec vérification du préfixe différée ; arbre de Merkle reporté ; parallélisme par région côté appelant (B1), API par segments dans le noyau seulement si besoin (B2) ; canonicalisation directe (C2) faisant l'objet d'une spécification séparée.

## 2. Raisonnement : pourquoi le préfixe n'est pas nécessaire au chargement

Trois liens se chaînent :

1. **L'état** de l'instantané est lié au point de contrôle par l'empreinte d'état (JI-I9, D4) : modifier un octet de l'état est détecté (JI-T18).
2. **Le point de contrôle** est lié à la tête du journal par la suite : chaque fait de la suite désigne l'empreinte du précédent (JI-I2). Vérifier la suite depuis l'empreinte du point de contrôle jusqu'à la tête attendue prouve que ce fait est bien celui de la chaîne.
3. **Le préfixe** est engagé par le `prev_hash` du point de contrôle (JI-I9) : il ne peut pas être modifié sans changer cette empreinte, donc sans rompre le lien 2 ou être détecté par sa propre vérification.

L'état chargé est donc authentifié de bout en bout sans lire le préfixe. Ce que le chargement ne prouve plus, c'est que les faits **anciens eux-mêmes** sont intacts : ce contrôle (audit, rejeu depuis l'origine) est différé et reste obligatoire pour qui lit le préfixe. Il est aussi compatible avec l'archivage des faits antérieurs au dernier instantané en stockage froid (`docs/decisions/2026-11-20-format-des-faits.md`, §63.4).

**Limite inchangée par rapport à aujourd'hui.** La chaîne garantit l'intégrité, pas l'authenticité : qui peut réécrire tout le journal et la tête attendue peut recalculer tous les hachages. La protection de la tête attendue relève de la persistance (question Q1), pas de ce composant.

## 3. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| Rejeu depuis un instantané d'un mois en une minute au plus | feuille de route, porte G1 ; JI-T13 |
| Instantané lié à la chaîne par le `prev_hash` du point de contrôle | JI-I9 |
| Archivage : la chaîne reste vérifiable quand les faits anciens sont archivés | `journal-et-instantanes.md`, cas limites ; format des faits §63.4 |
| Aucun hasard, aucune horloge dans le noyau | `.claude/rules/noyau.md` |

## 4. Invariants

- **CA-I1** Le chargement lit le point de contrôle et la suite seulement. Son coût dépend de la longueur de la suite, jamais de celle du préfixe.
- **CA-I2** La suite est vérifiée du fait point de contrôle (son empreinte, recalculée) jusqu'à la tête attendue, fournie par l'appelant. Une rupture est refusée et désigne le fait.
- **CA-I3** L'état chargé est authentifié : son empreinte égale celle portée par le point de contrôle ; le temps du monde et le tick de région de l'instantané égalent ceux du point de contrôle ; le fait désigné est bien un point de contrôle.
- **CA-I4** Pour tout journal intègre, l'état obtenu égale celui du rejeu complet et celui de l'ancien chargement (même empreinte d'état). Pour toute altération de l'instantané, du point de contrôle ou de la suite, le chargement refuse comme le fait l'ancien chargement.
- **CA-I5** Le préfixe est **engagé, non vérifié** au chargement ; le résultat du chargement le dit explicitement, de sorte qu'un appelant ne puisse pas le prendre pour une vérification complète.
- **CA-I6** Une fonction de vérification du préfixe vérifie la chaîne de l'en-tête jusqu'au `prev_hash` du point de contrôle. Chargement réussi plus vérification du préfixe réussie équivalent à l'ancienne vérification complète. Une altération du préfixe est détectée par elle, en désignant le fait ; elle ne peut pas modifier l'état chargé.
- **CA-I7** Le point de contrôle est trouvé par recherche dans l'ordre (tick, numéro d'ordre) des faits, sans balayage du journal entier.
- **CA-I8** Le préfixe peut être vérifié séparément par région. Une API par segments dans le noyau n'est introduite que si une mesure montre qu'une région est trop grosse pour être vérifiée en un seul bloc (option B2, différée).
- **CA-I9** L'ancre ne fige pas la forme d'une preuve : un point de contrôle futur pourra porter la racine d'un arbre de Merkle append-only [@rfc6962] sans changer la règle d'ancrage. Rien pour cela n'est construit ici.

## 5. Tests prévus

| Id | Invariant | Énoncé | Type |
| --- | --- | --- | --- |
| CA-T01 | CA-I4 | Sur N racines de hasard, l'état chargé égale celui du rejeu complet et de l'ancien chargement. | propriété |
| CA-T02 | CA-I1 | Le nombre de faits lus au chargement ne dépend pas de la longueur du préfixe (journaux de préfixes de longueurs différentes, même suite). | propriété |
| CA-T03 | CA-I2, CA-I4 | Altérer un octet d'un fait de la suite est refusé en désignant ce fait. | négatif |
| CA-T04 | CA-I2 | Une tête attendue différente de celle de la chaîne est refusée. | négatif |
| CA-T05 | CA-I3, CA-I4 | Altérer un octet de l'état de l'instantané est refusé. | négatif |
| CA-T06 | CA-I3 | Un instantané confronté au FactLog d'une autre région est refusé ; un instantané dont le point de contrôle désigne un fait qui n'en est pas un est refusé. | négatif |
| CA-T07 | CA-I5 | Le résultat du chargement indique que le préfixe n'est pas vérifié ; il ne se confond pas avec un résultat de vérification complète. | exemple |
| CA-T08 | CA-I6 | Altérer un fait du préfixe n'est pas détecté au chargement, ne change pas l'état chargé, et est détecté par la vérification du préfixe en désignant ce fait. | négatif |
| CA-T09 | CA-I6 | Chargement réussi plus vérification du préfixe réussie, sur N racines de hasard, équivalent à l'ancienne vérification complète. | propriété |
| CA-T10 | CA-I7 | Le point de contrôle est trouvé dans un journal de plusieurs ticks, au premier, au dernier et à un tick intermédiaire. | exemple |
| CA-T11 | CA-I2 | Deux exécutions de même racine de hasard donnent le même résultat ; une rupture est toujours attribuée au même fait. | propriété |

## 6. Décisions

Aucune décision acceptée n'est modifiée : JI-I9 (liaison par le `prev_hash`) et JI-I2 (chaîne) sont conservés tels quels ; aucun format de fait ne change. Seul le comportement interne de chargement évolue. Cette spécification ne s'appuie sur aucune décision « proposée ».

JI-T17 reste valable (un instantané sans point de contrôle correspondant est refusé).

## 7. Cas limites

- Instantané sur le dernier fait du journal : la suite est vide ; la tête attendue égale l'empreinte du point de contrôle.
- Journal sans suite et sans préfixe : le point de contrôle suit l'en-tête.
- Faits du préfixe archivés en stockage froid : le chargement fonctionne sans eux ; la vérification du préfixe exige de les rapatrier.
- Plusieurs points de contrôle : l'instantané désigne le sien par son identifiant ; les autres sont vus comme des faits ordinaires de la suite.

## 8. Questions ouvertes pour JF

- **Q1** Où est conservée la tête attendue (hors du journal) et par qui ? Relève de la spécification de persistance, pas de ce composant.
- **Q2** Qui déclenche la vérification du préfixe, et à quel rythme (à l'archivage, en tâche de fond, à la demande) ? Relève du serveur, pas du noyau.
- **Q3** Un instantané déjà au disque doit-il porter, en plus, l'empreinte du fait point de contrôle ? Utile seulement si l'identifiant ne suffit pas à le désigner ; à trancher au plan de code.

## 9. Non-objectifs

Canonicalisation directe (C2) : spécification séparée, hachages inchangés. Arbre de Merkle : reporté. API par segments (B2) : différée.
