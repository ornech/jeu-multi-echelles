//! Data that becomes no fact and enters no check of the loader
//! (specs/noyau/controles-des-donnees-du-monde.md, section 3.4): signalled, never refused. The
//! lists below say what the loader reads; whatever is filled and not listed is signalled.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::Value;

use crate::constraints::{cited_units, tables};
use crate::sources::Sources;

/// One piece of unloaded data. Displayed as codes and names only (A12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// A whole row. `position` is its 0-based rank in the table (column `rang`).
    Row { table: String, position: usize },
    /// A filled column, in `rows` rows that are otherwise loaded.
    Column {
        table: String,
        column: String,
        rows: usize,
    },
    /// A genre or a profession of the routine without its room in the plan of a class: its
    /// members go to the room of the fallback genre (specs/noyau/routine-de-l-equipage.md,
    /// section 3.4).
    RoutineFallback { class: String, missing: String },
}

impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Notice::Row { table, position } => {
                write!(f, "world.row_not_loaded {table} {position}")
            }
            Notice::Column {
                table,
                column,
                rows,
            } => write!(f, "world.column_not_loaded {table} {column} {rows}"),
            Notice::RoutineFallback { class, missing } => {
                write!(f, "world.routine_fallback {class} {missing}")
            }
        }
    }
}

