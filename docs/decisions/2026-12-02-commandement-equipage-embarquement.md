# Décision acceptée : commandement, équipage et embarquement

- **Date** : 2026-12-02
- **Statut** : acceptée par JF le 2026-12-02
- **Modifie** : `2026-11-22-rattachements-tranche-verticale.md` (commandement et lien équipage–vaisseau)
- **Concerne** : `specs/noyau/mcd/`, `specs/noyau/mcd-tranche-verticale.md`, `specs/noyau/vue-du-vaisseau.md`, `specs/noyau/vue-equipage.md`
- **Origine** : clarification de JF du 2026-12-02 et réponses aux questions fermées du même jour

## 1. Décisions de conception

1. Un joueur contrôle un seul personnage. Ce personnage commande un seul vaisseau. Le commandement est un lien distinct du lieu où se trouve le personnage : il peut visiter un autre vaisseau sans perdre le commandement du sien.
2. Chaque vaisseau est exploité par un seul équipage, et chaque équipage exploite un seul vaisseau. L'équipage du vaisseau commandé par un joueur comprend le personnage commandant et zéro ou plusieurs PNJ embauchés par ce joueur.
3. Un PNJ ne peut appartenir qu'à un seul équipage à la fois. Il doit quitter son équipage avant d'être embauché sur un autre vaisseau. Le joueur peut donner des ordres aux PNJ qu'il a embauchés ; cela ne préjuge pas de leur obéissance.
4. Les portes ouvertes à quai rendent l'accès matériel possible, mais ne remplacent pas l'autorisation du commandant. Un transport de passagers doit être planifié pour que ses passagers embarquent. Un joueur visiteur peut entrer à bord avec l'autorisation du commandant.
5. Au départ, toute personne qui n'est pas autorisée à rester à bord est déposée automatiquement sur le quai. Les moyens supplémentaires contre l'anti-jeu (éjection, fermeture des portes ou autre) ne sont pas tranchés ici.
6. La vue `vessel` montre le vaisseau dont le personnage occupe le lieu, et non celui qu'il commande. Lors d'une visite, elle montre donc le vaisseau visité. Elle expose l'équipage présent à bord, mais ni les passagers ni les visiteurs.

Ces choix sont des **DÉCISIONS DE CONCEPTION**, sans source externe, selon la réponse de JF du 2026-12-02. Ils ne constituent pas une règle de comportement des PNJ : leurs réactions aux ordres restent déterminées par leurs intérêts et leurs croyances.

## 2. Portée non tranchée

- Les conditions précises d'autorisation d'un passager ou d'un visiteur de rester à bord pendant un départ, et la révocation d'une autorisation.
- Les procédures d'éjection et de fermeture des portes contre l'anti-jeu.
- La composition des équipages des vaisseaux qui ne sont pas commandés par un joueur.
- Le canal permettant au commandant de donner des ordres lorsqu'il se trouve ailleurs.

Les contrats de vue et le MCD peuvent être préparés en conséquence ; les faits d'embarquement, de débarquement et de déplacement restent à spécifier avant tout code.
