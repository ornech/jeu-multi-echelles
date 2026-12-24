# Incidents du port et passants anonymes

- Statut : choix de JF confirmés le 2026-12-15 pour le premier scénario ; nombre total des passants délégué à l'implémentation après vérification du scénario.
- Portée : premier incrément dans les ports déjà dotés de policiers. Les autres lieux conservent la réponse de leur propre autorité.
- S'appuie sur : `policiers-visibles-du-port.md`, `consequences-locales-du-tir.md`, `controle-des-lieux-du-depart.md` et la décision `2026-11-20-etablissements.md`.

## Objet

Un passant anonyme est une manifestation locale d'une cohorte, sans fiche de personnage persistante. Un tir qui le tue retire un habitant à cette cohorte et laisse une victime visible sur le lieu. Le serveur conserve immédiatement le bilan anonyme local afin que les joueurs présents voient le même incident, même après une déconnexion. Le fait qu'il connaisse ce bilan ne signifie pas que les policiers le connaissent.

## Choix déjà confirmés

1. Le coup de feu peut alerter les policiers du lieu, qui se déplacent vers l'incident. Ils ne connaissent pas automatiquement le tireur, ni le nombre de victimes.
2. À leur arrivée, ils constatent les victimes visibles et produisent un rapport indiquant notamment leur nombre. Ce rapport est le point où leur organisation apprend les morts ; il ne crée pas rétroactivement les morts.
3. Si une personne armée est encore sur place, les agents lui ordonnent de poser son arme. Sa seule présence ne prouve pas qu'elle a tiré. Correction demandée par JF le 2026-12-15 : le signalement attribue le tir à son auteur pour ce premier essai. Les agents conservent cette cible après rangement ; ranger l’arme avec G arrête les tirs. L'approche et le menottage suivent la règle de maîtrise par le combat validée par JF le 17 décembre (`accueil-commercial-police-et-ambiance.md`). Les agents somment à 0, 5 et 10 secondes réelles ; ils ouvrent le feu à 15 secondes réelles si la personne reste armée et n'est pas maîtrisée. S'ils essuient un tir, la riposte suit aussi les règles d'engagement existantes.
4. Une absence de service de police ne fait pas apparaître de policiers. L'autorité du lieu et sa réponse locale restent des données, sans règle universelle applicable à toutes les factions.
5. Les passants encore vivants qui perçoivent les coups de feu s'éloignent de leur origine perçue et quittent la pièce. Ils ne continuent pas leur promenade près de l'incident. Ils ne reçoivent pas l'identité réelle du tireur sans l'avoir reconnue ; leur fuite peut commencer sans cette identification.
6. Le premier essai fait apparaître six passants dans le hall. Le corps d'un passant mort reste visible cinq minutes réelles avant de disparaître. Ces valeurs sont des choix fictifs de conception pour le premier incrément ; elles appartiennent aux données du monde, pas au code du client.
   Après vérification du premier essai, le peuplement retenu est de six passants dans le hall et un passant par quai dans les galeries. Les 50 ports ont ainsi de 9 à 26 passants chacun, pour 629 au total. Les mines reportées n'en ont aucun dans cet incrément. Le plan numérote leurs emplacements ; un changement du nombre de quais ajuste le peuplement sans modifier le client.
7. Pendant ce premier essai, le client annonce au serveur la pièce et la position approximative du personnage dans le port. Le serveur vérifie qu'elles appartiennent au plan et que les déplacements annoncés suivent ses accès. Ce contrat est provisoire : une simulation de position autoritaire le remplacera. La position du corps et l'origine du tir sont validées dans la même station.
8. Les tirs policiers diminuent les trois points de vie actuels du personnage contrôlé. À zéro, il meurt et perd le contrôle. Le mécanisme de reprise d'un personnage mort sera spécifié séparément ; une reconnexion ne le ressuscite pas.

## Frontière des responsabilités

- Client : dessine les passants, les victimes, les policiers et leurs mouvements ; transmet les gestes du joueur et les observations locales que le serveur ne peut pas encore calculer géométriquement.
- Serveur : valide le lieu et la cible annoncés pour une touche, conserve le bilan des victimes anonymes et l'effectif de la cohorte, décide quels policiers ont été alertés, où ils se déplacent et ce qu'ils apprennent au constat. Les faits gardent l'ordre du tir, de la mort, de l'observation et du rapport.
- PNJ : leur réaction est une décision fondée sur ce qu'ils ont entendu ou vu. La vérité du serveur ne leur est pas transmise sans observation.

## Premier scénario à rendre jouable

