"""Génère les schémas de table (`schemas/tables/<table>.schema.json`) à partir du MLD tabulaire.

Source unique : `specs/noyau/mld/mld.tsv` (lui-même engendré du MCD). Règles : `specs/noyau/monde-de-reference.md`,
section 3.2. `python3 tools/build_table_schemas.py --check` échoue si les schémas ne sont pas à jour ;
sans option, le script les réécrit.

Compléments aux règles de la section 3.2 (écarts signalés à JF) :
- une table du catalogue (CATALOGUE_TABLES) a des identifiants et des clés étrangères en chaînes non vides ;
- une colonne de clé primaire composite se nomme d'après la table visée (`systeme_prevu`, `module_de_vaisseau`), suivie de `_2` si la table est visée deux fois (RELIER) ;
- les attributs entiers sont listés dans INTEGER_ATTRIBUTES, le TSV n'ayant pas de types ;
- un attribut marqué unique dans le MCD entre dans `x-unique` ;
- les tables du monde à identifiant en chaîne (TEXT_ID_TABLES), les références écrites par un nom (NAME_REFERENCES) et les
  tables renommées (TABLE_NAMES) sont les écarts demandés par `specs/noyau/cohortes.md` ;
- chaque schéma porte `x-references` (colonne → table visée) et `x-unique` (colonnes uniques), lus par le chargeur, et
  `x-primary-key` (colonnes de la clé primaire), lu par `tools/build_world_sql.py` ;
- la note d'une patte du MCD nomme sa colonne dans une clé composite (`premier_lieu`, `second_lieu`) ;
- les contraintes de `specs/noyau/controles-des-donnees-du-monde.md` (section 3.1) sont déclarées ici seulement
  (CONSTRAINTS) et écrites dans `x-constraints`, que lisent le chargeur et `tools/build_world_sql.py` ;
- les unités attendues (section 3.5 de la même spécification) sont déclarées de même (CITED_UNITS) et écrites dans
  `x-cited-units`, que lit le chargeur seul : la base ne porte pas un contrôle entre deux tables.
"""

import json
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TSV = ROOT / "specs" / "noyau" / "mld" / "mld.tsv"
OUT_DIR = ROOT / "schemas" / "tables"

# Tables du catalogue : identifiant et clés étrangères vers elles en chaînes (le catalogue est écrit à la main).
CATALOGUE_TABLES = {
    "CATÉGORIE_D_ENTRÉE", "CATÉGORIE_DE_SYSTÈME", "SORTE", "SYSTÈME_EMBARQUÉ", "MODULE",
    "CLASSER", "OFFRIR", "EMPORTER_SYSTÈME", "EMPORTER_MODULE", "PRÉRÉGLAGE",
    "DÉCLARER_MODULE", "DÉCLARER_SYSTÈME", "DÉCLARER_CLASSE",
    "ÊTRE_AFFIRMABLE", "MODÈLE_DE_ROBOT", "MOTIF_DE_CRÉATION",
    "PARAMÈTRE_AFFIRMABLE", "PARAMÈTRE_DE_MESSAGE", "RÈGLE_DE_CONSIGNATION",
    "TYPE_AFFIRMABLE", "CLASSE_DE_VAISSEAU", "TYPE_D_INTERFACE", "VERSION_DE_MODÈLE_DE_ROBOT",
    "ASTÉROÏDE", "MODÈLE_DE_FOREUSE", "MODÈLE_DE_MINE", "SOURCE_DE_PIÈCES", "VALEUR_SOURCÉE",
    "BIEN", "MOTIF_COMPTABLE", "RÈGLE_ACTIVE", "CORPS", "PROPRIÉTÉ", "UNITÉ",
    "LIMITE_DE_VOL", "CONVENTION_DE_VOL", "CONVENTION_DE_CRÉDIT", "CONVENTION_DE_CARGAISON", "CONTENEUR", "MANUTENTION",
    "CONVENTION_DE_POPULATION", "NATURE_DE_DÉTRESSE", "PIÈCE_DE_PONT", "PERCER",
    "PORTE_EXTÉRIEURE",
    "CONVENTION_DE_PRÉSENCE", "GENRE_RÉSERVÉ", "CONVENTION_DE_RADAR",
    "CRAN_DE_GROUPE_PROPULSION", "CRAN_DE_PROPULSION",
    "GROUPE_DE_PROPULSION", "MEMBRE_GROUPE_PROPULSION", "MOTEUR_DE_PROPULSION",
    "JOURNÉE_TYPE", "LIEU_DE_TRAVAIL", "CONVENTION_DE_ROUTINE", "CONVENTION_D_ORDRE",
    "MÉTIER_QUI_COMMANDE", "ACTIVITÉ_SANS_ORDRE", "PAROLE", "ÉVÉNEMENT_À_SIGNALER", "ACTIVITÉ_MUETTE",
    "ACTIVITÉ_SANS_SALUTATION", "PAUSE", "ACTIVITÉ_AVEC_PAUSE",
    "CONVENTION_DE_LIVRAISON", "CAUTION_DE_TYPE", "OBJET",
    "GABARIT_DE_QUÊTE", "DOTATION_DE_DÉPART", "CONVENTION_D_OBJETS", "OFFRE_D_OBJET",
    "OFFRE_DE_VAISSEAU",
    "OFFRE_D_ÉQUIPEMENT",
    "OBJET_TROUVABLE",
}
# Le TSV ne porte pas de types : ces attributs sont des entiers ≥ 0, les autres des chaînes.
# Whole numbers that may be negative: a body that turns backwards.
SIGNED_ATTRIBUTES = {
    ("CORPS", "rotation par jour"),
}

