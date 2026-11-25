# Validation du MCD par JF (2026-11-22) : relevé des réponses

Relevé établi par Claude à partir des réponses de JF aux séries de questions. Les vues finales (fichiers .mcd) font foi en cas d'écart.

Périmètre : tout le schéma actuel (15 entités, 25 associations) est validé maintenant.

## Série 1
- CONTRÔLER : un compte peut exister sans personnage (fin de lignée) → JOUEUR (0,1). Personnage (0,1) inchangé.
- DÉTENIR_DROITS : un personnage détient les droits sur un journal au plus → PERSONNAGE (0,1).
- Lecture de l'original : le détenteur des droits, à bord du vaisseau où se trouve l'original. Le commandant n'a pas de droit de lecture propre dans la tranche verticale.

## Série 2
- ÉQUIPAGE et ORGANISATION restent deux entités distinctes. Définition de JF : une organisation est une guilde, une fondation, un clan ou un groupe auquel le joueur (personnage) qui commande le vaisseau peut prêter allégeance. → nouvelle association d'allégeance (à préciser, série 3).
- APPARTENIR_ÉQUIPAGE : un personnage est membre d'un seul équipage à la fois → PERSONNAGE (0,1).
- EXPLOITER : un vaisseau peut exister sans équipage → VAISSEAU (0,1), inchangé.
- POSSÉDER_VAISSEAU : propriétaire = personnage ou organisation (exactement un des deux, comme l'auteur d'une entrée).

## Série 3
- Allégeance : prêtée par le commandant, elle engage le commandant et son équipage → association ÉQUIPAGE — ORGANISATION.
- Un équipage prête allégeance à une seule organisation à la fois → ÉQUIPAGE (0,1).
- Les organisations ont des statuts, comme l'équipage (conforme à gouvernance-statuts) → STATUTS régit un équipage ou une organisation (exactement un des deux).
- ~~Aucun lien direct entre un personnage qui ne commande pas et une organisation~~ Corrigé en série 4 : un membre d'équipage a le même lien que son commandant avec l'organisation, c'est-à-dire l'allégeance de son équipage. Lien déduit (personnage → équipage → organisation), pas d'association propre.

## Série 4
- Le commandant est membre de l'équipage qu'il commande.
- COMMANDER : un personnage peut commander plusieurs vaisseaux → PERSONNAGE (0,N), inchangé.
- Un vaisseau peut être sans commandant → VAISSEAU (0,1), inchangé.

## Série 5
- Chef d'une organisation : un personnage sans équipage (précisé en série 6).
- Un commandant peut commander des vaisseaux qui ne sont pas exploités par son équipage : COMMANDER reste indépendant d'EXPLOITER, sans contrainte entre eux.
- CAPTURER : les ravisseurs sont une organisation ou un équipage (exactement un des deux).
- Continuité de l'allégeance quand le commandant change : selon les statuts de l'équipage (règle, pas structure).

## Série 6
- Le chef d'une organisation peut ne pas appartenir à un équipage (sans obligation ni interdiction).
- Le chef d'une organisation exerce un mandat de même nature que l'autorité dans un équipage → DÉTENIR_AUTORITÉ porte sur un équipage ou une organisation (exactement un des deux) ; attributs fonction, durée.
- Un personnage exerce une seule fonction d'autorité à la fois → PERSONNAGE (0,1) dans DÉTENIR_AUTORITÉ.
- Titulaires : un seul chef par équipage ou organisation ; plusieurs intérimaires possibles. Contrainte d'intégrité par fonction (non dessinable en MCD : à tester dans le noyau).

## Série 7
- Commander un vaisseau est une fonction d'autorité au sens des statuts ; elle compte dans la limite d'une seule fonction par personnage (un commandant ne peut pas être aussi chef d'un clan). Tension avec la série 5 (commandement d'un vaisseau non exploité par son équipage) : clarifiée en série 8.
- PANNEAU remplacé par une entité INTERFACE générique (panneau, terminal, porte, borne), conforme à acces-interfaces-topologie.
- Position d'un vaisseau en vol : à trancher avec la navigation (hors MCD actuel). AMARRER inchangé.
- SE_TROUVER : un personnage est toujours dans exactement un lieu → (1,1), inchangé.

