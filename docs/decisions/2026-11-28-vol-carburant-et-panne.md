# Décision : vol d'un vaisseau, carburant et panne sèche

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Concerne** : `2026-11-28-cadrage-du-transport.md` (consommation de carburant) ; `2026-11-25-acceleration-des-vaisseaux.md` (régimes de vol)
- **Origine** : réponses de JF du 2026-11-28 à des questions fermées ; rédaction de Claude ; acceptée par JF le 2026-11-28

## 1. Décision (choix de JF)

| Point | Choix |
| --- | --- |
| consommation | le carburant quitte le réservoir au fil du vol ; la quantité restante se calcule à la demande, l'arrivée fixe le total |
| accélération | libre, jusqu'au maximum permis |
| départ avec trop peu de carburant | permis ; le vaisseau tombe en panne sèche en route |
| vaisseau à sec | il garde sa vitesse et file en ligne droite ; sa position se calcule à la demande |
| secours | un cargo ravitailleur, payant, peut être sollicité |
| rendez-vous et secours | spécifiés et codés avec la navigation |
| formule de consommation | équation de la fusée ; DÉCISION DE CONCEPTION, sans source |
| plein initial de l'Aube | 24 000 kg, réservoir plein (CHOIX FICTIF) |

Le plein aux escales reste gratuit et sans limite (`2026-11-28-cadrage-du-transport.md`, inchangé).

## 2. Conséquences

1. La dérive en ligne droite, gravité ignorée, est une simplification provisoire.
2. D'ici la spécification de la navigation, un vaisseau en panne reste sans secours.
3. Le fait qui enregistre la panne doit permettre de calculer ensuite le rendez-vous.
4. Un changement de manœuvre en vol, plus tard, devra figer la consommation à son instant.

## 3. Questions ouvertes

Prix du secours, qui le paie et à qui, que se passe-t-il si la caisse ne suffit pas, délai et trajet du cargo ravitailleur : avec la navigation.

Aucun code n'est écrit par cette décision.