INTEGER_ATTRIBUTES = {
    *(("PROCESSUS_INDUSTRIEL", attr) for attr in ("activité", "bien", "capacité nominale", "durée de période", "première échéance")),
    *(("INTRANT_INDUSTRIEL", attr) for attr in ("bien", "quantité par cycle")),
    *(("CONTRAT_DE_LIVRAISON", attr) for attr in ("bien", "quantité", "paiement", "publié à", "échéance attribution", "échéance expiration")),
    *(("CONVENTION_DE_LIVRAISON", attr) for attr in ("quantité minimale", "délai de livraison", "taux de pénalité", "durée de période de retard", "périodes de retard maximales")),
    *(("CONTENEUR", attr) for attr in ("capacité", "durée de préparation")),
    *(("MANUTENTION", attr) for attr in ("durée de mouvement de rampe", "durée de tâche", "durée de trajet équipier", "probabilité de dommage", "fraction de dommage")),
    ("CAUTION_DE_TYPE", "taux de caution"),
    ("LIEU_DE_FRET", "zone"),
    *(("TARIF_DE_ZONE", attr) for attr in ("première zone", "seconde zone", "tarif",
                                         "frais de trajet", "charge complète", "part équipage")),
    *(("GABARIT_DE_QUÊTE", attr) for attr in ("période de déclenchement", "offres maximales", "durée de validité", "délai de livraison")),
    ("OBJET_PERSONNEL", "quantité"),
    ("OBJET_PERSONNEL", "module"),
    ("OBJET_TROUVABLE", "intervalle"),
    ("DOTATION_DE_DÉPART", "quantité"),
    ("LIEU", "nombre de docks"),
    ("LIEU", "distance"),
    ("LIEU", "angle"),
    ("RÈGLE_D_ENGAGEMENT", "seuil de gravité"),
    ("VAISSEAU", "numéro de dock"),
    ("VAISSEAU", "depuis le tick"),
    ("EMPORTER_SYSTÈME", "quantité"),
    ("OFFRIR", "emplacements"),
    ("PROPRIÉTÉ", "exigée"),
    ("DÉCLARER_MODULE", "valeur"),
    ("DÉCLARER_SYSTÈME", "valeur"),
    ("DÉCLARER_CLASSE", "valeur"),
    ("CLASSE_DE_VAISSEAU", "équipage minimum"),
    ("CLASSE_DE_VAISSEAU", "équipage maximum"),
    ("CLASSE_DE_VAISSEAU", "longueur"),
    ("CLASSE_DE_VAISSEAU", "largeur"),
    ("CLASSE_DE_VAISSEAU", "hauteur"),
    ("CLASSE_DE_VAISSEAU", "places de module"),
    ("PIÈCE_DE_PONT", "x"),
    ("PIÈCE_DE_PONT", "y"),
    ("PIÈCE_DE_PONT", "largeur"),
    ("PIÈCE_DE_PONT", "hauteur"),
    ("PERCER", "x"),
    ("PERCER", "y"),
    ("PERCER", "largeur"),
    ("PERCER", "hauteur"),
    ("PORTE_EXTÉRIEURE", "x"),
    ("PORTE_EXTÉRIEURE", "y"),
    ("PORTE_EXTÉRIEURE", "largeur"),
    ("PORTE_EXTÉRIEURE", "hauteur"),
    ("UNITÉ", "décimales"),
    ("OUVRIR_CAISSE", "solde initial"),
    ("OUVRIR_CAISSE", "niveau de renflouement"),
    ("OUVRIR_CAISSE_DE_PERSONNAGE", "solde initial"),
    ("OUVRIR_CAISSE_D_ORGANISATION", "solde initial"),
    ("LIMITE_DE_VOL", "accélération maximale"),
    ("LIMITE_DE_VOL", "préavis de freinage"),
    ("CONVENTION_DE_RADAR", "portée"),
    ("CONVENTION_D_OBJETS", "objets portés"),
    ("CONVENTION_D_OBJETS", "objets au casier"),
    ("OFFRE_D_OBJET", "prix"),
    ("OFFRE_DE_VAISSEAU", "prix"),
    ("OFFRE_D_ÉQUIPEMENT", "prix"),
    ("OFFRE_D_ÉQUIPEMENT", "délai de pose"),
    ("JOURNÉE_TYPE", "ordre"),
    ("JOURNÉE_TYPE", "durée"),
    ("LIEU_DE_TRAVAIL", "rang"),
    ("PAROLE", "variantes"),
    ("CONVENTION_DE_ROUTINE", "plafond de veille"),
    ("CONVENTION_DE_ROUTINE", "attente maximale de relève"),
    ("CONVENTION_DE_ROUTINE", "décalage d'heure de bord"),
    ("CONVENTION_DE_ROUTINE", "pause toutes les"),
    ("PAUSE", "durée"),
    ("CONVENTION_D_ORDRE", "durée travail ordonné"),
    ("CONVENTION_D_ORDRE", "durée pause"),
    ("NATURE_DE_DÉTRESSE", "code"),
    ("NATURE_DE_DÉTRESSE", "code de transpondeur"),
    ("CRAN_DE_GROUPE_PROPULSION", "ordre"),
    ("CRAN_DE_GROUPE_PROPULSION", "consigne normalisée"),
    ("CRAN_DE_PROPULSION", "ordre"),
    ("CRAN_DE_PROPULSION", "consigne normalisée"),
    ("REMPLIR_AU_DÉPART", "quantité"),
    ("DESSERVIR", "accélération"),
    ("DESSERVIR", "durée par caisson"),
    ("DÉPANNER", "accélération"),
    ("DÉPANNER", "prix du carburant"),
    ("DÉPANNER", "marge de carburant"),
    ("DÉPANNER", "durée du plein"),
    ("VERSION_DE_MODÈLE_DE_ROBOT", "numéro de version"),
    ("ROBOT", "tick d installation"),
    ("MOTIF_DE_CRÉATION", "admis en genèse"),
    ("VALEUR_SOURCÉE", "valeur"),
    ("BIEN", "code"), ("BIEN", "tarif fret"),
    ("RÈGLE_ACTIVE", "version"),
    ("CORPS", "rayon moyen"),
    ("CORPS", "rayon d orbite"),
    ("CORPS", "mouvement moyen"),
    ("CORPS", "phase initiale"),
    ("CORPS", "rotation initiale"),
    ("CORPS", "rotation par jour"),
    ("CORPS", "rayon synchrone"),
    ("CORPS", "distance l1"),
    ("CORPS", "distance l2"),
    ("CORPS", "paramètre gravitationnel"),
    ("LIGNE_DE_MARCHÉ", "stock initial"),
    ("LIGNE_DE_MARCHÉ", "prix initial"),
    ("LIGNE_DE_MARCHÉ", "production par période"),
    ("LIGNE_DE_MARCHÉ", "durée de période"),
    ("LIGNE_DE_MARCHÉ", "première échéance"),
    ("LIGNE_DE_MARCHÉ", "consommation de référence"),
    ("LIGNE_DE_MARCHÉ", "prix de référence"),
    ("LIGNE_DE_MARCHÉ", "sensibilité de la consommation"),
    ("LIGNE_DE_MARCHÉ", "couverture"),
    ("LIGNE_DE_MARCHÉ", "sensibilité du prix"),
    ("CATÉGORIE_DE_POPULATION", "code"),
    ("COHORTE", "effectif"),
    ("CONSOMMER", "quantité pour mille habitants"),
    ("CONSOMMER", "durée de période"),
    ("CONSOMMER", "poids de privation"),
    ("CATÉGORIE_DE_POPULATION", "rang de service"),
    ("CATÉGORIE_DE_POPULATION", "seuil de troubles"),
    ("CATÉGORIE_DE_POPULATION", "seuil de départ"),
    ("CATÉGORIE_DE_POPULATION", "rythme de départ"),
    ("CATÉGORIE_DE_POPULATION", "poids de contagion"),
    ("CATÉGORIE_DE_POPULATION", "taux de naissance"),
    ("CATÉGORIE_DE_POPULATION", "taux de mort"),
    ("CATÉGORIE_DE_POPULATION", "années d enfance"),
    ("CATÉGORIE_DE_POPULATION", "consommation d un enfant"),
    ("CATÉGORIE_DE_POPULATION", "seuil de crise des naissances"),
    ("CATÉGORIE_DE_POPULATION", "part rattrapable"),
    ("CATÉGORIE_DE_POPULATION", "rythme de rattrapage"),
    ("COHORTE", "enfants"),
    ("ALARME", "tick"),
    ("ANNOTATION", "tick"),
    ("ENTRÉE", "tick"),
    ("SEGMENT_TRAJECTOIRE", "tick de début"),
    ("ROBOT", "date de synchronisation"),
}
# Tables du monde dont l'identifiant est une chaîne (specs/noyau/cohortes.md, section 3.1).
TEXT_ID_TABLES = {"CATÉGORIE_DE_POPULATION"}