## Série 8
- Le commandement est conféré par le propriétaire du vaisseau (selon ses statuts si c'est une organisation ; par le personnage lui-même s'il est propriétaire). COMMANDER reste une association personnage–vaisseau ; contrainte d'exclusion entre COMMANDER et DÉTENIR_AUTORITÉ (une seule fonction par personnage, le commandement d'un ou plusieurs vaisseaux comptant pour une).
- La prise d'interface du robot est une INTERFACE du modèle (rattachée au robot).
- Liaison INTERFACE–INTERFACE en graphe (0,N de chaque côté) ; l'accès suit un chemin d'interfaces reliées, calculé par le moteur.
- Lecture du journal : se trouver dans le lieu d'une interface reliée au journal suffit ; pas d'association personnage–interface.

## Série 9
- SERVIR_JOURNAL : robot (1,1), journal (0,1).
- COPIE supprimée : la copie du robot est toujours celle du journal qu'il sert ; la date de dernière synchronisation devient un attribut de SERVIR_JOURNAL.
- ANNOTER : seul un personnage annote → association auteur ANNOTATION–PERSONNAGE ; l'attribut « auteur » d'ANNOTATION disparaît.
- PLACER_ORIGINAL : un vaisseau abrite au plus un original → VAISSEAU (0,1). Le journal secret (C5) devra se trouver ailleurs.

## Série 10
- PORTER_MÉMOIRE : un module de mémoire peut exister hors de tout robot → MÉMOIRE (0,1).
- Position du robot : dans un lieu, comme un personnage ; « avec le capitaine » = même lieu. AUPRÈS_DE supprimée.
- EXPLOITER : un équipage exploite un seul vaisseau à la fois → ÉQUIPAGE (0,1).
- PIÈCE : rattachée au journal → PIÈCE (1,1), JOURNAL (0,N). Q7 tranchée pour le rattachement.

## Série 11
- APPARTENIR_ÉQUIPAGE : un équipage a au moins un membre → ÉQUIPAGE (1,N), inchangé. Un équipage qui perd son dernier membre est dissous (fait à nommer).
- Module de mémoire hors robot : il se trouve dans un lieu. Un module est soit dans un robot, soit dans un lieu (exactement un des deux).
- Un robot se trouve toujours dans exactement un lieu → ROBOT (1,1).
- Une pièce déclarative est immuable : une nouvelle pièce remplace l'ancienne, l'historique reste.

## Validation des vues (série 12)
- Vue 1 (personnes et organisations) : « a l'air correct » (validation provisoire).
- Vue 2 (vaisseau) : incomplète. Manquent la position en vol (coordonnées, « piège »), les équipements et leur état de fonctionnement, etc. → sources : systemes-vaisseau, mel-et-depart, identite-vaisseau, materiaux-et-reparations.
- Vue 3 (lieux et interfaces) : validée.
- Vue 4 (journal et robot) : incomplète. Manquent les types d'annotation et leur provenance (pannes d'un équipement, manifeste passagers…). JB : « chaque entrée porte son auteur (joueur, robot, autre) ».

## Série 13 (vue 2)
- Position en vol : trajectoire en segments créés par des faits (départ, poussée, arrivée) ; la position à un instant est calculée par le moteur, jamais stockée par tick. Lien avec entites.md J1 à J5 (transit entre régions), toujours ouvertes.
- État d'un équipement : « un seul état » — en tension avec systemes-vaisseau §3 (acceptée : état réel caché, état perçu). Clarifié en série 14.
- SYSTÈME et COMPOSANT : deux niveaux, conformes à systemes-vaisseau §1.
- TYPE_DE_VAISSEAU : maintenant. MEL (référence et propre au vaisseau) : plus tard, avec la règle de départ.

## Série 14
- État d'un équipement : le MCD porte l'état réel seul (sur le composant). L'état perçu est une croyance datée, gérée par le modèle des connaissances (A8). Conforme à systemes-vaisseau §3, aucune décision à modifier.
- Consommables et pièces détachées : plus tard (règles de maintenance et de commerce).
- Alarmes (alarme, précaution, information) : dans le MCD maintenant.
- Pannes, manifeste, etc. dans le journal : entrées typées (catégorie). L'annotation reste une note d'un personnage.