/// The columns the loader reads, by table, primary keys apart. A table absent from this list is
/// not loaded at all, `statuts` excepted (a status is cited by its identifier alone).
pub(crate) const READ: &[(&str, &[&str])] = &[
    (
        "asteroide",
        &["designation", "classe_spectrale", "contenir_reserve"],
    ),
    ("bien", &["code", "designation", "unite", "tarif_fret"]),
    (
        "caisse",
        &[
            "solde_initial",
            "niveau_de_renflouement",
            "statut",
            "source",
        ],
    ),
    (
        "caisse_d_organisation",
        &["solde_initial", "statut", "source"],
    ),
    (
        "caisse_de_personnage",
        &["solde_initial", "statut", "source"],
    ),
    ("caisson", &["ranger"]),
    ("categorie_de_systeme", &["designation"]),
    ("categorie_d_entree", &["designation"]),
    (
        "categorie_de_population",
        &[
            "code",
            "designation",
            "organisation",
            "rang_de_service",
            "seuil_de_troubles",
            "seuil_de_depart",
            "rythme_de_depart",
            "poids_de_contagion",
            "motif_de_depart",
            "statut",
            "source",
            "taux_de_naissance",
            "taux_de_mort",
            "annees_d_enfance",
            "consommation_d_un_enfant",
            "seuil_de_crise_des_naissances",
            "part_rattrapable",
            "rythme_de_rattrapage",
            "motif_de_naissance",
            "motif_de_mort",
        ],
    ),
    (
        "lieu_de_fret",
        &["desservir_en_fret", "zone", "statut", "source"],
    ),
    (
        "tarif_de_zone",
        &[
            "premiere_zone",
            "seconde_zone",
            "tarif",
            "frais_de_trajet",
            "charge_complete",
            "part_equipage",
            "statut",
            "source",
        ],
    ),
    (
        "contrat_de_livraison",
        &[
            "emetteur",
            "comptoir_offre",
            "comptoir_destination",
            "bien",
            "quantite",
            "paiement",
            "statut",
            "source",
        ],
    ),
    (
        "cohorte",
        &[
            "effectif",
            "enfants",
            "habiter",
            "relever_de",
            "statut",
            "source",
        ],
    ),
    (
        "composant",
        &["etat", "installer_systeme", "integrer_composant"],
    ),
    (
        "consommation_par_habitant",
        &[
            "quantite_pour_mille_habitants",
            "duree_de_periode",
            "poids_de_privation",
            "statut",
            "source",
        ],
    ),
    (
        "corps",
        &[
            "designation",
            "orbiter",
            "rayon_d_orbite",
            "mouvement_moyen",
            "phase_initiale",
            "rayon_moyen",
            "rotation_initiale",
            "rotation_par_jour",
            // Read by the loader of the starting world, which turns them into anchors
            // (specs/noyau/positions-des-etablissements.md, section 3.3).
            "rayon_synchrone",
            "distance_l1",
            "distance_l2",
            "parametre_gravitationnel",
            "statut",
            "source",
        ],
    ),
    ("declarer_classe", &["valeur", "statut", "source"]),
    ("declarer_module", &["valeur", "statut", "source"]),
    ("declarer_systeme", &["valeur", "statut", "source"]),
    ("emporter_module", &[]),
    ("emporter_systeme", &["quantite", "statut", "source"]),
    ("etre_affirmable", &[]),
    ("interface", &["etre_d_un_type_d_interface"]),
    ("journal", &["detenir_droits", "placer_original"]),
    (
        "lieu",
        &[
            "contenir_lieu",
            "nom",
            "nombre_de_docks",
            "organisation_au_pouvoir",
            "se_rattacher",
            "se_rattacher_ancrage",
            "se_rattacher_distance",
            "se_rattacher_angle",
        ],
    ),
    (
        "ligne_de_marche",
        &[
            "tenir_marche",
            "porter_sur_bien",
            "stock_initial",
            "prix_initial",
            "production_par_periode",
            "duree_de_periode",
            "premiere_echeance",
            "consommation_de_reference",
            "prix_de_reference",
            "sensibilite_de_la_consommation",
            "couverture",
            "sensibilite_du_prix",
            "statut",
            "source",
        ],
    ),
    (
        "limite_de_vol",
        &[
            "acceleration_maximale",
            "preavis_de_freinage",
            "statut",
            "source",
        ],
    ),
    (
        "convention_de_presence",
        &["genre_de_depart", "statut", "source"],
    ),
    ("genre_reserve", &["statut", "source"]),
    (
        "journee_type",
        &[
            "ordre", "activite", "duree", "part", "genre", "statut", "source",
        ],
    ),
    (
        "lieu_de_travail",
        &["metier", "piece", "rang", "statut", "source"],
    ),
    (
        "convention_d_ordre",
        &[
            "duree_travail_ordonne",
            "duree_pause",
            "genre_de_pause",
            "statut",
            "source",
        ],
    ),
    ("metier_qui_commande", &["statut", "source"]),
    ("activite_sans_ordre", &["statut", "source"]),
    ("activite_avec_pause", &["statut", "source"]),
    ("pause", &["activite", "genre", "duree", "statut", "source"]),
    ("parole", &["occasion", "variantes", "statut", "source"]),
    ("evenement_a_signaler", &["statut", "source"]),
    ("activite_muette", &["statut", "source"]),
    ("activite_sans_salutation", &["statut", "source"]),
    (
        "convention_de_routine",
        &[
            "plafond_de_veille",
            "genre_de_repli",
            "attente_maximale_de_releve",
            "decalage_d_heure_de_bord",
            "pause_toutes_les",
            "statut",
            "source",
        ],
    ),
    (
        "convention_de_radar",
        &["genre_de_consultation", "portee", "statut", "source"],
    ),
    (
        "convention_de_vol",
        &[
            "unite",
            "motif_initial",
            "motif_de_plein",
            "motif_de_combustion",
            "debit_de_carburant",
            "capacite_du_reservoir",
            "capacite_de_caisson",
            "plafond_d_acceleration",
            "statut",
            "source",
        ],
    ),
    (
        "convention_de_credit",
        &["unite", "motif_d_ouverture", "statut", "source"],
    ),
    (
        "convention_de_livraison",
        &[
            "quantite_minimale",
            "delai_de_livraison",
            "taux_de_penalite",
            "duree_de_periode_de_retard",
            "periodes_de_retard_maximales",
            "statut",
            "source",
        ],
    ),
    (
        "caution_de_type",
        &["type_d_organisation", "taux_de_caution", "statut", "source"],
    ),
    (
        "convention_de_cargaison",
        &[
            "places_de_caissons",
            "capacite_de_caisson",
            "statut",
            "source",
        ],
    ),
    (
        "conteneur",
        &[
            "capacite",
            "unite",
            "duree_de_preparation",
            "statut",
            "source",
        ],
    ),
    (
        "manutention",
        &[
            "exosquelette",
            "duree_de_mouvement_de_rampe",
            "duree_de_tache",
            "duree_de_trajet_equipier",
            "probabilite_de_dommage",
            "fraction_de_dommage",
            "statut",
            "source",
        ],
    ),
    (
        "convention_de_population",
        &["motif_initial", "statut", "source"],
    ),
    ("classer", &[]),
    (
        "classe_de_vaisseau",
        &[
            "designation",
            "description",
            "role",
            "equipage_minimum",
            "equipage_maximum",
            "longueur",
            "largeur",
            "hauteur",
            "places_de_module",
            "amarrable",
        ],
    ),
    (
        "module",
        &[
            "designation",
            "etat_initial",
            "ecran",
            "designation_d_ecran",
        ],
    ),
    (
        "module_installe",
        &["etat", "equiper_vaisseau", "installer_module"],
    ),
    (
        "modele_de_foreuse",
        &[
            "designation",
            "rendre",
            "durer_entre_pannes",
            "multiplier_fiabilite",
            "durer_reparation",
            "consommer_pieces",
        ],
    ),
    (
        "modele_de_mine",
        &["designation", "equiper_mine", "stocker_jours"],
    ),
    ("modele_de_robot", &["designation"]),
    ("motif_comptable", &["designation", "sens"]),
    ("motif_de_creation", &["designation", "admis_en_genese"]),
    (
        "nature_de_detresse",
        &[
            "code",
            "designation",
            "code_de_transpondeur",
            "reponse",
            "statut",
            "source",
        ],
    ),
    (
        "convention_d_objets",
        &["objets_portes", "objets_au_casier", "statut", "source"],
    ),
    (
        "objet_trouvable",
        &[
            "trouver_objet",
            "fonction_de_salle",
            "intervalle",
            "statut",
            "source",
        ],
    ),
    (
        "offre_d_objet",
        &["vendre_objet", "boutique", "prix", "statut", "source"],
    ),
    (
        "offre_d_equipement",
        &[
            "poser_systeme",
            "boutique",
            "prix",
            "delai_de_pose",
            "a_l_unite",
            "statut",
            "source",
        ],
    ),
    (
        "offre_de_vaisseau",
        &[
            "vendre_vaisseau",
            "motiver_la_vente",
            "boutique",
            "nom",
            "pavillon",
            "prix",
            "statut",
            "source",
        ],
    ),
    ("offrir", &["emplacements"]),
    ("organisation", &["nom", "type"]),
    (
        "parametre_affirmable",
        &["nom", "nature", "decrire_parametre"],
    ),
    (
        "parametre_de_message",
        &["nom", "source", "definir_message"],
    ),
    ("percer", &["x", "y", "largeur", "hauteur"]),
    ("personnage", &["nom", "controler", "se_trouver_personnage"]),
    (
        "piece_de_pont",
        &[
            "genre",
            "x",
            "y",
            "largeur",
            "hauteur",
            "composer_pont",
            "loger_systeme",
            "cabine_privee",
        ],
    ),
    ("plein_initial", &["quantite", "statut", "source"]),
    (
        "porte_exterieure",
        &["x", "y", "largeur", "hauteur", "donner_sur"],
    ),
    ("prereglage", &["designation", "configurer"]),
    (
        "propriete",
        &["designation", "unite", "agregation", "exigee"],
    ),
    (
        "regle_de_consignation",
        &[
            "type_de_fait",
            "identifiant_de_message",
            "consigner_selon",
            "classer_en",
        ],
    ),
    ("regle_active", &["version"]),
    (
        "robot",
        &[
            "equiper_robot",
            "servir_journal",
            "se_trouver_robot",
            "installer_version",
        ],
    ),
    (
        "service_de_depannage",
        &[
            "acceleration",
            "prix_du_carburant",
            "marge_de_carburant",
            "duree_du_plein",
            "statut",
            "source",
        ],
    ),
    (
        "service_de_ravitaillement",
        &["acceleration", "duree_par_caisson", "statut", "source"],
    ),
    ("sorte", &["designation", "appartenir"]),
    ("source_de_pieces", &["designation", "approvisionner"]),
    ("systeme", &["comprendre_systeme", "concretiser_systeme"]),
    (
        "systeme_embarque",
        &[
            "designation",
            "etat_initial",
            "avoir_sorte",
            "ecran",
            "designation_d_ecran",
        ],
    ),
    ("type_affirmable", &[]),
    ("type_d_interface", &["designation"]),
    (
        "vaisseau",
        &[
            "posseder_par_personnage",
            "posseder_par_organisation",
            "amarrer",
            "amarrer_numero_de_dock",
            "constituer_lieu",
            "etre_de_classe",
            "identite_permanente",
            "nom",
            "pavillon",
        ],
    ),
    ("unite", &["designation", "decimales", "statut", "source"]),
    ("valeur_sourcee", &["valeur", "unite", "statut", "source"]),
    (
        "version_de_modele_de_robot",
        &["numero_de_version", "versionner"],
    ),
];

