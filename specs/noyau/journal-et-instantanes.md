# Composant du noyau : journal et instantanés

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Conserver l'histoire du monde sous forme de faits immuables, horodatés, chaînés et versionnés, un journal par région ; permettre le rejeu complet et le rejeu depuis un instantané avec le même résultat ; consigner séparément les faits de sécurité, hors rejeu. L'état du monde est une conséquence du journal, jamais sa source.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A6 journal, rejeu, instantané | architecture §5, §12 | `docs/decisions/2026-11-20-format-des-faits.md` |
| Faits `system` et `admin`, journal de sécurité | architecture §5, §7 | `docs/decisions/2026-11-20-faits-systeme-et-securite.md` |
| Le canal transporte des faits, jamais des coefficients | CLAUDE.md, architecture §5 | `docs/decisions/2026-11-20-format-des-faits.md` |
| Régions et bulles (un journal par région) | architecture §7 | `docs/decisions/2026-11-20-regions-et-bulles.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | fait proposé | enveloppe du format v1 : émetteur, genre, temps du monde, tick local, charge utile, version de schéma |
| entrée | graine | consignée au démarrage pour le rejeu (voir Q3) |
| entrée | demande d'instantané | région, tick |
| sortie | fait inscrit | identifiant `<région>-t<tick>-<ordre>`, condensat du précédent (`prev_hash`) |
| sortie | lecture | faits d'une région dans un intervalle, après montée de version (upcasting) |
| sortie | instantané | état d'une région à un tick, avec le condensat du dernier fait pris en compte |
| sortie | rejeu | état reconstruit, comparable par empreinte |

Format fixé par décision : JSON canonique (UTF-8, clés triées, entiers seulement), SHA-256, faits immuables, une correction est un fait de compensation.

## 4. Invariants

- **JI-I1** Un fait inscrit n'est jamais modifié ni supprimé.
- **JI-I2** Chaque fait désigne le condensat du fait précédent de sa région ; toute altération rompt la chaîne.
- **JI-I3** La sérialisation est canonique : un même fait donne les mêmes octets sur toute plate-forme.
- **JI-I4** Le rejeu n'utilise que le journal, la graine et les données de règles ; ni horloge, ni état externe.
- **JI-I5** Seul l'émetteur autorisé par le genre d'un fait peut l'inscrire (`system` : moteur du monde, passerelle de sessions ou validateur selon le fait ; `admin` : signé).
- **JI-I6** Les faits de sécurité ne sont pas dans le journal rejoué.
- **JI-I7** Un fait d'une version ancienne est lu sans réécriture du stockage.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature |
| --- | --- | --- | --- |
| JI-T01 | JI-I3 | Pour 1 000 faits tirés au hasard, deux sérialisations donnent les mêmes octets, y compris après permutation de l'ordre des clés d'entrée. | propriété |
| JI-T02 | JI-I2 | Altérer un octet d'un fait quelconque d'un journal de N graines est détecté par la vérification de chaîne, en désignant ce fait. | propriété |
| JI-T03 | JI-I1 | Toute tentative de modifier ou supprimer un fait inscrit est refusée et le journal reste identique. | négatif |
| JI-T04 | G1 « même graine = même journal » | Deux exécutions de même graine d'un monde jouet sur N graines produisent des journaux identiques octet par octet. | porte |
| JI-T05 | G1 « rejeu complet » | Le rejeu complet d'un journal de N graines reproduit l'état final de la génération, au même condensat d'état. | porte |
| JI-T06 | G1 « rejeu depuis instantané » | Pour N graines et plusieurs ticks d'instantané tirés au hasard, rejeu depuis l'instantané puis suite du journal donne le même état final que le rejeu complet. | porte, métamorphique |
| JI-T07 | JI-I4 | Le rejeu avec horloge système falsifiée et ordre de lecture de fichiers perturbé donne le même état. | métamorphique |
| JI-T08 | JI-I7 | Un journal écrit en version v1 est lu après ajout d'une version v2 du schéma, et le rejeu donne le même état qu'avant. | propriété |
| JI-T09 | JI-I5 | Un fait `system` de genre bulle proposé par un émetteur non autorisé est refusé et inscrit au journal de sécurité. | négatif |
| JI-T10 | JI-I6 | Le rejeu d'un monde avec ou sans journal de sécurité donne le même état. | métamorphique |
| JI-T11 | format | L'identifiant d'un fait respecte `<région>-t<tick 15 caractères>-<ordre 4 caractères>` et les identifiants d'une région sont strictement croissants. | propriété |
| JI-T12 | rejeu et bulles | Le rejeu d'un journal contenant ouverture, vie et fermeture d'une bulle reproduit l'état, sans émettre de nouveau fait `system`. | propriété |
| JI-T13 | banc G1 | Le rejeu complet de 100 000 entités sur 10 ans du monde ne dépasse pas la durée de génération, et le rejeu depuis un instantané d'un mois ne dépasse pas 1 minute, sur la machine de référence (Q5). | porte, performance |

## 6. Cas limites

- Journal vide ; instantané au tick 0 ; instantané au dernier tick ; deux faits au même tick (ordre) ; plus de 9 999 faits dans un tick (dépassement des 4 caractères d'ordre).
- Fait dont la charge utile contient un flottant ou une chaîne non normalisée : refusé.
- Instantané pris au milieu d'une bulle ouverte.
- Fait de compensation visant un fait déjà archivé.
- Archivage de faits anciens : la chaîne doit rester vérifiable après archivage.

## 7. Questions ouvertes

- **Q1** Ordre d'évaluation et d'inscription à l'intérieur d'un tick (numéro d'ordre de l'identifiant) : par quelle règle déterministe ? Bloque JI-T04, JI-T11.
- **Q2** Contenu d'un instantané : état seul, ou aussi compteurs de ticks des bulles, tirages en attente, variables paresseuses ? Quelle empreinte d'état (condensat de quelle sérialisation) ? Bloque JI-T05, JI-T06.
- **Q3** Par quel fait la graine est-elle consignée ? Est-ce un fait `system` non prévu par la décision actuelle ? Bloque le rejeu autonome.
- **Q4** Fréquence des instantanés (par tick, par durée du monde, sur demande) : non décidée. Bloque JI-T13.
- **Q5** Machine de référence du banc (G1) : à nommer par JF. Les seuils de 1 h, de 1 minute et du rapport rejeu/génération sont des hypothèses de travail.
- **Q6** Les faits d'une bulle sont-ils dans le journal de la région qui la contient (une seule région par bulle) avec leur tick local ? Comment l'ordre entre tick de bulle et tick de région est-il fixé ? Bloque JI-T12.
- **Q7** Dépassement de 4 caractères d'ordre dans un tick : refus ou élargissement du format ? Bloque le cas limite.
- **Q8** Règle d'archivage (durée, support) et vérification d'une chaîne archivée : non décidées ; hors phase 1 sauf avis contraire.
- **Q9** Resynchronisation d'un compte local resté hors couverture (cas C1, question 4) : quelle règle dans le journal ? Bloque l'extension des tests de rejeu à ce cas.
- **Q10** Choix entre journal par région seul et structure de condensat de type arbre pour la vérification de chaîne ([@rfc6962] en évoque une) : non décidé.

## 8. Sources

- Versionnage d'événements et upcasting : [@young2017versioning] (statut `a-verifier` ; pages à préciser).
- Enveloppe d'événement : [@cloudevents2019spec] (page à préciser).
- Journal vérifiable par condensats : [@rfc6962] (section à préciser).
- Simulation répartie et rejeu : [@jefferson1985virtual] (pages à préciser).
- Nul besoin de source de jeu : composant technique.
