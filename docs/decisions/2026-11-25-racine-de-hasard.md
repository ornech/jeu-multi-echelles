# Décision : « graine » désigne le mécanisme ; le générateur devient « racine de hasard »

- **Date** : 2026-11-25
- **Statut** : proposée
- **Précise** : `2026-11-23-mecanisme-graines.md`, `2026-11-25-graines-plan-et-executants.md`, `2026-11-21-hasard-ordre-et-identifiants.md`
- **Origine** : choix de JF, 2026-11-25 (« Q-G1 A », « Q-G2 oui »)
- **Raison** : le mot « graine » désignait deux choses : la valeur initiale du hasard à compteur (glossaire : `Seed`) et le mécanisme de suite d'actions autonome. JF retient le second sens.

## Décision

1. **Graine** : le mécanisme d'une suite d'actions autonome qui suit un plan d'étapes et interagit avec le monde.
2. **Racine de hasard** (`RandomRoot`) : la valeur initiale du hasard à compteur, consignée dans l'en-tête du FactLog.
3. Dans les décisions déjà acceptées, « graine » au sens du générateur se lit « racine de hasard ». Ces décisions ne sont pas réécrites.
4. Renommage fait dans les spécifications, le glossaire, `CLAUDE.md`, `.claude/rules/noyau.md`, l'architecture et les scénarios `.feature` validés (accord de JF) ainsi que les étapes de `crates/g1_bench/tests/acceptance.rs`.
5. Non fait : les identifiants du code (`seed`…) et les clés de données de test. Leur renommage sera fait quand ce code sera touché pour une autre exigence.
