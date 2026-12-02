# Équipage du vaisseau dans la vue de connexion

- Statut : périmètre révisé et décision associée acceptés par JF le 2026-12-02 dans `docs/decisions/2026-12-02-commandement-equipage-embarquement.md`
- Date : 2026-12-01

## Contrat

Le compte authentifié détermine le personnage contrôlé. Chaque joueur commande un seul vaisseau ; il peut visiter un autre vaisseau sans changer ce lien. La requête `vessel` résout le vaisseau dont le personnage occupe actuellement le lieu, et non celui qu'il commande.

Chaque vaisseau a un équipage unique. Celui d'un vaisseau commandé par un joueur comprend le personnage commandant et zéro ou plusieurs PNJ embauchés. Le joueur peut donner des ordres aux PNJ qu'il a embauchés. Un PNJ ne peut appartenir qu'à un équipage à la fois et doit quitter son équipage avant d'être embauché ailleurs.

La liste `crew` contient l’identifiant stable, le nom et le rôle déclaré, s’il existe, de chaque membre de l’équipage présent à bord. Le personnage contrôlé y figure s’il est membre de l’équipage du vaisseau et présent. Passagers et visiteurs sont exclus, même s’ils se trouvent à bord ; un membre d’équipage absent est également exclu.

## Essai

Une connexion authentifie un compte et donc un seul personnage. Ce personnage demande `vessel` ; la réponse contient uniquement le vaisseau où il se trouve et les membres de l'équipage présents à bord. En visite, le personnage voit le vaisseau visité sans en devenir commandant et n'apparaît pas dans la liste de son équipage. Un passager, un visiteur et un équipier absent éprouvent les exclusions. Des sessions distinctes peuvent être testées séparément, chacune avec sa propre clé et sa propre vue.

Le client Godot n’accepte qu’une clé par lancement et ne propose aucun sélecteur de profils. La réponse de la vue fournit la liste de l’équipage présent, sans passagers ni visiteurs. Le placement visuel de cette liste dans l'interface n'est pas fixé par ce contrat. Si la connexion échoue, l’écran affiche le motif et n’affiche aucune donnée du vaisseau précédent.