/// The values the column `column` of `table` gives.
fn cited(src: &Sources, table: &str, column: &str) -> BTreeSet<String> {
    tables(src)
        .get(table)
        .into_iter()
        .flat_map(|t| &t.rows)
        .map(|row| &row[column])
        .filter(|v| !v.is_null())
        .map(Value::to_string)
        .collect()
}

/// Decides whether a row of a read table becomes a fact or enters a check.
struct Loaded {
    values: BTreeSet<String>,
    claimable: BTreeSet<String>,
    ports: BTreeSet<String>,
}

impl Loaded {
    fn of(src: &Sources) -> Self {
        Loaded {
            values: cited_units(src)
                .flat_map(|(table, column, _)| cited(src, table, column))
                .collect(),
            claimable: cited(src, "etre_affirmable", "type_affirmable"),
            ports: cited(src, "robot", "equiper_robot"),
        }
    }

    fn row(&self, table: &str, row: &Value) -> bool {
        match table {
            "valeur_sourcee" => self.values.contains(&row["id"].to_string()),
            "type_affirmable" => self.claimable.contains(&row["id"].to_string()),
            "parametre_affirmable" => self
                .claimable
                .contains(&row["decrire_parametre"].to_string()),
            "composant" => !row["integrer_composant"].is_null(),
            "interface" => self.ports.contains(&row["id"].to_string()),
            _ => true,
        }
    }
}

