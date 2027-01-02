# Décision : valeur de k, accélération de référence, vieillissement

> Historique : la décision explicite de JF du 30 décembre 2026 (« Passage définitif au temps réel ») remplace uniquement la valeur k = 24 ci-dessous par k = 1. Les anciennes captures conservent leur facteur enregistré. Les autres paramètres physiques ne changent pas.

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-25-acceleration-des-vaisseaux.md` (accélération de référence)
- **Modifie** : `2026-11-20-rythme-et-temps.md` (k fixé), `2026-11-20-cadre-etendue-epoque.md` (point ouvert résolu)

## Décision

- **k = 24** : une heure réelle correspond à un jour du monde.
- **Accélération de référence : 0,1 g** (environ 0,98 m/s²), propulsion par fusion à poussée continue. Hypothèse de travail, à confronter aux études de conception publiées. Modifier l'accélération change les durées de trajet, pas k.
- **Vieillissement** : il suit k. Des traitements de longévité existent (option B).

## Durées de trajet

Poussée continue, accélération jusqu'à mi-parcours puis freinage : t = 2 √(d / a).

| Trajet | Distance | Temps du monde | Temps réel (k = 24) |
| --- | --- | --- | --- |
| Terre–Mars (distance moyenne) | environ 225 millions de km | environ 11 jours | environ 11 h |
| Terre–Lune | environ 384 000 km | environ 11 h | environ 27 min |
| Stations voisines | environ 10 000 km | environ 1 h 50 | environ 4 min 30 |

À 0,3 g, toutes les durées sont divisées par environ 1,7.

## Conséquences

- Les trajets locaux tiennent dans une séance. Les trajets interplanétaires sont des voyages d'une nuit : le joueur peut se déconnecter à bord (sécurité selon `2026-11-20-deconnexion.md`).
- Une absence de 2 jours réels représente environ 48 jours du monde : couverte par les ordres permanents, le robot et le journal de bord.
- Une enquête de trois semaines dure environ une journée réelle ; une grève de deux mois, environ deux jours et demi.
- Délai de la lumière Terre–Mars (de 3 à 22 minutes environ) : de 7 à 55 secondes réelles.
- Une semaine du monde dure 7 heures réelles : les obligations périodiques (soldes, entretien, droits d'amarrage) sont à calibrer sur ce rythme.
- Les scènes jouées en personne restent à vitesse humaine, dans des bulles (`2026-11-20-rythme-et-temps.md`).

## Vieillissement et longévité

- Une année du monde dure environ 15 jours réels. Sans traitement, un personnage vieillit d'environ 25 ans par an de jeu réel.
- **Traitements de longévité** : hypothèse technologique, au même titre que la propulsion. Ils sont coûteux et inégalement accessibles.
- C'est un enjeu de jeu : qui y a accès, à quel prix, qui en contrôle la production. Le vieillissement reste une contrainte réelle, et la transmission du journal reste la voie naturelle à la fin d'une vie.
- Options écartées : vieillissement sans traitement possible (exigeant pour le joueur) ; vieillissement découplé de k (incohérent avec la simulation).
- Sources à rechercher : biologie du vieillissement et économie de l'accès aux soins coûteux.