# Attributes holding a yes/no value (specs/noyau/attente-et-docks.md).
BOOLEAN_ATTRIBUTES = {
    ("CLASSE_DE_VAISSEAU", "amarrable"),
    ("PIÈCE_DE_PONT", "cabine privée"),
    ("OBJET", "portable"),
    ("GABARIT_DE_QUÊTE", "chasse"),
    ("GABARIT_DE_QUÊTE", "contrebande"),
    ("OFFRE_D_ÉQUIPEMENT", "à l'unité"),
}
# Attributes holding a list (jsonb column), with the schema of one element. An object function is
# one entry naming the function, with its parameters: {"tirer": {"degat": 2}}.
LIST_ATTRIBUTES = {
    ("OBJET", "fonctions"): {"type": "object", "minProperties": 1, "maxProperties": 1,
                             "additionalProperties": {"type": "object"}},
    ("GABARIT_DE_QUÊTE", "objets demandés"): {"type": "string", "minLength": 1},
    ("GABARIT_DE_QUÊTE", "récompenses"): {"type": "string", "minLength": 1},
    ("GABARIT_DE_QUÊTE", "sommes"): {"type": "integer", "minimum": 1},
}
# Associations écrites dans les données sous le nom de l'organisation visée, sans clé étrangère : le noyau refuse un nom
# non déclaré (specs/noyau/cohortes.md, sections 3.1 et 3.4). (table, association) -> colonne.
NAME_REFERENCES = {
    ("LIEU", "EXERCER_LE_POUVOIR"): "organisation_au_pouvoir",
    ("CATÉGORIE_DE_POPULATION", "DÉFINIR"): "organisation",
}
# Tables dont le fichier ne porte pas le nom de la relation du MLD.
TABLE_NAMES = {
    "CONSOMMER": "consommation_par_habitant", "OUVRIR_CAISSE": "caisse", "REMPLIR_AU_DÉPART": "plein_initial",
    "DESSERVIR": "service_de_ravitaillement", "OUVRIR_CAISSE_DE_PERSONNAGE": "caisse_de_personnage",
    "OUVRIR_CAISSE_D_ORGANISATION": "caisse_d_organisation", "DÉPANNER": "service_de_depannage",
}