Dans un port avec police, un joueur tire dans le hall et tue un passant. Les autres passants qui perçoivent le tir s'éloignent de son origine et quittent le hall. Deux joueurs présents voient la victime et le même effectif vivant. Le policier alerté se déplace vers le hall, constate la victime et produit un rapport avec une victime anonyme. Si le tireur est encore là, armé, l'agent le somme de ranger son arme avec G ; il répète sa sommation jusqu'à trois fois avant de tirer si le refus persiste. Après reconnexion, le bilan du monde et le rapport restent les mêmes. Dans un lieu sans police, ce scénario n'invente aucune patrouille.

## Paramètres et contrôles du scénario

1. Un tir alerte la pièce où il est perçu et les pièces qui communiquent directement avec elle. Le premier incrément n'étend pas ce son à tout le port. Une caméra peut constituer une source distincte lorsque le lieu en possède une.
2. La pièce et la position approximative du joueur sont annoncées provisoirement par le client avec contrôle du plan et des déplacements. La validation géométrique complète de la trajectoire reste ultérieure.
3. Les sommations sont espacées de cinq secondes réelles et le tir suit à quinze secondes réelles si l'arme reste sortie. Le serveur doit connaître l'état de cette arme pour établir l'obéissance.
4. Les six passants du hall, le passant par quai et les cinq minutes réelles de présence des corps sont des valeurs du monde déclarées dans la recette des lieux. La durée réelle est convertie avec les paramètres temporels du monde.
5. Les tirs policiers utilisent les trois points de vie existants du joueur. À zéro, il meurt et perd le contrôle ; la reprise du personnage reste hors de ce premier scénario.
6. La fuite doit emprunter une issue praticable qui éloigne le passant de l'origine perçue du tir. Si toutes les issues sont bloquées, le passant se met à couvert aussi loin que possible de cette origine ; aucune traversée de mur n'est autorisée.

## Garanties visées

| Repère | Garantie |
| --- | --- |
| IP-T01 | Deux clients et une reconnexion voient le même bilan de victimes anonymes ; l'effectif de la cohorte diminue une seule fois par mort acceptée. |
| IP-T02 | Un coup de feu connu du serveur ne donne pas aux policiers la connaissance automatique des morts ou du tireur. |
| IP-T03 | Le rapport des policiers suit leur arrivée et compte les victimes constatées, sans les créer. |
| IP-T04 | Une personne armée présente reçoit au plus trois sommations ; le refus établi à la troisième déclenche le tir des agents, et ranger l'arme avec G l'empêche. |
| IP-T05 | Aucun policier n'est mobilisé dans un lieu qui n'en possède pas. |
| IP-T06 | Après un tir perçu, les passants vivants quittent la pièce par une issue praticable en s'éloignant de sa provenance ; ils ne poursuivent pas leur promenade près du tireur. |
| IP-T07 | Si toutes les issues de la pièce sont bloquées, les passants prennent couvert du côté opposé au tir sans franchir les murs. |
| IP-T08 | Une position annoncée hors du plan ou atteinte sans passage praticable est refusée ; un joueur parti de la scène ou ayant rangé l’arme n’est pas touché au terme des sommations ; le tireur désarmé présent reste ciblé ; il n’est menotté que si la gravité le demande (IP-T10 à IP-T12). |
| IP-T09 | Les tirs policiers acceptés réduisent les points de vie du joueur ; à zéro, il perd le contrôle et ne revient pas vivant par reconnexion. |

## Réponse graduée — choix de JF du 24 décembre 2026

La réponse suit ce que les tirs ont fait, pas le seul fait d'avoir tiré.

| Degré | Situation | Réponse |
| --- | --- | --- |
| 1 | tir sans victime, arme rangée | rappel à la loi : ni menottes, ni amende |
| 2 | nouveau tir sans victime, au cours de l'intervention ou plus tard dans le même port | amende de 300 crédits, sans menottes |
| 3 | personne blessée, ou arme encore sortie après les sommations | menottes, amende de 1 000 crédits, expulsion |
| 4 | mort d'une personne, ou policier touché | arrestation et caution de 2 500 crédits par mort, comme décrit ci-dessous |

Une amende prend aussitôt ce que le personnage possède ; le reste est une dette envers le port, prélevée en une fois dès que le solde disponible la couvre. L'expulsion reconduit le personnage à pied jusqu'au quai, ascenseur compris ; le port lui est ensuite fermé 24 heures du monde (une heure réelle). Depuis son vaisseau, il peut toujours faire le plein et partir ; une livraison dans ce port attend.

