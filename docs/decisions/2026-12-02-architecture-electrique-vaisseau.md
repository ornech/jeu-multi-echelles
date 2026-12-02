# Décision : architecture électrique des vaisseaux

- **Date** : 2026-12-02
- **Statut** : acceptée (JF, 2026-12-02, validation explicite)
- **Concerne** : le prototype électrique [power.gd](../../tools/deck/power/power.gd) et une future spécification du noyau
- **Origine** : choix de JF de retenir l'architecture du prototype, sans valider ses valeurs numériques.

## 1. Décision

| Repère | Choix |
| --- | --- |
| EV1 | Le réacteur et son générateur alimentent un bus électrique principal. |
| EV2 | Les circuits du vaisseau sont séparés et protégés individuellement par des disjoncteurs. |
| EV3 | Une batterie alimente un bus de secours. La perte de l'alimentation principale provoque automatiquement le basculement vers ce secours. |
| EV4 | Les lumières d'urgence, dont les balises rouges au-dessus des portes, sont alimentées par le secours afin de rendre les portes repérables dans l'obscurité. |
| EV5 | Une panne n'est pas réparée automatiquement : le joueur doit déclencher les réparations. |

Statut des choix : **DÉCISION DE CONCEPTION**, sans source requise par JF.

## 2. Hors périmètre

Les valeurs de puissance, de capacité et d'autonomie, le nombre et la priorité des circuits de secours, les seuils de panne, le comportement lorsque la batterie est vide, le retour au bus principal et les actions détaillées de réparation ne sont pas validés. Les constantes du prototype ne deviennent pas des valeurs du monde.

## 3. Conséquences

- Le prototype `tools/deck/power/` illustre une architecture, pas un calibrage de jeu.
- Une spécification validée par JF est nécessaire avant tout code de production ; chaque exigence retenue devra avoir un test.