/// The unloaded data of `src`, by table name: rows by position, then columns by name. Meant
/// for data a loading accepts.
pub fn notices(src: &Sources) -> Vec<Notice> {
    let read: BTreeMap<&str, &[&str]> = READ.iter().copied().collect();
    let loaded = Loaded::of(src);
    let mut notices = Vec::new();
    for (name, table) in tables(src) {
        let keys = &src.schemas[name]["x-primary-key"];
        let is_key = |column: &str| {
            keys.as_array()
                .is_some_and(|k| k.iter().any(|k| k == column))
        };
        let mut columns: BTreeMap<&str, usize> = BTreeMap::new();
        for (position, row) in table.rows.iter().enumerate() {
            let filled = row
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(column, value)| !value.is_null() && !is_key(column))
                .map(|(column, _)| column.as_str());
            let row_loaded = match read.get(name) {
                Some(_) => loaded.row(name, row),
                // A status without attribute holds nothing to load.
                None => name == "statuts" && filled.clone().next().is_none(),
            };
            if !row_loaded {
                notices.push(Notice::Row {
                    table: name.to_string(),
                    position,
                });
            } else if let Some(known) = read.get(name) {
                for column in filled.filter(|c| !known.contains(c)) {
                    *columns.entry(column).or_default() += 1;
                }
            }
        }
        notices.extend(columns.into_iter().map(|(column, rows)| Notice::Column {
            table: name.to_string(),
            column: column.to_string(),
            rows,
        }));
    }
    notices.extend(
        crate::routine::fallbacks(src)
            .into_iter()
            .map(|(class, missing)| Notice::RoutineFallback { class, missing }),
    );
    notices
}
