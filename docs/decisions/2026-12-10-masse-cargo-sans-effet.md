# Décision proposée : la masse de la cargaison est sans effet sur le vol

- **Date** : 2026-12-10
- **Statut** : proposée ; seul JF peut la passer au statut acceptée
- **Origine** : arbitrage A8 de `docs/decisions/2026-12-10-jalon-commerce.md`.

## Décision

Exception physique, **provisoire** : la masse de la cargaison est calculée et affichée, mais elle
n'entre pas dans la masse utilisée par le calcul du vol (poussée rapportée à la masse). La masse à
vide et le carburant y restent.

- Phénomène qui la remplacera : la masse réelle de la cargaison dans la dynamique du vol.
- Marquage : champ `provisoire` dans les données, étiquette `@simplification` dans le `.feature`.
- Portée : la seule masse de la cargaison ; aucune autre exception physique n'en découle.