# Statuts d'une valeur du monde (CLAUDE.md).
STATUSES = [
    "RÉEL", "PROJECTION", "FICTION DOCUMENTÉE PROVISOIRE", "SOURCE À VÉRIFIER", "DÉCISION DE CONCEPTION",
    "CHOIX FICTIF",
]


def required(*columns):
    return [{"kind": "required", "column": c} for c in columns]


def columns_rule(kind, *columns):
    return {"kind": kind, "columns": list(columns)}


def bound(kind, column, value):
    return {"kind": kind, "column": column, "value": value}


def pair(kind, column, other):
    return {"kind": kind, "column": column, "other": other}


def one_of(column, *values):
    return {"kind": "one_of", "column": column, "values": list(values)}


# Statut et source obligatoires, statut parmi les six.
SOURCED = {"kind": "sourced", "values": STATUSES}

DEPARTURE = [
    "rang_de_service", "seuil_de_troubles", "seuil_de_depart", "rythme_de_depart", "poids_de_contagion",
    "motif_de_depart",
]
DEMOGRAPHY = [
    "taux_de_naissance", "taux_de_mort", "annees_d_enfance", "consommation_d_un_enfant",
    "seuil_de_crise_des_naissances", "part_rattrapable", "rythme_de_rattrapage", "motif_de_naissance",
    "motif_de_mort",
]
MARKET_VALUES = [
    "stock_initial", "prix_initial", "production_par_periode", "duree_de_periode", "premiere_echeance",
    "consommation_de_reference", "prix_de_reference", "sensibilite_de_la_consommation", "couverture",
    "sensibilite_du_prix",
]