Montants et durée : CHOIX FICTIF de JF, dans la recette des ports (`data/lieux/port.json`). Un port se souvient sans limite de temps de qui il a déjà réprimandé.

| Repère | Garantie |
| --- | --- |
| IP-T10 | Un premier tir sans victime, arme rangée, se clôt par un rappel à la loi : ni menottes, ni débit. |
| IP-T11 | Le tir sans victime suivant est puni de l'amende de récidive, sans menottes. |
| IP-T12 | L'arme gardée sortie après les sommations, ou une personne blessée, entraîne menottes, amende et reconduite au quai ; le port refuse ensuite la présence du personnage jusqu'au terme, puis l'accepte. |
| IP-T13 | Ce qui manque pour une amende ou une caution devient une dette ; elle est prélevée entière dès que le solde la couvre ; le rejeu donne le même état. |

## Renforts, relève et avis de recherche — choix de JF du 24 décembre 2026

La police d'un lieu dépend de sa population : un agent pour 1 000 habitants, deux au moins. Ses agents sont des habitants, tirés de la population du lieu au moment où ils interviennent. Quand plus aucun agent n'est debout face au tireur, la vague suivante arrive après le même délai que la patrouille.

| Vague | Effectif | Conduite envers une personne armée |
| --- | --- | --- |
| patrouille | 2 | trois sommations, puis un tir |
| renforts | 4 | une sommation, puis des tirs répétés |
| groupe d'intervention, autant de fois que l'effectif le permet | 8 | des tirs répétés, sans sommation |

Ranger son arme arrête les tirs à chaque vague et permet une arrestation. L'arrivée des renforts et leur conduite sont annoncées au joueur.

Quand l'effectif est épuisé, ou quand le tireur s'enfuit après une mort, l'autorité du lieu (son État ou son conseil, à défaut le lieu) le déclare recherché : dans tous ses lieux, les comptoirs et les services lui sont refusés, sauf le carburant, et la police vient l'arrêter dès qu'il entre dans le port. La caution est de 2 500 crédits par personne tuée ; la payer, ou la devoir, met fin à l'avis. Fuir après des faits de degré 3 entraîne l'amende et l'expulsion par contumace. Les agents morts sont remplacés 24 heures du monde plus tard.

Effectifs, délais et montants : CHOIX FICTIF de JF, dans la recette des ports. L'interception en vol par la marine n'est pas décrite ici.

| Repère | Garantie |
| --- | --- |
| IP-T14 | Les vagues se suivent jusqu'à l'effectif que donne la population, jamais au-delà ; chaque agent est une personne de cette population. |
| IP-T15 | Les renforts font une seule sommation, puis tirent jusqu'à ce que l'arme soit rangée ; aucun tir ne suit. |
| IP-T16 | Effectif épuisé : l'avis de recherche vaut dans les lieux de la même autorité et nulle part ailleurs ; les services y sont refusés. |
| IP-T17 | La relève arrive au terme prévu et va arrêter la personne recherchée ; la caution payée ou due met fin à l'avis ; le rejeu donne le même état. |
| IP-T18 | Fuir après avoir gardé son arme sortie entraîne l'amende et l'expulsion, sans avis de recherche. |

## Escorte et caution — demandes validées par JF le 15 décembre 2026

Après menottage, les deux agents existants escortent à pied le tireur désarmé vers le poste local du même niveau physique. Les portes restent utilisées ; aucun déplacement entre niveaux ni téléportation. Le personnage ne commande plus sa marche ni son arme. Les observations provisoires de progression sont contrôlées par le serveur (cible, station, coordonnées dans le plan, passages physiques adjacents, poste assigné). La position sous escorte et l’arrivée au poste sont des faits persistants : une reconnexion reprend cette situation.

Au poste seulement, le joueur peut payer une caution de **2 500 crédits**, choix fictif provisoire fixé par JF. Le prix appartient à la recette des ports et utilise l’unité monétaire du monde. Sans fonds suffisants, le port prend ce que le personnage possède, le reste devient une dette et le personnage est expulsé (voir « Réponse graduée »). Le paiement transfère cette somme du compte personnel au compte existant du port, libère le personnage et clôt l’intervention ; aucune monnaie n’est créée ni détruite. Répéter une requête acceptée ne débite pas une seconde fois. Aucun remboursement de caution n’est prévu dans cet incrément.

Contrôles : trajet par portes jusqu’au poste ; commande manuelle bloquée pendant l’escorte ; restauration après reconnexion ; refus avant arrivée ; débit et crédit égaux au tarif ; libération et reprise du contrôle ; absence de double paiement.
