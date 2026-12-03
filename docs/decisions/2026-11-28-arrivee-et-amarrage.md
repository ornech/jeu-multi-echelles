# Décision : destination programmée, arrivée et amarrage automatique

- **Date** : 2026-11-28
- **Statut** : acceptée, modifiée par `2026-12-03-attente-et-docks.md`
- **Concerne** : `2026-11-28-vol-carburant-et-panne.md` (vol d'un vaisseau) ; `2026-11-28-approche-et-controle-de-station.md`
- **Origine** : réponses de JF du 2026-11-28 ; rédaction de Claude ; acceptée par JF le 2026-11-28

## 1. Décision (choix de JF)

| Point | Choix |
| --- | --- |
| destination | réglage du système du vaisseau, modifiable à tout moment |
| changement en vol | codé avec la navigation |
| arrivée | un simple fait, suivi de l'amarrage |
| amarrage | automatique |
| joueurs | machine à états de la décision d'approche |
| PNJ | joueur présent dans le secteur : les mêmes règles que les joueurs ; sinon, séquence rapide et très courte |
| carburant | compté au kilogramme |
| réservoir vide | aucune règle : sans carburant, la destination se programme et le vaisseau ne bouge pas |
| sourçage de l'arrivée et de l'amarrage | écarté : DÉCISION DE CONCEPTION |

## 2. Conséquences

1. Le fait enregistré est la programmation d'une destination ; il servira aussi en vol.
2. D'ici la navigation, un vaisseau en vol ne peut pas être dérouté.
3. D'ici la machine à états, tout vaisseau s'amarre immédiatement, qu'un joueur soit présent ou non (provisoire).

Aucun code n'est écrit par cette décision.
