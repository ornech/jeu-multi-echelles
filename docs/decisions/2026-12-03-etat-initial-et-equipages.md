# Décision proposée : état initial et équipages des vaisseaux

- **Date** : 2026-12-03
- **Statut** : remplacée par `2026-12-03-etat-zero-du-monde.md`
- **Remplace, à l'acceptation** : `2026-12-02-creation-de-vaisseaux-sans-amarrage.md`
- **Concerne** : `2026-11-22-le-vaisseau-cite-son-lieu.md`, `2026-12-02-commandement-equipage-embarquement.md`, `specs/noyau/journal-et-instantanes.md`, `specs/noyau/classes-et-prereglages.md`
- **Origine** : demandes et réponses de JF du 2026-12-03 : 1A, 2A, 3A

## 1. Raison du changement

JF demande que l'existence d'un objet initial ne dépende pas de l'acceptation d'un fait de création. Le contrôle doit porter sur sa capacité à participer aux échanges de faits. Il demande aussi d'utiliser l'effectif indiqué par la fiche de classe pour affecter les équipages.

## 2. Décision proposée

1. Les objets initiaux sont chargés directement dans l'état initial, sans fait de création obligatoire. Le chargement et sa vérification ne se réduisent pas à l'acceptation de faits de création : ils vérifient que les objets peuvent participer aux échanges de faits.
2. Un objet peut provoquer un événement ; le moteur enregistre le fait correspondant. Les acteurs continuent à émettre des intentions, pas à enregistrer directement des faits.
3. Pour les vaisseaux du monde de départ, l'effectif initial de l'équipage est le minimum indiqué dans la fiche de leur classe, sauf effectif déjà validé. En particulier, les équipages indépendants conservent leurs six membres.
4. Les autres dispositions de `2026-12-02-creation-de-vaisseaux-sans-amarrage.md` sont conservées : notamment, un vaisseau initial peut être sans quai ni trajectoire, avec un repère approximatif provisoire, et son immatriculation unique sert de nom initial. Son lieu intérieur reste distinct du repère extérieur.

## 3. Conséquences et points à préciser

- L'état initial et le rejeu doivent être définis ensemble : il faut retrouver le même état après redémarrage ou rejeu, sans supposer de fait de création initial. Leur représentation, leur conservation et leur vérification restent à spécifier.
- La création ultérieure d'objets pendant la vie du monde et la compatibilité des faits déjà enregistrés restent à préciser ; ce choix ne les supprime pas implicitement.
- L'affectation doit utiliser les fiches de classe et les personnes disponibles, sans créer d'habitants supplémentaires. Les modalités de répartition des classes, des métiers et des membres entre vaisseaux restent à préciser.
- Les spécifications et scénarios concernés devront être révisés et validés avant leur mise en œuvre. Un scénario validé ne sera pas modifié sans l'accord explicite de JF.
- Tant que cette proposition n'est pas acceptée, la décision antérieure conserve son statut.