# Contraintes de specs/noyau/controles-des-donnees-du-monde.md, section 3.1 : {nom de schéma: contraintes}.
CONSTRAINTS = {
    "asteroide": required("designation", "classe_spectrale"),
    "bien": [*required("code", "designation", "unite", "tarif_fret"), columns_rule("unique", "code"), SOURCED],
    "caisse": [*required("solde_initial"), SOURCED, columns_rule("unique", "lieu")],
    "caisse_d_organisation": [*required("solde_initial"), SOURCED, columns_rule("unique", "organisation")],
    "caisse_de_personnage": [*required("solde_initial"), SOURCED, columns_rule("unique", "personnage")],
    "categorie_d_entree": required("designation"),
    "categorie_de_population": [
        *required("code", "designation"),
        SOURCED,
        columns_rule("unique", "code"),
        columns_rule("all_or_none", *DEPARTURE),
        bound("greater_than", "rang_de_service", 0),
        pair("not_above", "seuil_de_troubles", "seuil_de_depart"),
        bound("less_than", "seuil_de_depart", 1000),
        bound("at_most", "rythme_de_depart", 1000),
        columns_rule("all_or_none", *DEMOGRAPHY),
        bound("at_most", "taux_de_naissance", 1000),
        bound("at_most", "taux_de_mort", 1000),
        bound("greater_than", "annees_d_enfance", 0),
        bound("at_most", "consommation_d_un_enfant", 1000),
        bound("less_than", "seuil_de_crise_des_naissances", 1000),
        bound("at_most", "part_rattrapable", 1000),
        bound("at_most", "rythme_de_rattrapage", 1000),
    ],
    "cohorte": [*required("effectif"), SOURCED, columns_rule("unique", "habiter", "relever_de")],
    "composant": [*required("etat"), columns_rule("exactly_one", "deposer_composant", "integrer_composant")],
    "module_installe": [*required("etat")],
    "corps": [*required("designation"), SOURCED],
    "declarer_module": [*required("valeur"), SOURCED, bound("greater_than", "valeur", 0)],
    "declarer_systeme": [*required("valeur"), SOURCED, bound("greater_than", "valeur", 0)],
    "declarer_classe": [*required("valeur"), SOURCED],
    "consommation_par_habitant": [
        *required("quantite_pour_mille_habitants", "duree_de_periode"),
        SOURCED,
        bound("greater_than", "duree_de_periode", 0),
    ],
    "emporter_systeme": [*required("quantite"), SOURCED, bound("greater_than", "quantite", 0)],
    "entree": [columns_rule("exactly_one", "ecrire_personnage", "ecrire_robot")],
    "lieu": [
        columns_rule("at_most_one", "posseder_lieu_par_organisation", "posseder_lieu_par_personnage"),
        pair("differs", "contenir_lieu", "id"),
        one_of("se_rattacher_ancrage", "centre", "rotation", "alignment"),
    ],
    "ligne_de_marche": [
        *required(*MARKET_VALUES),
        SOURCED,
        columns_rule("unique", "tenir_marche", "porter_sur_bien"),
        bound("greater_than", "duree_de_periode", 0),
        bound("greater_than", "premiere_echeance", 0),
        bound("greater_than", "prix_de_reference", 0),
        bound("greater_than", "couverture", 0),
    ],
    "categorie_de_systeme": required("designation"),
    "cran_de_groupe_propulsion": [
        *required("ordre", "consigne_normalisee"),
        bound("at_most", "consigne_normalisee", 10000),
    ],
    "cran_de_propulsion": [
        *required("ordre", "consigne_normalisee"),
        bound("at_most", "consigne_normalisee", 10000),
    ],
    "groupe_de_propulsion": required("designation"),
    "sorte": required("designation", "appartenir"),
    "systeme_embarque": required("designation", "etat_initial", "avoir_sorte"),
    "module": required("designation", "etat_initial"),
    "moteur_de_propulsion": required("designation"),
    "offrir": [*required("emplacements"), bound("greater_than", "emplacements", 0)],
    "gabarit_de_quete": [
        *required("cle_de_texte", "periode_de_declenchement", "offres_maximales", "duree_de_validite", "delai_de_livraison"),
        columns_rule("exactly_one", "transporter_colis", "objets_demandes", "chasse", "contrebande"),
        bound("greater_than", "periode_de_declenchement", 0),
        bound("greater_than", "offres_maximales", 0),
        bound("greater_than", "duree_de_validite", 0),
        bound("greater_than", "delai_de_livraison", 0),
    ],
    "objet": required("designation", "portable", "fonctions"),
    "objet_personnel": [
        *required("quantite", "emplacement", "etre_possede_par_personnage"),
        bound("greater_than", "quantite", 0),
        one_of("emplacement", "porte", "placard", "sol"),
    ],
    "prereglage": required("designation", "configurer"),
    "modele_de_foreuse": required("designation"),
    "modele_de_mine": required("designation"),
    "modele_de_robot": required("designation"),
    "motif_comptable": [*required("designation", "sens"), one_of("sens", "creation", "destruction")],
    "motif_de_creation": [*required("designation"), one_of("admis_en_genese", 0, 1)],
    "organisation": [*required("nom", "type"), columns_rule("at_most_one", "sieger", "attacher_au_port")],
    "parametre_affirmable": [
        *required("nom", "nature"),
        {"kind": "value_or_prefix", "column": "nature", "values": ["text"], "prefix": "entity:"},
    ],
    "parametre_de_message": [*required("nom", "source"), one_of("source", "base", "tick", "payload")],
    "propriete": [
        *required("designation", "unite", "agregation", "exigee"),
        one_of("agregation", "somme", "minimum", "maximum"),
        one_of("exigee", 0, 1),
    ],
    "personnage": [
        *required("nom"),
        columns_rule("at_most_one", "capturer_par_organisation", "capturer_par_equipage"),
        columns_rule("at_most_one", "detenir_autorite_organisation", "detenir_autorite_equipage"),
        pair("only_with", "detenir_autorite_organisation_fonction", "detenir_autorite_organisation"),
        pair("only_with", "detenir_autorite_organisation_duree", "detenir_autorite_organisation"),
        pair("only_with", "detenir_autorite_equipage_fonction", "detenir_autorite_equipage"),
        pair("only_with", "detenir_autorite_equipage_duree", "detenir_autorite_equipage"),
    ],
    "regle_active": required("version"),
    "regle_de_consignation": required("type_de_fait", "identifiant_de_message"),
    "source_de_pieces": required("designation"),
    "type_d_interface": required("designation"),
    "classe_de_vaisseau": [
        *required("designation", "description", "role", "equipage_minimum", "equipage_maximum",
                  "longueur", "largeur", "hauteur", "places_de_module", "amarrable"),
        pair("not_above", "equipage_minimum", "equipage_maximum"),
        bound("greater_than", "equipage_minimum", 0),
        bound("greater_than", "equipage_maximum", 0),
        bound("greater_than", "longueur", 0),
        bound("greater_than", "largeur", 0),
        bound("greater_than", "hauteur", 0),
    ],
    "piece_de_pont": [*required("genre", "x", "y", "largeur", "hauteur", "composer_pont")],
    "percer": [*required("x", "y", "largeur", "hauteur")],
    "porte_exterieure": [*required("x", "y", "largeur", "hauteur")],
    "vaisseau": [
        *required("identite_permanente", "nom", "pavillon"),
        columns_rule("exactly_one", "posseder_par_organisation", "posseder_par_personnage"),
        pair("differs", "amarrer", "constituer_lieu"),
    ],
    "unite": [*required("designation", "decimales"), SOURCED, bound("at_most", "decimales", 18)],
    "limite_de_vol": [*required("acceleration_maximale", "preavis_de_freinage"), SOURCED, bound("greater_than", "acceleration_maximale", 0)],
    "convention_de_vol": [
        *required(
            "unite", "motif_initial", "motif_de_plein", "motif_de_combustion", "debit_de_carburant",
            "capacite_du_reservoir", "capacite_de_caisson",
        ),
        SOURCED,
    ],
    "convention_de_livraison": [
        *required("quantite_minimale", "delai_de_livraison", "taux_de_penalite", "duree_de_periode_de_retard", "periodes_de_retard_maximales"),
        SOURCED,
    ],
    "caution_de_type": [*required("type_d_organisation", "taux_de_caution"), columns_rule("unique", "type_d_organisation"), SOURCED],
    "lieu_de_fret": [*required("zone"), columns_rule("unique", "desservir_en_fret"), SOURCED],
    "tarif_de_zone": [*required("premiere_zone", "seconde_zone", "tarif", "frais_de_trajet", "charge_complete", "part_equipage"), columns_rule("unique", "premiere_zone", "seconde_zone"), SOURCED, bound("greater_than", "charge_complete", 0)],
    "convention_de_credit": [*required("unite", "motif_d_ouverture"), SOURCED],
    "convention_de_cargaison": [*required("places_de_caissons", "capacite_de_caisson"), SOURCED],
    "manutention": [*required("exosquelette", "duree_de_mouvement_de_rampe", "duree_de_tache", "duree_de_trajet_equipier", "probabilite_de_dommage", "fraction_de_dommage"), SOURCED, bound("greater_than", "duree_de_mouvement_de_rampe", 0), bound("greater_than", "duree_de_tache", 0), bound("greater_than", "duree_de_trajet_equipier", 0)],
    "conteneur": [*required("capacite", "unite", "duree_de_preparation"), SOURCED, bound("greater_than", "capacite", 0)],
    "convention_de_population": [*required("motif_initial"), SOURCED],
    "convention_de_presence": [*required("genre_de_depart"), SOURCED],
    "genre_reserve": [SOURCED],
    "journee_type": [
        *required("ordre", "activite"), SOURCED, columns_rule("unique", "ordre"),
        one_of("part", "veille", "reste"), columns_rule("at_most_one", "duree", "part"),
    ],
    "lieu_de_travail": [*required("metier", "piece", "rang"), SOURCED],
    "convention_de_routine": [
        *required("plafond_de_veille", "genre_de_repli", "attente_maximale_de_releve", "decalage_d_heure_de_bord",
                   "pause_toutes_les"),
        SOURCED, bound("greater_than", "plafond_de_veille", 0), bound("greater_than", "pause_toutes_les", 0),
    ],
    "pause": [*required("activite", "genre", "duree"), SOURCED, bound("greater_than", "duree", 0)],
    "activite_avec_pause": [SOURCED],
    "convention_d_ordre": [
        *required("duree_travail_ordonne", "duree_pause", "genre_de_pause"), SOURCED,
        bound("greater_than", "duree_travail_ordonne", 0), bound("greater_than", "duree_pause", 0),
    ],
    "metier_qui_commande": [SOURCED],
    "activite_sans_ordre": [SOURCED],
    "parole": [*required("occasion", "variantes"), SOURCED, bound("greater_than", "variantes", 0)],
    "evenement_a_signaler": [SOURCED],
    "activite_muette": [SOURCED],
    "activite_sans_salutation": [SOURCED],
    "convention_d_objets": [
        *required("objets_portes", "objets_au_casier"), SOURCED,
        bound("greater_than", "objets_portes", 0), bound("greater_than", "objets_au_casier", 0),
    ],
    "offre_d_objet": [
        *required("boutique", "prix", "vendre_objet"), SOURCED, bound("greater_than", "prix", 0),
    ],
    "offre_de_vaisseau": [
        *required("boutique", "nom", "pavillon", "prix", "vendre_vaisseau", "motiver_la_vente"), SOURCED,
        bound("greater_than", "prix", 0),
    ],
    "offre_d_equipement": [
        *required("boutique", "prix", "delai_de_pose", "poser_systeme"), SOURCED,
        bound("greater_than", "prix", 0), bound("greater_than", "delai_de_pose", 0),
    ],
    "objet_trouvable": [
        *required("fonction_de_salle", "intervalle", "trouver_objet"), SOURCED,
        bound("greater_than", "intervalle", 0),
    ],
    "convention_de_radar": [
        *required("genre_de_consultation", "portee"), SOURCED, bound("greater_than", "portee", 0),
    ],
    "nature_de_detresse": [
        *required("code", "designation", "code_de_transpondeur", "reponse"),
        SOURCED,
        columns_rule("unique", "code"),
        {"kind": "one_of", "column": "reponse", "values": ["transfert", "remorquage", "aucune"]},
        bound("greater_than", "code", 0),
        bound("greater_than", "code_de_transpondeur", 0),
    ],
    "plein_initial": [*required("quantite"), SOURCED, columns_rule("unique", "vaisseau")],
    "service_de_ravitaillement": [
        *required("acceleration", "duree_par_caisson"),
        SOURCED,
        columns_rule("unique", "vaisseau"),
        pair("differs", "premier_lieu", "second_lieu"),
        bound("greater_than", "acceleration", 0),
        bound("greater_than", "duree_par_caisson", 0),
    ],
    "service_de_depannage": [
        *required("acceleration", "prix_du_carburant", "marge_de_carburant",
                  "duree_du_plein"),
        SOURCED,
        columns_rule("unique", "vaisseau"),
        bound("greater_than", "acceleration", 0),
    ],
    "valeur_sourcee": [*required("valeur", "unite"), SOURCED],
    "version_de_modele_de_robot": [
        *required("numero_de_version"), columns_rule("unique", "versionner", "numero_de_version"),
    ],
}

