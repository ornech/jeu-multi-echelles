-- Engendré par tools/build_world_sql.py depuis schemas/tables/, ne pas modifier.

create schema monde;

create table monde."activite_avec_pause" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."activite_muette" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."activite_sans_ordre" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."activite_sans_salutation" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."alarme" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "niveau" text check (length("niveau") > 0),
  "tick" bigint check ("tick" >= 0),
  "concerner" bigint not null check ("concerner" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."annotation" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "note" text check (length("note") > 0),
  "tick" bigint check ("tick" >= 0),
  "annoter" bigint not null check ("annoter" >= 0),
  "rediger_annotation" bigint not null check ("rediger_annotation" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."asteroide" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "classe_spectrale" text not null check (length("classe_spectrale") > 0),
  "contenir_reserve" text not null check (length("contenir_reserve") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."bien" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "code" bigint not null check ("code" >= 0),
  "designation" text not null check (length("designation") > 0),
  "unite" text not null check (length("unite") > 0),
  "tarif_fret" bigint not null check ("tarif_fret" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  unique ("code"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."caisse" (
  "rang" bigint not null check ("rang" >= 0),
  "lieu" bigint not null check ("lieu" >= 0),
  "unite" text not null check (length("unite") > 0),
  "solde_initial" bigint not null check ("solde_initial" >= 0),
  "niveau_de_renflouement" bigint check ("niveau_de_renflouement" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("lieu", "unite"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("lieu")
);

create table monde."caisse_d_organisation" (
  "rang" bigint not null check ("rang" >= 0),
  "organisation" bigint not null check ("organisation" >= 0),
  "unite" text not null check (length("unite") > 0),
  "solde_initial" bigint not null check ("solde_initial" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("organisation", "unite"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("organisation")
);

create table monde."caisse_de_personnage" (
  "rang" bigint not null check ("rang" >= 0),
  "personnage" bigint not null check ("personnage" >= 0),
  "unite" text not null check (length("unite") > 0),
  "solde_initial" bigint not null check ("solde_initial" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("personnage", "unite"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("personnage")
);

create table monde."caisson" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "ranger" bigint not null check ("ranger" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."categorie_d_entree" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."categorie_de_population" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "code" bigint not null check ("code" >= 0),
  "designation" text not null check (length("designation") > 0),
  "rang_de_service" bigint check ("rang_de_service" >= 0),
  "seuil_de_troubles" bigint check ("seuil_de_troubles" >= 0),
  "seuil_de_depart" bigint check ("seuil_de_depart" >= 0),
  "rythme_de_depart" bigint check ("rythme_de_depart" >= 0),
  "poids_de_contagion" bigint check ("poids_de_contagion" >= 0),
  "taux_de_naissance" bigint check ("taux_de_naissance" >= 0),
  "taux_de_mort" bigint check ("taux_de_mort" >= 0),
  "annees_d_enfance" bigint check ("annees_d_enfance" >= 0),
  "consommation_d_un_enfant" bigint check ("consommation_d_un_enfant" >= 0),
  "seuil_de_crise_des_naissances" bigint check ("seuil_de_crise_des_naissances" >= 0),
  "part_rattrapable" bigint check ("part_rattrapable" >= 0),
  "rythme_de_rattrapage" bigint check ("rythme_de_rattrapage" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "organisation" text not null check (length("organisation") > 0),
  "motif_de_depart" text check (length("motif_de_depart") > 0),
  "motif_de_mort" text check (length("motif_de_mort") > 0),
  "motif_de_naissance" text check (length("motif_de_naissance") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("code"),
  check (num_nonnulls("rang_de_service", "seuil_de_troubles", "seuil_de_depart", "rythme_de_depart", "poids_de_contagion", "motif_de_depart") in (0, 6)),
  check ("rang_de_service" > 0),
  check ("seuil_de_troubles" <= "seuil_de_depart"),
  check ("seuil_de_depart" < 1000),
  check ("rythme_de_depart" <= 1000),
  check (num_nonnulls("taux_de_naissance", "taux_de_mort", "annees_d_enfance", "consommation_d_un_enfant", "seuil_de_crise_des_naissances", "part_rattrapable", "rythme_de_rattrapage", "motif_de_naissance", "motif_de_mort") in (0, 9)),
  check ("taux_de_naissance" <= 1000),
  check ("taux_de_mort" <= 1000),
  check ("annees_d_enfance" > 0),
  check ("consommation_d_un_enfant" <= 1000),
  check ("seuil_de_crise_des_naissances" < 1000),
  check ("part_rattrapable" <= 1000),
  check ("rythme_de_rattrapage" <= 1000)
);

create table monde."categorie_de_systeme" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."caution_de_type" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "type_d_organisation" text not null check (length("type_d_organisation") > 0),
  "taux_de_caution" bigint not null check ("taux_de_caution" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  unique ("type_d_organisation"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."classe_de_vaisseau" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "description" text not null check (length("description") > 0),
  "role" text not null check (length("role") > 0),
  "equipage_minimum" bigint not null check ("equipage_minimum" >= 0),
  "equipage_maximum" bigint not null check ("equipage_maximum" >= 0),
  "longueur" bigint not null check ("longueur" >= 0),
  "largeur" bigint not null check ("largeur" >= 0),
  "hauteur" bigint not null check ("hauteur" >= 0),
  "places_de_module" bigint not null check ("places_de_module" >= 0),
  "amarrable" boolean not null,
  primary key ("id"),
  unique ("rang"),
  check ("equipage_minimum" <= "equipage_maximum"),
  check ("equipage_minimum" > 0),
  check ("equipage_maximum" > 0),
  check ("longueur" > 0),
  check ("largeur" > 0),
  check ("hauteur" > 0)
);

create table monde."classer" (
  "rang" bigint not null check ("rang" >= 0),
  "classe_de_vaisseau" text not null check (length("classe_de_vaisseau") > 0),
  "categorie_de_systeme" text not null check (length("categorie_de_systeme") > 0),
  primary key ("classe_de_vaisseau", "categorie_de_systeme"),
  unique ("rang")
);

create table monde."cohorte" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "effectif" bigint not null check ("effectif" >= 0),
  "enfants" bigint check ("enfants" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "habiter" bigint not null check ("habiter" >= 0),
  "relever_de" text not null check (length("relever_de") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("habiter", "relever_de")
);

create table monde."composant" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "etat" text not null check (length("etat") > 0),
  "deposer_composant" bigint check ("deposer_composant" >= 0),
  "installer_systeme" text not null check (length("installer_systeme") > 0),
  "integrer_composant" bigint check ("integrer_composant" >= 0),
  primary key ("id"),
  unique ("rang"),
  check (num_nonnulls("deposer_composant", "integrer_composant") = 1)
);

create table monde."consommation_par_habitant" (
  "rang" bigint not null check ("rang" >= 0),
  "categorie_de_population" text not null check (length("categorie_de_population") > 0),
  "bien" text not null check (length("bien") > 0),
  "quantite_pour_mille_habitants" bigint not null check ("quantite_pour_mille_habitants" >= 0),
  "duree_de_periode" bigint not null check ("duree_de_periode" >= 0),
  "poids_de_privation" bigint check ("poids_de_privation" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("categorie_de_population", "bien"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("duree_de_periode" > 0)
);

create table monde."conteneur" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "capacite" bigint not null check ("capacite" >= 0),
  "unite" text not null check (length("unite") > 0),
  "duree_de_preparation" bigint not null check ("duree_de_preparation" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("capacite" > 0)
);

create table monde."contrat_de_livraison" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "bien" bigint not null check ("bien" >= 0),
  "quantite" bigint not null check ("quantite" >= 0),
  "paiement" bigint not null check ("paiement" >= 0),
  "publie_a" bigint check ("publie_a" >= 0),
  "echeance_attribution" bigint check ("echeance_attribution" >= 0),
  "echeance_expiration" bigint check ("echeance_expiration" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "comptoir_destination" bigint not null check ("comptoir_destination" >= 0),
  "comptoir_offre" bigint not null check ("comptoir_offre" >= 0),
  "emetteur" bigint check ("emetteur" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."convention_d_objets" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "objets_portes" bigint not null check ("objets_portes" >= 0),
  "objets_au_casier" bigint not null check ("objets_au_casier" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("objets_portes" > 0),
  check ("objets_au_casier" > 0)
);

create table monde."convention_d_ordre" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "duree_travail_ordonne" bigint not null check ("duree_travail_ordonne" >= 0),
  "duree_pause" bigint not null check ("duree_pause" >= 0),
  "genre_de_pause" text not null check (length("genre_de_pause") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("duree_travail_ordonne" > 0),
  check ("duree_pause" > 0)
);

create table monde."convention_de_cargaison" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "places_de_caissons" text not null check (length("places_de_caissons") > 0),
  "capacite_de_caisson" text not null check (length("capacite_de_caisson") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."convention_de_credit" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "unite" text not null check (length("unite") > 0),
  "motif_d_ouverture" text not null check (length("motif_d_ouverture") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."convention_de_livraison" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "quantite_minimale" bigint not null check ("quantite_minimale" >= 0),
  "delai_de_livraison" bigint not null check ("delai_de_livraison" >= 0),
  "taux_de_penalite" bigint not null check ("taux_de_penalite" >= 0),
  "duree_de_periode_de_retard" bigint not null check ("duree_de_periode_de_retard" >= 0),
  "periodes_de_retard_maximales" bigint not null check ("periodes_de_retard_maximales" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."convention_de_population" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "motif_initial" text not null check (length("motif_initial") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."convention_de_presence" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "genre_de_depart" text not null check (length("genre_de_depart") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."convention_de_radar" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "genre_de_consultation" text not null check (length("genre_de_consultation") > 0),
  "portee" bigint not null check ("portee" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("portee" > 0)
);

create table monde."convention_de_routine" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "plafond_de_veille" bigint not null check ("plafond_de_veille" >= 0),
  "genre_de_repli" text not null check (length("genre_de_repli") > 0),
  "attente_maximale_de_releve" bigint not null check ("attente_maximale_de_releve" >= 0),
  "decalage_d_heure_de_bord" bigint not null check ("decalage_d_heure_de_bord" >= 0),
  "pause_toutes_les" bigint not null check ("pause_toutes_les" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("plafond_de_veille" > 0),
  check ("pause_toutes_les" > 0)
);

create table monde."convention_de_vol" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "unite" text not null check (length("unite") > 0),
  "motif_initial" text not null check (length("motif_initial") > 0),
  "motif_de_plein" text not null check (length("motif_de_plein") > 0),
  "motif_de_combustion" text not null check (length("motif_de_combustion") > 0),
  "debit_de_carburant" text not null check (length("debit_de_carburant") > 0),
  "capacite_du_reservoir" text not null check (length("capacite_du_reservoir") > 0),
  "capacite_de_caisson" text not null check (length("capacite_de_caisson") > 0),
  "plafond_d_acceleration" text check (length("plafond_d_acceleration") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."corps" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "rayon_moyen" bigint check ("rayon_moyen" >= 0),
  "rayon_d_orbite" bigint check ("rayon_d_orbite" >= 0),
  "mouvement_moyen" bigint check ("mouvement_moyen" >= 0),
  "phase_initiale" bigint check ("phase_initiale" >= 0),
  "rotation_initiale" bigint check ("rotation_initiale" >= 0),
  "rotation_par_jour" bigint,
  "rayon_synchrone" bigint check ("rayon_synchrone" >= 0),
  "distance_l1" bigint check ("distance_l1" >= 0),
  "distance_l2" bigint check ("distance_l2" >= 0),
  "parametre_gravitationnel" bigint check ("parametre_gravitationnel" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  "orbiter" text check (length("orbiter") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."cran_de_groupe_propulsion" (
  "rang" bigint not null check ("rang" >= 0),
  "groupe_de_propulsion" text not null check (length("groupe_de_propulsion") > 0),
  "cle_de_cran" text not null check (length("cle_de_cran") > 0),
  "ordre" bigint not null check ("ordre" >= 0),
  "consigne_normalisee" bigint not null check ("consigne_normalisee" >= 0),
  primary key ("groupe_de_propulsion", "cle_de_cran"),
  unique ("rang"),
  check ("consigne_normalisee" <= 10000)
);

create table monde."cran_de_propulsion" (
  "rang" bigint not null check ("rang" >= 0),
  "moteur_de_propulsion" text not null check (length("moteur_de_propulsion") > 0),
  "cle_de_cran" text not null check (length("cle_de_cran") > 0),
  "ordre" bigint not null check ("ordre" >= 0),
  "consigne_normalisee" bigint not null check ("consigne_normalisee" >= 0),
  primary key ("moteur_de_propulsion", "cle_de_cran"),
  unique ("rang"),
  check ("consigne_normalisee" <= 10000)
);

create table monde."declarer_classe" (
  "rang" bigint not null check ("rang" >= 0),
  "classe_de_vaisseau" text not null check (length("classe_de_vaisseau") > 0),
  "propriete" text not null check (length("propriete") > 0),
  "valeur" bigint not null check ("valeur" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("classe_de_vaisseau", "propriete"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."declarer_module" (
  "rang" bigint not null check ("rang" >= 0),
  "module" text not null check (length("module") > 0),
  "propriete" text not null check (length("propriete") > 0),
  "valeur" bigint not null check ("valeur" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("module", "propriete"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("valeur" > 0)
);

create table monde."declarer_systeme" (
  "rang" bigint not null check ("rang" >= 0),
  "systeme_embarque" text not null check (length("systeme_embarque") > 0),
  "propriete" text not null check (length("propriete") > 0),
  "valeur" bigint not null check ("valeur" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("systeme_embarque", "propriete"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("valeur" > 0)
);

create table monde."dotation_de_depart" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "quantite" bigint check ("quantite" >= 0),
  "statut" text check (length("statut") > 0),
  "source" text check (length("source") > 0),
  "doter" text not null check (length("doter") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."emporter_module" (
  "rang" bigint not null check ("rang" >= 0),
  "prereglage" text not null check (length("prereglage") > 0),
  "module" text not null check (length("module") > 0),
  primary key ("prereglage", "module"),
  unique ("rang")
);

create table monde."emporter_systeme" (
  "rang" bigint not null check ("rang" >= 0),
  "prereglage" text not null check (length("prereglage") > 0),
  "systeme_embarque" text not null check (length("systeme_embarque") > 0),
  "quantite" bigint not null check ("quantite" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("prereglage", "systeme_embarque"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("quantite" > 0)
);

create table monde."entree" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "categorie" text check (length("categorie") > 0),
  "contenu" text check (length("contenu") > 0),
  "tick" bigint check ("tick" >= 0),
  "contenir_entree" bigint not null check ("contenir_entree" >= 0),
  "ecrire_personnage" bigint check ("ecrire_personnage" >= 0),
  "ecrire_robot" bigint check ("ecrire_robot" >= 0),
  primary key ("id"),
  unique ("rang"),
  check (num_nonnulls("ecrire_personnage", "ecrire_robot") = 1)
);

create table monde."equipage" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "exploiter" bigint not null check ("exploiter" >= 0),
  "preter_allegeance_equipage" bigint check ("preter_allegeance_equipage" >= 0),
  primary key ("id"),
  unique ("exploiter"),
  unique ("rang")
);

create table monde."etre_affirmable" (
  "rang" bigint not null check ("rang" >= 0),
  "type_affirmable" text not null check (length("type_affirmable") > 0),
  "categorie_d_entree" text not null check (length("categorie_d_entree") > 0),
  primary key ("type_affirmable", "categorie_d_entree"),
  unique ("rang")
);

create table monde."etre_envers" (
  "rang" bigint not null check ("rang" >= 0),
  "de" bigint not null check ("de" >= 0),
  "envers" bigint not null check ("envers" >= 0),
  "niveau" text check (length("niveau") > 0),
  "statut" text check (length("statut") > 0),
  "source" text check (length("source") > 0),
  primary key ("de", "envers"),
  unique ("rang")
);

create table monde."evenement_a_signaler" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."gabarit_de_quete" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "cle_de_texte" text not null check (length("cle_de_texte") > 0),
  "periode_de_declenchement" bigint not null check ("periode_de_declenchement" >= 0),
  "offres_maximales" bigint not null check ("offres_maximales" >= 0),
  "duree_de_validite" bigint not null check ("duree_de_validite" >= 0),
  "delai_de_livraison" bigint not null check ("delai_de_livraison" >= 0),
  "objets_demandes" jsonb,
  "chasse" boolean,
  "contrebande" boolean,
  "recompenses" jsonb,
  "sommes" jsonb,
  "statut" text check (length("statut") > 0),
  "source" text check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  "rapporter_colis" text check (length("rapporter_colis") > 0),
  "transporter_colis" text check (length("transporter_colis") > 0),
  primary key ("id"),
  unique ("rang"),
  check (num_nonnulls("transporter_colis", "objets_demandes", "chasse", "contrebande") = 1),
  check ("periode_de_declenchement" > 0),
  check ("offres_maximales" > 0),
  check ("duree_de_validite" > 0),
  check ("delai_de_livraison" > 0)
);

create table monde."genre_reserve" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."groupe_de_propulsion" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."groupe_propulsion_installe" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "utiliser_groupe_de_propulsion" text not null check (length("utiliser_groupe_de_propulsion") > 0),
  "utiliser_systeme_propulsion" bigint not null check ("utiliser_systeme_propulsion" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."installer_moteur_propulsion" (
  "rang" bigint not null check ("rang" >= 0),
  "composant" bigint not null check ("composant" >= 0),
  "moteur_de_propulsion" text not null check (length("moteur_de_propulsion") > 0),
  primary key ("composant", "moteur_de_propulsion"),
  unique ("rang")
);

create table monde."interface" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "equiper_lieu" bigint check ("equiper_lieu" >= 0),
  "etre_d_un_type_d_interface" text not null check (length("etre_d_un_type_d_interface") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."intrant_industriel" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "bien" bigint not null check ("bien" >= 0),
  "quantite_par_cycle" bigint not null check ("quantite_par_cycle" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "processus" bigint not null check ("processus" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."journal" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "detenir_droits" bigint not null check ("detenir_droits" >= 0),
  "placer_original" bigint not null check ("placer_original" >= 0),
  primary key ("id"),
  unique ("detenir_droits"),
  unique ("placer_original"),
  unique ("rang")
);

create table monde."journee_type" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "ordre" bigint not null check ("ordre" >= 0),
  "activite" text not null check (length("activite") > 0),
  "duree" bigint check ("duree" >= 0),
  "part" text check (length("part") > 0),
  "genre" text check (length("genre") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("ordre"),
  check ("part" in ('veille', 'reste')),
  check (num_nonnulls("duree", "part") <= 1)
);

create table monde."lieu" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "nom" text check (length("nom") > 0),
  "etablissement" text check (length("etablissement") > 0),
  "quartier" text check (length("quartier") > 0),
  "archetype" text check (length("archetype") > 0),
  "nombre_de_docks" bigint check ("nombre_de_docks" >= 0),
  "contenir_lieu" bigint check ("contenir_lieu" >= 0),
  "organisation_au_pouvoir" text check (length("organisation_au_pouvoir") > 0),
  "posseder_lieu_par_organisation" bigint check ("posseder_lieu_par_organisation" >= 0),
  "posseder_lieu_par_personnage" bigint check ("posseder_lieu_par_personnage" >= 0),
  "se_rattacher" text check (length("se_rattacher") > 0),
  "se_rattacher_ancrage" text check (length("se_rattacher_ancrage") > 0),
  "se_rattacher_distance" bigint check ("se_rattacher_distance" >= 0),
  "se_rattacher_angle" bigint check ("se_rattacher_angle" >= 0),
  primary key ("id"),
  unique ("rang"),
  check (num_nonnulls("posseder_lieu_par_organisation", "posseder_lieu_par_personnage") <= 1),
  check ("contenir_lieu" <> "id"),
  check ("se_rattacher_ancrage" in ('centre', 'rotation', 'alignment'))
);

create table monde."lieu_de_fret" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "zone" bigint not null check ("zone" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "desservir_en_fret" bigint not null check ("desservir_en_fret" >= 0),
  primary key ("id"),
  unique ("rang"),
  unique ("desservir_en_fret"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."lieu_de_travail" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "metier" text not null check (length("metier") > 0),
  "piece" text not null check (length("piece") > 0),
  "rang" bigint not null check ("rang" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."ligne_de_marche" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "stock_initial" bigint not null check ("stock_initial" >= 0),
  "prix_initial" bigint not null check ("prix_initial" >= 0),
  "production_par_periode" bigint not null check ("production_par_periode" >= 0),
  "duree_de_periode" bigint not null check ("duree_de_periode" >= 0),
  "premiere_echeance" bigint not null check ("premiere_echeance" >= 0),
  "consommation_de_reference" bigint not null check ("consommation_de_reference" >= 0),
  "prix_de_reference" bigint not null check ("prix_de_reference" >= 0),
  "sensibilite_de_la_consommation" bigint not null check ("sensibilite_de_la_consommation" >= 0),
  "couverture" bigint not null check ("couverture" >= 0),
  "sensibilite_du_prix" bigint not null check ("sensibilite_du_prix" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "porter_sur_bien" text not null check (length("porter_sur_bien") > 0),
  "tenir_marche" bigint not null check ("tenir_marche" >= 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("tenir_marche", "porter_sur_bien"),
  check ("duree_de_periode" > 0),
  check ("premiere_echeance" > 0),
  check ("prix_de_reference" > 0),
  check ("couverture" > 0)
);

create table monde."limite_de_vol" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "acceleration_maximale" bigint not null check ("acceleration_maximale" >= 0),
  "preavis_de_freinage" bigint not null check ("preavis_de_freinage" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("acceleration_maximale" > 0)
);

create table monde."manutention" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "exosquelette" text not null check (length("exosquelette") > 0),
  "duree_de_mouvement_de_rampe" bigint not null check ("duree_de_mouvement_de_rampe" >= 0),
  "duree_de_tache" bigint not null check ("duree_de_tache" >= 0),
  "duree_de_trajet_equipier" bigint not null check ("duree_de_trajet_equipier" >= 0),
  "probabilite_de_dommage" bigint not null check ("probabilite_de_dommage" >= 0),
  "fraction_de_dommage" bigint not null check ("fraction_de_dommage" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("duree_de_mouvement_de_rampe" > 0),
  check ("duree_de_tache" > 0),
  check ("duree_de_trajet_equipier" > 0)
);

create table monde."membre_groupe_propulsion" (
  "rang" bigint not null check ("rang" >= 0),
  "groupe_de_propulsion" text not null check (length("groupe_de_propulsion") > 0),
  "moteur_de_propulsion" text not null check (length("moteur_de_propulsion") > 0),
  primary key ("groupe_de_propulsion", "moteur_de_propulsion"),
  unique ("rang")
);

create table monde."membre_groupe_propulsion_installe" (
  "rang" bigint not null check ("rang" >= 0),
  "groupe_installe" bigint not null check ("groupe_installe" >= 0),
  "composant" bigint not null check ("composant" >= 0),
  primary key ("groupe_installe", "composant"),
  unique ("rang")
);

create table monde."memoire" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "se_trouver_memoire" bigint check ("se_trouver_memoire" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."metier_qui_commande" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."modele_de_foreuse" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "consommer_pieces" text not null check (length("consommer_pieces") > 0),
  "durer_entre_pannes" text not null check (length("durer_entre_pannes") > 0),
  "durer_reparation" text not null check (length("durer_reparation") > 0),
  "multiplier_fiabilite" text not null check (length("multiplier_fiabilite") > 0),
  "rendre" text not null check (length("rendre") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."modele_de_mine" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "stocker_jours" text not null check (length("stocker_jours") > 0),
  "equiper_mine" text not null check (length("equiper_mine") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."modele_de_robot" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."module" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "etat_initial" text not null check (length("etat_initial") > 0),
  "ecran" text check (length("ecran") > 0),
  "designation_d_ecran" text check (length("designation_d_ecran") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."module_installe" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "etat" text not null check (length("etat") > 0),
  "installer_module" text not null check (length("installer_module") > 0),
  "equiper_vaisseau" bigint not null check ("equiper_vaisseau" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."moteur_de_propulsion" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."motif_comptable" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "sens" text not null check (length("sens") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("sens" in ('creation', 'destruction'))
);

create table monde."motif_de_creation" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "admis_en_genese" bigint check ("admis_en_genese" >= 0),
  primary key ("id"),
  unique ("rang"),
  check ("admis_en_genese" in (0, 1))
);

create table monde."nature_de_detresse" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "code" bigint not null check ("code" >= 0),
  "designation" text not null check (length("designation") > 0),
  "code_de_transpondeur" bigint not null check ("code_de_transpondeur" >= 0),
  "reponse" text not null check (length("reponse") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("code"),
  check ("reponse" in ('transfert', 'remorquage', 'aucune')),
  check ("code" > 0),
  check ("code_de_transpondeur" > 0)
);

create table monde."objet" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "sprite" text check (length("sprite") > 0),
  "portable" boolean not null,
  "fonctions" jsonb not null,
  "statut" text check (length("statut") > 0),
  "source" text check (length("source") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."objet_personnel" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "quantite" bigint not null check ("quantite" >= 0),
  "emplacement" text not null check (length("emplacement") > 0),
  "module" bigint check ("module" >= 0),
  "appartenir_au_type" text not null check (length("appartenir_au_type") > 0),
  "reposer_dans_lieu" bigint check ("reposer_dans_lieu" >= 0),
  "etre_possede_par_personnage" bigint not null check ("etre_possede_par_personnage" >= 0),
  primary key ("id"),
  unique ("rang"),
  check ("quantite" > 0),
  check ("emplacement" in ('porte', 'placard', 'sol'))
);

create table monde."objet_trouvable" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "fonction_de_salle" text not null check (length("fonction_de_salle") > 0),
  "intervalle" bigint not null check ("intervalle" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  "trouver_objet" text not null check (length("trouver_objet") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("intervalle" > 0)
);

create table monde."offre_d_equipement" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "boutique" text not null check (length("boutique") > 0),
  "prix" bigint not null check ("prix" >= 0),
  "delai_de_pose" bigint not null check ("delai_de_pose" >= 0),
  "a_l_unite" boolean,
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  "poser_systeme" text not null check (length("poser_systeme") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("prix" > 0),
  check ("delai_de_pose" > 0)
);

create table monde."offre_d_objet" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "boutique" text not null check (length("boutique") > 0),
  "prix" bigint not null check ("prix" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  "vendre_objet" text not null check (length("vendre_objet") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("prix" > 0)
);

create table monde."offre_de_vaisseau" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "boutique" text not null check (length("boutique") > 0),
  "nom" text not null check (length("nom") > 0),
  "pavillon" text not null check (length("pavillon") > 0),
  "prix" bigint not null check ("prix" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  "motiver_la_vente" text not null check (length("motiver_la_vente") > 0),
  "vendre_vaisseau" text not null check (length("vendre_vaisseau") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("prix" > 0)
);

create table monde."offrir" (
  "rang" bigint not null check ("rang" >= 0),
  "classe_de_vaisseau" text not null check (length("classe_de_vaisseau") > 0),
  "sorte" text not null check (length("sorte") > 0),
  "emplacements" bigint not null check ("emplacements" >= 0),
  primary key ("classe_de_vaisseau", "sorte"),
  unique ("rang"),
  check ("emplacements" > 0)
);

create table monde."organisation" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "nom" text not null check (length("nom") > 0),
  "type" text not null check (length("type") > 0),
  "attacher_au_port" bigint check ("attacher_au_port" >= 0),
  "regir_organisation" bigint not null check ("regir_organisation" >= 0),
  "sieger" bigint check ("sieger" >= 0),
  primary key ("id"),
  unique ("nom"),
  unique ("regir_organisation"),
  unique ("rang"),
  check (num_nonnulls("sieger", "attacher_au_port") <= 1)
);

create table monde."parametre_affirmable" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "nom" text not null check (length("nom") > 0),
  "nature" text not null check (length("nature") > 0),
  "decrire_parametre" text not null check (length("decrire_parametre") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("nature" in ('text') or (starts_with("nature", 'entity:') and length("nature") > 7))
);

create table monde."parametre_de_message" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "nom" text not null check (length("nom") > 0),
  "source" text not null check (length("source") > 0),
  "definir_message" text not null check (length("definir_message") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("source" in ('base', 'tick', 'payload'))
);

create table monde."parole" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "occasion" text not null check (length("occasion") > 0),
  "variantes" bigint not null check ("variantes" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("variantes" > 0)
);

create table monde."pause" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "activite" text not null check (length("activite") > 0),
  "genre" text not null check (length("genre") > 0),
  "duree" bigint not null check ("duree" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("duree" > 0)
);

create table monde."percer" (
  "rang" bigint not null check ("rang" >= 0),
  "premiere_piece" text not null check (length("premiere_piece") > 0),
  "seconde_piece" text not null check (length("seconde_piece") > 0),
  "x" bigint not null check ("x" >= 0),
  "y" bigint not null check ("y" >= 0),
  "largeur" bigint not null check ("largeur" >= 0),
  "hauteur" bigint not null check ("hauteur" >= 0),
  primary key ("premiere_piece", "seconde_piece"),
  unique ("rang")
);

create table monde."personnage" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "nom" text not null check (length("nom") > 0),
  "statut" text check (length("statut") > 0),
  "etat" text check (length("etat") > 0),
  "metier" text check (length("metier") > 0),
  "appartenir_equipage" bigint check ("appartenir_equipage" >= 0),
  "capturer_par_organisation" bigint check ("capturer_par_organisation" >= 0),
  "capturer_par_equipage" bigint check ("capturer_par_equipage" >= 0),
  "commander" bigint check ("commander" >= 0),
  "controler" text check (length("controler") > 0),
  "detenir_autorite_organisation" bigint check ("detenir_autorite_organisation" >= 0),
  "detenir_autorite_organisation_fonction" text check (length("detenir_autorite_organisation_fonction") > 0),
  "detenir_autorite_organisation_duree" text check (length("detenir_autorite_organisation_duree") > 0),
  "detenir_autorite_equipage" bigint check ("detenir_autorite_equipage" >= 0),
  "detenir_autorite_equipage_fonction" text check (length("detenir_autorite_equipage_fonction") > 0),
  "detenir_autorite_equipage_duree" text check (length("detenir_autorite_equipage_duree") > 0),
  "preter_allegeance_personnage" bigint check ("preter_allegeance_personnage" >= 0),
  "se_trouver_personnage" bigint not null check ("se_trouver_personnage" >= 0),
  primary key ("id"),
  unique ("commander"),
  unique ("controler"),
  unique ("rang"),
  check (num_nonnulls("capturer_par_organisation", "capturer_par_equipage") <= 1),
  check (num_nonnulls("detenir_autorite_organisation", "detenir_autorite_equipage") <= 1),
  check ("detenir_autorite_organisation_fonction" is null or "detenir_autorite_organisation" is not null),
  check ("detenir_autorite_organisation_duree" is null or "detenir_autorite_organisation" is not null),
  check ("detenir_autorite_equipage_fonction" is null or "detenir_autorite_equipage" is not null),
  check ("detenir_autorite_equipage_duree" is null or "detenir_autorite_equipage" is not null)
);

create table monde."piece" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "type" text check (length("type") > 0),
  "contenu" text check (length("contenu") > 0),
  "joindre_piece" bigint not null check ("joindre_piece" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."piece_de_pont" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "genre" text not null check (length("genre") > 0),
  "x" bigint not null check ("x" >= 0),
  "y" bigint not null check ("y" >= 0),
  "largeur" bigint not null check ("largeur" >= 0),
  "hauteur" bigint not null check ("hauteur" >= 0),
  "cabine_privee" boolean,
  "composer_pont" text not null check (length("composer_pont") > 0),
  "loger_systeme" text check (length("loger_systeme") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."plein_initial" (
  "rang" bigint not null check ("rang" >= 0),
  "vaisseau" bigint not null check ("vaisseau" >= 0),
  "unite" text not null check (length("unite") > 0),
  "quantite" bigint not null check ("quantite" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("vaisseau", "unite"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("vaisseau")
);

create table monde."porte_exterieure" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "x" bigint not null check ("x" >= 0),
  "y" bigint not null check ("y" >= 0),
  "largeur" bigint not null check ("largeur" >= 0),
  "hauteur" bigint not null check ("hauteur" >= 0),
  "donner_sur" text not null check (length("donner_sur") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."prereglage" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "configurer" text not null check (length("configurer") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."processus_industriel" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "activite" bigint not null check ("activite" >= 0),
  "bien" bigint not null check ("bien" >= 0),
  "capacite_nominale" bigint not null check ("capacite_nominale" >= 0),
  "duree_de_periode" bigint not null check ("duree_de_periode" >= 0),
  "premiere_echeance" bigint not null check ("premiere_echeance" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "lieu" bigint not null check ("lieu" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."propriete" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "unite" text not null check (length("unite") > 0),
  "agregation" text not null check (length("agregation") > 0),
  "exigee" bigint not null check ("exigee" >= 0),
  primary key ("id"),
  unique ("rang"),
  check ("agregation" in ('somme', 'minimum', 'maximum')),
  check ("exigee" in (0, 1))
);

create table monde."regle_active" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "version" bigint not null check ("version" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."regle_d_engagement" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "posture" text check (length("posture") > 0),
  "condition" text check (length("condition") > 0),
  "seuil_de_gravite" bigint check ("seuil_de_gravite" >= 0),
  "attitude_visee" text check (length("attitude_visee") > 0),
  "statut" text check (length("statut") > 0),
  "source" text check (length("source") > 0),
  "porter_regle_d_engagement" bigint not null check ("porter_regle_d_engagement" >= 0),
  "viser_organisation" bigint check ("viser_organisation" >= 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."regle_de_consignation" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "type_de_fait" text not null check (length("type_de_fait") > 0),
  "identifiant_de_message" text not null check (length("identifiant_de_message") > 0),
  "classer_en" text not null check (length("classer_en") > 0),
  "consigner_selon" text not null check (length("consigner_selon") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."relier" (
  "rang" bigint not null check ("rang" >= 0),
  "interface" bigint not null check ("interface" >= 0),
  "interface_2" bigint not null check ("interface_2" >= 0),
  primary key ("interface", "interface_2"),
  unique ("rang")
);

create table monde."robot" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "modules" text check (length("modules") > 0),
  "installer_version" text not null check (length("installer_version") > 0),
  "installer_version_tick_d_installation" bigint check ("installer_version_tick_d_installation" >= 0),
  "porter_memoire" bigint check ("porter_memoire" >= 0),
  "servir_journal" bigint not null check ("servir_journal" >= 0),
  "servir_journal_date_de_synchronisation" bigint check ("servir_journal_date_de_synchronisation" >= 0),
  "se_trouver_robot" bigint not null check ("se_trouver_robot" >= 0),
  "equiper_robot" bigint not null check ("equiper_robot" >= 0),
  primary key ("id"),
  unique ("porter_memoire"),
  unique ("servir_journal"),
  unique ("equiper_robot"),
  unique ("rang")
);

create table monde."segment_trajectoire" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "tick_de_debut" bigint check ("tick_de_debut" >= 0),
  "etat_cinematique" text check (length("etat_cinematique") > 0),
  "manoeuvre" text check (length("manoeuvre") > 0),
  "en_vol" bigint check ("en_vol" >= 0),
  "suivre" bigint not null check ("suivre" >= 0),
  primary key ("id"),
  unique ("en_vol"),
  unique ("rang")
);

create table monde."service_de_depannage" (
  "rang" bigint not null check ("rang" >= 0),
  "vaisseau" bigint not null check ("vaisseau" >= 0),
  "base" bigint not null check ("base" >= 0),
  "acceleration" bigint not null check ("acceleration" >= 0),
  "prix_du_carburant" bigint not null check ("prix_du_carburant" >= 0),
  "marge_de_carburant" bigint not null check ("marge_de_carburant" >= 0),
  "duree_du_plein" bigint not null check ("duree_du_plein" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("vaisseau", "base"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("vaisseau"),
  check ("acceleration" > 0)
);

create table monde."service_de_ravitaillement" (
  "rang" bigint not null check ("rang" >= 0),
  "vaisseau" bigint not null check ("vaisseau" >= 0),
  "premier_lieu" bigint not null check ("premier_lieu" >= 0),
  "second_lieu" bigint not null check ("second_lieu" >= 0),
  "acceleration" bigint not null check ("acceleration" >= 0),
  "duree_par_caisson" bigint not null check ("duree_par_caisson" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("vaisseau", "premier_lieu", "second_lieu"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  unique ("vaisseau"),
  check ("premier_lieu" <> "second_lieu"),
  check ("acceleration" > 0),
  check ("duree_par_caisson" > 0)
);

create table monde."sorte" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "appartenir" text not null check (length("appartenir") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."source_de_pieces" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "approvisionner" text not null check (length("approvisionner") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."statuts" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "chef" text check (length("chef") > 0),
  "interim" text check (length("interim") > 0),
  "succession" text check (length("succession") > 0),
  "admission" text check (length("admission") > 0),
  "revision" text check (length("revision") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."systeme" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "comprendre_systeme" bigint not null check ("comprendre_systeme" >= 0),
  "concretiser_systeme" text not null check (length("concretiser_systeme") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."systeme_embarque" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "etat_initial" text not null check (length("etat_initial") > 0),
  "ecran" text check (length("ecran") > 0),
  "designation_d_ecran" text check (length("designation_d_ecran") > 0),
  "avoir_sorte" text not null check (length("avoir_sorte") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."tarif_de_zone" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "premiere_zone" bigint not null check ("premiere_zone" >= 0),
  "seconde_zone" bigint not null check ("seconde_zone" >= 0),
  "tarif" bigint not null check ("tarif" >= 0),
  "frais_de_trajet" bigint not null check ("frais_de_trajet" >= 0),
  "charge_complete" bigint not null check ("charge_complete" >= 0),
  "part_equipage" bigint not null check ("part_equipage" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  "provisoire" text check (length("provisoire") > 0),
  "remplace_par" text check (length("remplace_par") > 0),
  primary key ("id"),
  unique ("rang"),
  unique ("premiere_zone", "seconde_zone"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("charge_complete" > 0)
);

create table monde."type_affirmable" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text check (length("designation") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."type_d_interface" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  primary key ("id"),
  unique ("rang")
);

create table monde."unite" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "designation" text not null check (length("designation") > 0),
  "decimales" bigint not null check ("decimales" >= 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF')),
  check ("decimales" <= 18)
);

create table monde."vaisseau" (
  "rang" bigint not null check ("rang" >= 0),
  "id" bigint not null check ("id" >= 0),
  "identite_permanente" text not null check (length("identite_permanente") > 0),
  "nom" text not null check (length("nom") > 0),
  "pavillon" text not null check (length("pavillon") > 0),
  "amarrer" bigint check ("amarrer" >= 0),
  "amarrer_numero_de_dock" bigint check ("amarrer_numero_de_dock" >= 0),
  "appliquer_prereglage" text check (length("appliquer_prereglage") > 0),
  "attendre" bigint check ("attendre" >= 0),
  "attendre_depuis_le_tick" bigint check ("attendre_depuis_le_tick" >= 0),
  "constituer_lieu" bigint not null check ("constituer_lieu" >= 0),
  "posseder_par_organisation" bigint check ("posseder_par_organisation" >= 0),
  "posseder_par_personnage" bigint check ("posseder_par_personnage" >= 0),
  "etre_de_classe" text not null check (length("etre_de_classe") > 0),
  primary key ("id"),
  unique ("constituer_lieu"),
  unique ("rang"),
  check (num_nonnulls("posseder_par_organisation", "posseder_par_personnage") = 1),
  check ("amarrer" <> "constituer_lieu")
);

create table monde."valeur_sourcee" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "valeur" bigint not null check ("valeur" >= 0),
  "unite" text not null check (length("unite") > 0),
  "statut" text not null check (length("statut") > 0),
  "source" text not null check (length("source") > 0),
  primary key ("id"),
  unique ("rang"),
  check ("statut" in ('RÉEL', 'PROJECTION', 'FICTION DOCUMENTÉE PROVISOIRE', 'SOURCE À VÉRIFIER', 'DÉCISION DE CONCEPTION', 'CHOIX FICTIF'))
);

create table monde."version_de_modele_de_robot" (
  "rang" bigint not null check ("rang" >= 0),
  "id" text not null check (length("id") > 0),
  "numero_de_version" bigint not null check ("numero_de_version" >= 0),
  "versionner" text not null check (length("versionner") > 0),
  primary key ("id"),
  unique ("rang"),
  unique ("versionner", "numero_de_version")
);

create table monde."parametre" (
  "nom" text primary key check (length("nom") > 0),
  "contenu" json not null
);

create table monde."import" (
  "fichier" text primary key check (length("fichier") > 0),
  "empreinte" text not null check ("empreinte" ~ '^[0-9a-f]{64}$')
);

alter table monde."alarme" add foreign key ("concerner")
  references monde."composant" ("id") deferrable initially deferred;

alter table monde."annotation" add foreign key ("annoter")
  references monde."entree" ("id") deferrable initially deferred;

alter table monde."annotation" add foreign key ("rediger_annotation")
  references monde."personnage" ("id") deferrable initially deferred;

alter table monde."asteroide" add foreign key ("contenir_reserve")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."caisse" add foreign key ("lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."caisse" add foreign key ("unite")
  references monde."unite" ("id") deferrable initially deferred;

alter table monde."caisse_d_organisation" add foreign key ("organisation")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."caisse_d_organisation" add foreign key ("unite")
  references monde."unite" ("id") deferrable initially deferred;

alter table monde."caisse_de_personnage" add foreign key ("personnage")
  references monde."personnage" ("id") deferrable initially deferred;

alter table monde."caisse_de_personnage" add foreign key ("unite")
  references monde."unite" ("id") deferrable initially deferred;

alter table monde."caisson" add foreign key ("ranger")
  references monde."module_installe" ("id") deferrable initially deferred;

alter table monde."categorie_de_population" add foreign key ("motif_de_depart")
  references monde."motif_comptable" ("id") deferrable initially deferred;

alter table monde."categorie_de_population" add foreign key ("motif_de_mort")
  references monde."motif_comptable" ("id") deferrable initially deferred;

alter table monde."categorie_de_population" add foreign key ("motif_de_naissance")
  references monde."motif_comptable" ("id") deferrable initially deferred;

alter table monde."classer" add foreign key ("classe_de_vaisseau")
  references monde."classe_de_vaisseau" ("id") deferrable initially deferred;

alter table monde."classer" add foreign key ("categorie_de_systeme")
  references monde."categorie_de_systeme" ("id") deferrable initially deferred;

alter table monde."cohorte" add foreign key ("habiter")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."cohorte" add foreign key ("relever_de")
  references monde."categorie_de_population" ("id") deferrable initially deferred;

alter table monde."composant" add foreign key ("deposer_composant")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."composant" add foreign key ("installer_systeme")
  references monde."systeme_embarque" ("id") deferrable initially deferred;

alter table monde."composant" add foreign key ("integrer_composant")
  references monde."systeme" ("id") deferrable initially deferred;

alter table monde."consommation_par_habitant" add foreign key ("categorie_de_population")
  references monde."categorie_de_population" ("id") deferrable initially deferred;

alter table monde."consommation_par_habitant" add foreign key ("bien")
  references monde."bien" ("id") deferrable initially deferred;

alter table monde."contrat_de_livraison" add foreign key ("comptoir_destination")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."contrat_de_livraison" add foreign key ("comptoir_offre")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."contrat_de_livraison" add foreign key ("emetteur")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."corps" add foreign key ("orbiter")
  references monde."corps" ("id") deferrable initially deferred;

alter table monde."cran_de_groupe_propulsion" add foreign key ("groupe_de_propulsion")
  references monde."groupe_de_propulsion" ("id") deferrable initially deferred;

alter table monde."cran_de_propulsion" add foreign key ("moteur_de_propulsion")
  references monde."moteur_de_propulsion" ("id") deferrable initially deferred;

alter table monde."declarer_classe" add foreign key ("classe_de_vaisseau")
  references monde."classe_de_vaisseau" ("id") deferrable initially deferred;

alter table monde."declarer_classe" add foreign key ("propriete")
  references monde."propriete" ("id") deferrable initially deferred;

alter table monde."declarer_module" add foreign key ("module")
  references monde."module" ("id") deferrable initially deferred;

alter table monde."declarer_module" add foreign key ("propriete")
  references monde."propriete" ("id") deferrable initially deferred;

alter table monde."declarer_systeme" add foreign key ("systeme_embarque")
  references monde."systeme_embarque" ("id") deferrable initially deferred;

alter table monde."declarer_systeme" add foreign key ("propriete")
  references monde."propriete" ("id") deferrable initially deferred;

alter table monde."dotation_de_depart" add foreign key ("doter")
  references monde."objet" ("id") deferrable initially deferred;

alter table monde."emporter_module" add foreign key ("prereglage")
  references monde."prereglage" ("id") deferrable initially deferred;

alter table monde."emporter_module" add foreign key ("module")
  references monde."module" ("id") deferrable initially deferred;

alter table monde."emporter_systeme" add foreign key ("prereglage")
  references monde."prereglage" ("id") deferrable initially deferred;

alter table monde."emporter_systeme" add foreign key ("systeme_embarque")
  references monde."systeme_embarque" ("id") deferrable initially deferred;

alter table monde."entree" add foreign key ("contenir_entree")
  references monde."journal" ("id") deferrable initially deferred;

alter table monde."entree" add foreign key ("ecrire_personnage")
  references monde."personnage" ("id") deferrable initially deferred;

alter table monde."entree" add foreign key ("ecrire_robot")
  references monde."robot" ("id") deferrable initially deferred;

alter table monde."equipage" add foreign key ("exploiter")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."equipage" add foreign key ("preter_allegeance_equipage")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."etre_affirmable" add foreign key ("type_affirmable")
  references monde."type_affirmable" ("id") deferrable initially deferred;

alter table monde."etre_affirmable" add foreign key ("categorie_d_entree")
  references monde."categorie_d_entree" ("id") deferrable initially deferred;

alter table monde."etre_envers" add foreign key ("de")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."etre_envers" add foreign key ("envers")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."gabarit_de_quete" add foreign key ("rapporter_colis")
  references monde."objet" ("id") deferrable initially deferred;

alter table monde."gabarit_de_quete" add foreign key ("transporter_colis")
  references monde."objet" ("id") deferrable initially deferred;

alter table monde."groupe_propulsion_installe" add foreign key ("utiliser_groupe_de_propulsion")
  references monde."groupe_de_propulsion" ("id") deferrable initially deferred;

alter table monde."groupe_propulsion_installe" add foreign key ("utiliser_systeme_propulsion")
  references monde."systeme" ("id") deferrable initially deferred;

alter table monde."installer_moteur_propulsion" add foreign key ("composant")
  references monde."composant" ("id") deferrable initially deferred;

alter table monde."installer_moteur_propulsion" add foreign key ("moteur_de_propulsion")
  references monde."moteur_de_propulsion" ("id") deferrable initially deferred;

alter table monde."interface" add foreign key ("equiper_lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."interface" add foreign key ("etre_d_un_type_d_interface")
  references monde."type_d_interface" ("id") deferrable initially deferred;

alter table monde."intrant_industriel" add foreign key ("processus")
  references monde."processus_industriel" ("id") deferrable initially deferred;

alter table monde."journal" add foreign key ("detenir_droits")
  references monde."personnage" ("id") deferrable initially deferred;

alter table monde."journal" add foreign key ("placer_original")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."lieu" add foreign key ("contenir_lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."lieu" add foreign key ("posseder_lieu_par_organisation")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."lieu" add foreign key ("posseder_lieu_par_personnage")
  references monde."personnage" ("id") deferrable initially deferred;

alter table monde."lieu" add foreign key ("se_rattacher")
  references monde."corps" ("id") deferrable initially deferred;

alter table monde."lieu_de_fret" add foreign key ("desservir_en_fret")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."ligne_de_marche" add foreign key ("porter_sur_bien")
  references monde."bien" ("id") deferrable initially deferred;

alter table monde."ligne_de_marche" add foreign key ("tenir_marche")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."membre_groupe_propulsion" add foreign key ("groupe_de_propulsion")
  references monde."groupe_de_propulsion" ("id") deferrable initially deferred;

alter table monde."membre_groupe_propulsion" add foreign key ("moteur_de_propulsion")
  references monde."moteur_de_propulsion" ("id") deferrable initially deferred;

alter table monde."membre_groupe_propulsion_installe" add foreign key ("groupe_installe")
  references monde."groupe_propulsion_installe" ("id") deferrable initially deferred;

alter table monde."membre_groupe_propulsion_installe" add foreign key ("composant")
  references monde."composant" ("id") deferrable initially deferred;

alter table monde."memoire" add foreign key ("se_trouver_memoire")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."modele_de_foreuse" add foreign key ("consommer_pieces")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."modele_de_foreuse" add foreign key ("durer_entre_pannes")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."modele_de_foreuse" add foreign key ("durer_reparation")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."modele_de_foreuse" add foreign key ("multiplier_fiabilite")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."modele_de_foreuse" add foreign key ("rendre")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."modele_de_mine" add foreign key ("stocker_jours")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."modele_de_mine" add foreign key ("equiper_mine")
  references monde."modele_de_foreuse" ("id") deferrable initially deferred;

alter table monde."module_installe" add foreign key ("installer_module")
  references monde."module" ("id") deferrable initially deferred;

alter table monde."module_installe" add foreign key ("equiper_vaisseau")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."objet_personnel" add foreign key ("appartenir_au_type")
  references monde."objet" ("id") deferrable initially deferred;

alter table monde."objet_personnel" add foreign key ("reposer_dans_lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."objet_personnel" add foreign key ("etre_possede_par_personnage")
  references monde."personnage" ("id") deferrable initially deferred;

alter table monde."objet_trouvable" add foreign key ("trouver_objet")
  references monde."objet" ("id") deferrable initially deferred;

alter table monde."offre_d_equipement" add foreign key ("poser_systeme")
  references monde."systeme_embarque" ("id") deferrable initially deferred;

alter table monde."offre_d_objet" add foreign key ("vendre_objet")
  references monde."objet" ("id") deferrable initially deferred;

alter table monde."offre_de_vaisseau" add foreign key ("motiver_la_vente")
  references monde."motif_de_creation" ("id") deferrable initially deferred;

alter table monde."offre_de_vaisseau" add foreign key ("vendre_vaisseau")
  references monde."prereglage" ("id") deferrable initially deferred;

alter table monde."offrir" add foreign key ("classe_de_vaisseau")
  references monde."classe_de_vaisseau" ("id") deferrable initially deferred;

alter table monde."offrir" add foreign key ("sorte")
  references monde."sorte" ("id") deferrable initially deferred;

alter table monde."organisation" add foreign key ("attacher_au_port")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."organisation" add foreign key ("regir_organisation")
  references monde."statuts" ("id") deferrable initially deferred;

alter table monde."organisation" add foreign key ("sieger")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."parametre_affirmable" add foreign key ("decrire_parametre")
  references monde."type_affirmable" ("id") deferrable initially deferred;

alter table monde."parametre_de_message" add foreign key ("definir_message")
  references monde."regle_de_consignation" ("id") deferrable initially deferred;

alter table monde."percer" add foreign key ("premiere_piece")
  references monde."piece_de_pont" ("id") deferrable initially deferred;

alter table monde."percer" add foreign key ("seconde_piece")
  references monde."piece_de_pont" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("appartenir_equipage")
  references monde."equipage" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("capturer_par_organisation")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("capturer_par_equipage")
  references monde."equipage" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("commander")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("detenir_autorite_organisation")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("detenir_autorite_equipage")
  references monde."equipage" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("preter_allegeance_personnage")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."personnage" add foreign key ("se_trouver_personnage")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."piece" add foreign key ("joindre_piece")
  references monde."journal" ("id") deferrable initially deferred;

alter table monde."piece_de_pont" add foreign key ("composer_pont")
  references monde."classe_de_vaisseau" ("id") deferrable initially deferred;

alter table monde."piece_de_pont" add foreign key ("loger_systeme")
  references monde."categorie_de_systeme" ("id") deferrable initially deferred;

alter table monde."plein_initial" add foreign key ("vaisseau")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."plein_initial" add foreign key ("unite")
  references monde."unite" ("id") deferrable initially deferred;

alter table monde."porte_exterieure" add foreign key ("donner_sur")
  references monde."piece_de_pont" ("id") deferrable initially deferred;

alter table monde."prereglage" add foreign key ("configurer")
  references monde."classe_de_vaisseau" ("id") deferrable initially deferred;

alter table monde."processus_industriel" add foreign key ("lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."regle_d_engagement" add foreign key ("porter_regle_d_engagement")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."regle_d_engagement" add foreign key ("viser_organisation")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."regle_de_consignation" add foreign key ("classer_en")
  references monde."categorie_d_entree" ("id") deferrable initially deferred;

alter table monde."regle_de_consignation" add foreign key ("consigner_selon")
  references monde."version_de_modele_de_robot" ("id") deferrable initially deferred;

alter table monde."relier" add foreign key ("interface")
  references monde."interface" ("id") deferrable initially deferred;

alter table monde."relier" add foreign key ("interface_2")
  references monde."interface" ("id") deferrable initially deferred;

alter table monde."robot" add foreign key ("installer_version")
  references monde."version_de_modele_de_robot" ("id") deferrable initially deferred;

alter table monde."robot" add foreign key ("porter_memoire")
  references monde."memoire" ("id") deferrable initially deferred;

alter table monde."robot" add foreign key ("servir_journal")
  references monde."journal" ("id") deferrable initially deferred;

alter table monde."robot" add foreign key ("se_trouver_robot")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."robot" add foreign key ("equiper_robot")
  references monde."interface" ("id") deferrable initially deferred;

alter table monde."segment_trajectoire" add foreign key ("en_vol")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."segment_trajectoire" add foreign key ("suivre")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."service_de_depannage" add foreign key ("vaisseau")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."service_de_depannage" add foreign key ("base")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."service_de_ravitaillement" add foreign key ("vaisseau")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."service_de_ravitaillement" add foreign key ("premier_lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."service_de_ravitaillement" add foreign key ("second_lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."sorte" add foreign key ("appartenir")
  references monde."categorie_de_systeme" ("id") deferrable initially deferred;

alter table monde."source_de_pieces" add foreign key ("approvisionner")
  references monde."valeur_sourcee" ("id") deferrable initially deferred;

alter table monde."systeme" add foreign key ("comprendre_systeme")
  references monde."vaisseau" ("id") deferrable initially deferred;

alter table monde."systeme" add foreign key ("concretiser_systeme")
  references monde."categorie_de_systeme" ("id") deferrable initially deferred;

alter table monde."systeme_embarque" add foreign key ("avoir_sorte")
  references monde."sorte" ("id") deferrable initially deferred;

alter table monde."vaisseau" add foreign key ("amarrer")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."vaisseau" add foreign key ("appliquer_prereglage")
  references monde."prereglage" ("id") deferrable initially deferred;

alter table monde."vaisseau" add foreign key ("attendre")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."vaisseau" add foreign key ("constituer_lieu")
  references monde."lieu" ("id") deferrable initially deferred;

alter table monde."vaisseau" add foreign key ("posseder_par_organisation")
  references monde."organisation" ("id") deferrable initially deferred;

alter table monde."vaisseau" add foreign key ("posseder_par_personnage")
  references monde."personnage" ("id") deferrable initially deferred;

alter table monde."vaisseau" add foreign key ("etre_de_classe")
  references monde."classe_de_vaisseau" ("id") deferrable initially deferred;

alter table monde."version_de_modele_de_robot" add foreign key ("versionner")
  references monde."modele_de_robot" ("id") deferrable initially deferred;
