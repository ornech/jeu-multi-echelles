# Décision : faits système, administratifs et rejets de sécurité

- **Date** : 2026-11-20
- **Statut** : proposée
- **Modifierait** : `2026-11-20-format-des-faits.md` (kinds, émetteurs)
- **Concerne** : exigence A6 ; `2026-11-20-authentification.md` ; `2026-11-20-deconnexion.md` ; cas C1 (Q2), C8 (Q3), C9, C10 (Q2), C11 (Q1, Q7)
- **Origine** : revue des cas C1 à C11

## 1. Problème

Le format des faits limite `system` aux horloges et instantanés et interdit au système d'émettre des faits `world`. Cinq besoins n'y trouvent pas de place : ouverture, fermeture et propriété des bulles ; connexion et déconnexion d'un personnage ; changement de rattachement compte-personnage ; choc exogène d'une fixture ; rejet d'une intention pour défaut de session ou de preuve.

## 2. Proposition

- **Mécanique de simulation** : `bubble.opened`, `bubble.closed`, `bubble.ownership_changed` sont des faits `system`, émis par le moteur du monde, `executor` et `orderer` nuls. Ils sont indispensables au rejeu (A6) car ils déterminent qui possède quelle entité.
- **Entrées externes** : `character.connection_changed` est un fait `system`, émis par une nouvelle entité émettrice, la **passerelle de sessions**, qui n'a le droit d'émettre que ce type. Une entrée non déterministe doit être dans le journal pour que le rejeu la reproduise. Le fait ne porte aucun identifiant de compte, de session ni d'appareil (C4-T14, C8-T11).
- **Rattachement** : `control.reassigned` est un fait `system`, émis par le validateur d'intentions à l'issue d'une intention validée de transmission ; `causation_id` renvoie à l'intention. Il ne porte que des identifiants de personnages.
- **Choc exogène en fixture** : fait `admin`, signé par l'identité du banc d'essai, écrit au démarrage de l'exécution. En exploitation, un choc vient d'une règle sourcée : fait `world` émis par le moteur du monde avec `produced_by` = la règle.
- **Rejets de sécurité** : un rejet pour défaut d'authentification n'est pas une action du jeu. Il va dans un **journal de sécurité** séparé, hors rejeu, qui peut porter des identifiants de session ; il n'entre jamais dans le journal des faits. Un rejet pour règle du jeu reste un fait `world` `action.failed`.

## 3. Conséquences

- `x-kinds` et `x-emitters` des schémas concernés à écrire en phase 3 ; test d'émission négatif pour chaque nouvel émetteur.
- La règle « le système n'émet pas de fait `world` » reste intacte.
- C8-T08 et C8-T09 vérifient le journal de sécurité, pas le journal des faits.