# Unités attendues des colonnes qui citent une valeur sourcée (section 3.5) : {nom de schéma: {colonne: unité}}.
CITED_UNITS = {
    "asteroide": {"contenir_reserve": "g"},
    "modele_de_foreuse": {
        "rendre": "g/h", "durer_entre_pannes": "ms", "durer_reparation": "ms", "multiplier_fiabilite": "facteur",
        "consommer_pieces": "lot",
    },
    "modele_de_mine": {"stocker_jours": "jour"},
    "source_de_pieces": {"approvisionner": "lot"},
}


def constraint_columns(constraint):
    """Colonnes citées par une contrainte."""
    if constraint["kind"] == "sourced":
        return ["statut", "source"]
    named = [constraint[key] for key in ("column", "other") if key in constraint]
    return constraint.get("columns", named)


class SchemaError(Exception):
    """Le MLD ne permet pas de construire un schéma."""


def ascii_name(text):
    """Nom en ASCII minuscules, séparé par « _ »."""
    # A ligature does not decompose: it is spelled out.
    decomposed = unicodedata.normalize("NFD", text.replace("œ", "oe"))
    stripped = "".join(c for c in decomposed if not unicodedata.combining(c))
    return stripped.lower().replace(" ", "_").replace("'", "_")


def table_name(table):
    return TABLE_NAMES.get(table, ascii_name(table))