## Série 15
- Auteur d'une entrée : seuls le personnage (joueur) et le robot écrivent dans le journal, jamais un autre. Contredit JB (« joueur, robot, autre ») : JB est à modifier sur ce point (procédure /changer-decision).
- État : un seul état par composant (l'état réel). Pour le joueur, cet état devient par définition une croyance (modèle des connaissances). Pas de lien « capteur déclencheur » pour l'instant ; la distinction pourra être compliquée plus tard. Compatible avec systemes-vaisseau §3 (un instrument en panne est un composant dans un état de panne ; la croyance qui en découle peut être fausse).
- Composant : peut changer de vaisseau dès maintenant (démonté, récupéré, revendu) → un composant est dans un système ou dans un lieu (exactement l'un des deux), comme le module de mémoire.
- Trajectoire : JF demande des pistes et leurs conséquences (série 16).

## Série 16
- Trajectoire : piste C. Le segment ne porte que ses paramètres (tick de début, état cinématique, manœuvre). Les lieux sont dans les faits de départ et d'arrivée ; la destination annoncée est une pièce du journal (plan de vol). Déclaré et réel séparés.

## Série 17 (validation des vues)
- Vue 2b (types, systèmes, composants à état unique, composant dans un système ou un lieu, alarmes, segments) : validée.
- Vue 4 (entrées avec catégorie, auteur personnage ou robot seulement, annotations d'un personnage, pièces dont le plan de vol) : validée.
- Vue 2a : « manque la partie en vol » (précisé en série 18).
- Vue 1 : doute sur les contraintes qu'une organisation impose à un lieu (station contrôlée par une guilde marchande : documents exigés, codes d'accès, marchandises interdites, modèles de robot interdits). → juridiction (OC 6, Q12) à modéliser (série 18).

## Série 18
- Règles d'un lieu : plusieurs niveaux. Une organisation contrôle un lieu (CONTRÔLER_LIEU, distinct de la propriété) ; les lieux sont imbriqués (CONTENIR_LIEU) et les règles des lieux englobants s'appliquent aux lieux contenus (cumul). Résolution des conflits entre niveaux : règle de jeu à venir, non structurelle.
- RÈGLEMENT : entité édictée par une organisation, applicable à un ou plusieurs lieux ; type et paramètres en données (document exigé, code d'accès, marchandise interdite, modèle de robot interdit…). Nouvelle vue 5 (juridiction), pour ne pas modifier les vues 1 et 3 déjà validées.
- Vue 5 (juridiction) : validée.

## Série 19
- Allégeance personnelle : tout personnage (PNJ compris) peut prêter allégeance à une organisation, une seule à la fois. Elle doit concorder avec l'allégeance de son équipage si celui-ci en a une (contrainte à tester). PRÊTER_ALLÉGEANCE devient PRÊTER_ALLÉGEANCE_ÉQUIPAGE ; ajout de PRÊTER_ALLÉGEANCE_PERSONNAGE.
- Statut « amarré ou en vol » rendu visible : association EN_VOL vaisseau–segment en cours (0,1 de chaque côté) ; contrainte : amarré ou en vol, exactement l'un des deux. Le lien est maintenu par le moteur à partir des faits de mouvement (vue de lecture).

## Série 20 (validation finale)
- Vues 1, 2a, 2b, 3, 4, 5 : validées par JF.

## Série 21 (2026-11-25)
Choix de JF du 2026-11-25, consignés dans la décision proposée `2026-11-25-statuts-propriete-consequences.md` :
- Vue 1 : RÉGIR_ÉQUIPAGE supprimée ; les statuts ne régissent plus que des organisations.
- Vue 5, renommée « propriété des lieux » (`5-propriete-des-lieux.mcd`) : CONTRÔLER_LIEU, ÉDICTER, RÈGLEMENT et S_APPLIQUER supprimés ; CONTENIR_LIEU conservée ; POSSÉDER_LIEU_PAR_PERSONNAGE et POSSÉDER_LIEU_PAR_ORGANISATION ajoutées (01 LIEU, 0N de l'autre côté).
- Règle : un lieu a au plus un propriétaire (personnage ou organisation, jamais les deux). Le lieu sans propriétaire est la question ouverte Q1. Le lieu constitué par un vaisseau n'a pas de lien propre : son propriétaire est celui du vaisseau (vue 2a). Les statuts applicables se déduisent du propriétaire, de l'affiliation et de l'imbrication ; le niveau supérieur l'emporte en cas de conflit.
- Les anciennes séries 17 et 18 (règlement édicté, contrôle d'un lieu) sont remplacées sur ces points.
