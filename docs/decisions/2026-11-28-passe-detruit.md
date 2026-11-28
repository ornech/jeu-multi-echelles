# Décision : une règle qui réclame un passé détruit est refusée

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Modifie** : `2026-11-28-series-des-regles.md` (acceptée), section 3, « règle ajoutée à un monde en cours », et section 8, « grandeur non déclarée à temps »
- **Complète** : `2026-11-27-faits-conserves-et-acces-du-joueur.md` (acceptée)
- **Origine** : réponses de JF du 2026-11-28 (« fais ces deux ajouts », « une erreur doit être levée tant que l'on n'a pas défini une stratégie », « refuse la règle qui réclame un passé détruit ») ; rédaction de Claude

## 1. Contexte

Une règle ajoutée tard peut vouloir une grandeur que les faits supprimés portaient et qu'aucune série n'a gardée. La fréquence de ce cas est inconnue : aucune règle ne déclare de série à cette date.

Exemple : les ventes de plus de 7 jours réels sont supprimées ; une règle ajoutée ensuite demande le prix moyen des 52 dernières semaines.

## 2. Décision (JF)

1. Tant qu'aucune stratégie n'est définie, **la règle qui réclame un passé détruit est refusée** avec une erreur.
2. **La suppression continue** ; elle rend un résumé des faits détruits qu'aucune série ne garde, destiné au log technique du serveur.
3. La récurrence du cas est un **point à contrôler** (`docs/feuille-de-route.md`).
4. **Aucun mécanisme de conservation n'est ajouté** : ni cache, ni cumul, ni stockage. Le monde ne grossit pas.

## 3. Précisions (choix de Claude)

| Point | Choix | Raison |
| --- | --- | --- |
| « détruit » | des faits que la durée de garde **permettait** de supprimer, qu'ils l'aient été ou non | un monde qui supprime refuse les mêmes règles qu'un monde qui ne supprime pas (SF-I1) |
| fenêtre courte | une règle dont la fenêtre tient dans la durée de garde est admise, et attend ses données | rien de ce qu'elle réclame n'a pu être détruit |
| nouvelle version d'une règle qui déclare déjà la série, fenêtre égale ou plus courte, entrée non antérieure | admise | elle ne réclame rien de plus ; corriger une règle reste possible |
| autre règle lisant une série déjà tenue à qui manquent des périodes détruites | refusée | elle réclame ce passé |
| version enregistrée assez tôt pour remplir sa fenêtre avant son entrée en vigueur | admise | elle ne réclame aucun passé |
| règle prête à un passé partiel (`partial`) | refusée comme les autres | elle réclame le même passé |
| type de fait au passé troué | refusée si un fait de ce type, antérieur à la fin de la période manquante, a pu être supprimé, même si aucun ne tombait dans la fenêtre | le noyau ne garde que la date du premier fait ordinaire de chaque type : rien ne grossit avec l'âge |

## 4. Conséquences

| Avantage | Coût ou piège |
| --- | --- |
| le cas réel ne passe pas inaperçu | sur un monde ancien, une longue fenêtre ne s'ajoute qu'en enregistrant la version assez tôt avant son entrée en vigueur |
| aucun volume ajouté | la grandeur détruite reste perdue |
| la suppression n'est pas bloquée | le résumé n'est écrit nulle part tant que le serveur ne déclenche pas la suppression |

## 5. Question ouverte

La stratégie, à définir au premier cas réel.

## 6. Réponse de JF du 2026-11-28

JF accepte la décision et les choix de la section 3 (« oui, j'accepte la décision et tes choix »).