def read_rows(tsv_text):
    lines = tsv_text.splitlines()
    header = lines[0].split("\t")
    rows = []
    for line in lines[1:]:
        cells = line.split("\t")
        cells += [""] * (len(header) - len(cells))
        rows.append(dict(zip(header, cells)))
    return rows


def type_for(table, target_is_catalogue_or_text, integer):
    if integer:
        return {"type": "integer", "minimum": 0}
    if target_is_catalogue_or_text:
        return {"type": "string", "minLength": 1}
    return {"type": "integer", "minimum": 0}


def build_schema(table, rows):
    properties, required, references, unique, primary = {}, [], {}, {}, []
    weak = any(r["nature"] == "strengthening_primary_foreign_key" for r in rows)
    composite = weak or any(r["nature"] == "primary_foreign_key" for r in rows)

    def add(key, schema, mandatory):
        if key in properties:
            raise SchemaError(f"{table} : colonne « {key} » en double")
        properties[key] = schema
        if mandatory:
            required.append(key)

    for r in rows:
        nature, optional = r["nature"], r["optionality"] == "?"
        if nature == "primary_key":
            text = table in CATALOGUE_TABLES | TEXT_ID_TABLES
            kind = {"type": "string", "minLength": 1} if text else {"type": "integer", "minimum": 0}
            key = ascii_name(r["attribute"]) if weak else "id"
            add(key, kind, True)
            primary.append(key)
        elif nature in ("primary_foreign_key", "strengthening_primary_foreign_key"):
            target = r["adjacent source"]
            # The note of a leg names its column.
            key = ascii_name(r["leg note"] or target)
            rank = 1
            while key in properties:  # association réflexive (RELIER) : « interface », « interface_2 »
                rank += 1
                key = f"{ascii_name(target)}_{rank}"
            schema = (
                {"type": "string", "minLength": 1}
                if not target
                else type_for(table, target in CATALOGUE_TABLES | TEXT_ID_TABLES, False)
            )
            add(key, schema, True)
            primary.append(key)
            if target:
                references[key] = ascii_name(target)
        elif nature == "foreign_key" and (table, r["association name"]) in NAME_REFERENCES:
            schema = {"type": "string", "minLength": 1}
            if optional:
                schema = {"anyOf": [schema, {"type": "null"}]}
            add(NAME_REFERENCES[table, r["association name"]], schema, not optional)
        elif nature in ("foreign_key", "ex_foreign_key"):
            key = ascii_name(r["association name"])
            if (table, key) == ("PROCESSUS_INDUSTRIEL", "lieu_du_processus"):
                key = "lieu"
            target = r["adjacent source"]
            text = nature == "ex_foreign_key" or target in CATALOGUE_TABLES | TEXT_ID_TABLES
            schema = type_for(table, text, False)
            if optional:
                schema = {"anyOf": [schema, {"type": "null"}]}
            add(key, schema, not optional)
            if nature == "foreign_key":
                references[key] = ascii_name(target)
            if r["unicities"]:
                unique.setdefault(r["unicities"], []).append(key)
        elif nature == "outer_attribute":
            key = ascii_name(r["association name"]) + "_" + ascii_name(r["attribute"])
            add(key, type_for(table, True, (table, r["attribute"]) in INTEGER_ATTRIBUTES), False)
        elif nature in ("normal_attribute", "association_attribute"):
            key = ascii_name(r["attribute"])
            if (table, r["attribute"]) in BOOLEAN_ATTRIBUTES:
                add(key, {"type": "boolean"}, False)
            elif (table, r["attribute"]) in LIST_ATTRIBUTES:
                add(key, {"type": "array", "items": LIST_ATTRIBUTES[table, r["attribute"]]}, False)
            elif (table, r["attribute"]) in SIGNED_ATTRIBUTES:
                add(key, {"type": "integer"}, False)
            else:
                add(key, type_for(table, True, (table, r["attribute"]) in INTEGER_ATTRIBUTES), False)
            if r["unicities"] and nature == "normal_attribute":
                unique.setdefault(r["unicities"], []).append(key)
        else:
            raise SchemaError(f"{table} : nature inconnue « {nature} »")
    if composite and "id" in properties:
        raise SchemaError(f"{table} : clé primaire simple et composite à la fois")
    # Les trois tables économiques ont des colonnes obligatoires dans les données T0.
    if table in {"PROCESSUS_INDUSTRIEL", "INTRANT_INDUSTRIEL", "CONTRAT_DE_LIVRAISON"}:
        # Older technical offers have no issuer; all new starting-world offers name one.
        required = [key for key in properties if key not in {"publie_a", "echeance_attribution", "echeance_expiration", "emetteur"}]
        for key in {
            "PROCESSUS_INDUSTRIEL": ("capacite_nominale", "duree_de_periode", "premiere_echeance"),
            "INTRANT_INDUSTRIEL": ("quantite_par_cycle",),
            "CONTRAT_DE_LIVRAISON": ("id", "comptoir_offre", "comptoir_destination", "bien", "quantite"),
        }[table]:
            properties[key]["minimum"] = 1
    constraints = CONSTRAINTS.get(table_name(table), [])
    for constraint in constraints:
        unknown = [c for c in constraint_columns(constraint) if c not in properties]
        if unknown:
            raise SchemaError(f"{table} : contrainte sur des colonnes absentes : {unknown}")
    units = CITED_UNITS.get(table_name(table), {})
    if unknown := [c for c in units if references.get(c) != "valeur_sourcee"]:
        raise SchemaError(f"{table} : unités sur des colonnes qui ne citent aucune valeur : {unknown}")
    schema = {
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": table_name(table),
        "description": "Une ligne de la table ; engendré par tools/build_table_schemas.py, ne pas modifier.",
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": False,
        "x-scope": "catalogue" if table in CATALOGUE_TABLES else "world",
        "x-primary-key": primary,
        "x-references": references,
        "x-unique": [cols for _, cols in sorted(unique.items())],
        "x-constraints": constraints,
    }
    if units:
        schema["x-cited-units"] = units
    return schema


