# Décision proposée : bloc B9, état local du client

- **Date** : 2026-12-12
- **Statut** : proposée (par Claude, sur demande de JF le 2026-12-12 : « B9 à créer ») ; seul JF la passe à « acceptée »
- **Complète** : `docs/decisions/2026-12-10-jalon-commerce.md` (A2 : une spécification par bloc B1 à B8 ; A9 : ordre de travail). Cette décision n'est pas modifiée.
- **Modifie** : `docs/feuille-de-route.md` (phase 3 bis : neuf blocs)

## Contexte

Les blocs B1 à B8 couvrent le parcours commercial. Les défauts constatés à bord (caisse reposée à un autre emplacement, personnage téléporté quand le serveur répond tard) montrent que le client doit tenir ce qu'il fait même si le serveur est lent, saturé ou coupé. JF a demandé une étude pour un fichier local du client ; il en fait un bloc du jalon.

## Décision proposée

| Id | Sujet | Contenu |
|---|---|---|
| A1 | Nouveau bloc | B9, « état local du client » : dernière vue reçue et intentions non confirmées, conservées dans un fichier local et renvoyées à la reconnexion. Spécification : `specs/noyau/etat-local-du-client.md` |
| A2 | Frontière | Aucun changement de `docs/decisions/2026-11-20-frontiere-client.md` : le serveur reste seul juge des faits du monde et seul à écrire dans le FactLog ; le fichier ne contient que la réalité du client |
| A3 | Ordre | B9 vient après B8 ; une spécification validée par JF avant tout code |