def generate(tsv_text):
    """Contenu attendu : {nom de fichier: texte}."""
    by_table = {}
    for r in read_rows(tsv_text):
        by_table.setdefault(r["this relation name"], []).append(r)
    unknown = CATALOGUE_TABLES - set(by_table)
    if unknown:
        raise SchemaError(f"tables du catalogue absentes du MLD : {sorted(unknown)}")
    files = {}
    for table, rows in sorted(by_table.items()):
        schema = build_schema(table, rows)
        files[f"{table_name(table)}.schema.json"] = json.dumps(schema, indent=2, ensure_ascii=False) + "\n"
    return files


def stale_files(expected, out_dir=OUT_DIR):
    stale = []
    for name, text in expected.items():
        path = out_dir / name
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            stale.append(name)
    if out_dir.exists():
        stale += [p.name for p in out_dir.glob("*.schema.json") if p.name not in expected]
    return sorted(stale)


def main(argv):
    try:
        expected = generate(TSV.read_text(encoding="utf-8"))
    except SchemaError as error:
        print(f"ERREUR : {error}")
        return 1
    if "--check" in argv:
        stale = stale_files(expected)
        if stale:
            print("Schémas de table périmés : " + ", ".join(stale))
            return 1
        print(f"Schémas de table : {len(expected)} à jour")
        return 0
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for p in OUT_DIR.glob("*.schema.json"):
        if p.name not in expected:
            p.unlink()
    for name, text in expected.items():
        (OUT_DIR / name).write_text(text, encoding="utf-8")
    print(f"Schémas de table : {len(expected)} écrits dans {OUT_DIR.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
