//! Pourcentage de match d'une offre, calculé UNIQUEMENT depuis l'appréciation exigence par exigence
//! (jamais sans exigences derrière, jamais sans CV).
//!
//! - deux parts : le **cœur du métier** (exigences centrales) compte pour 60 %, le reste pour 40 %
//!   (une offre de développeur Rust sans Rust ne peut pas afficher 70 %) ; s'il n'y a qu'une part, elle
//!   compte seule ;
//! - dans chaque part, poids : obligatoire 2, souhaitée 1 ; points : remplie 1, partielle ½, manquante 0 ;
//! - « à vérifier » n'entre pas dans le % : compté à part, et la fourchette dit ce que deviendrait le %
//!   si tous ces points étaient manquants (bas) ou remplis (haut) ;
//! - une exigence CENTRALE manquante (donc obligatoire, et l'offre écartée) plafonne le % à
//!   `PLAFOND_COEUR_MANQUANT` : une offre écartée ne doit jamais afficher « à moitié bon ».

use serde::Serialize;

use crate::appreciation::Appreciation;
use crate::exigence::{Exigence, Statut};

/// Poids d'une exigence obligatoire.
pub const POIDS_OBLIGATOIRE: u32 = 2;
/// Poids d'une exigence souhaitée.
pub const POIDS_SOUHAITEE: u32 = 1;
/// Part du cœur du métier (exigences centrales) dans le %.
pub const PART_COEUR: f64 = 0.6;
/// % maximal quand une exigence centrale manque (l'offre est alors écartée par la porte).
pub const PLAFOND_COEUR_MANQUANT: u8 = 40;
/// Nombre de raisons gardées pour la carte.
const RAISONS_MAX: usize = 3;

/// Une raison du %, tirée d'une exigence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Raison {
    /// Libellé de l'exigence.
    pub libelle: String,
    /// Statut après la porte.
    pub statut: Statut,
    /// Obligatoire ou souhaitée.
    pub obligatoire: bool,
    /// Exigence centrale.
    pub central: bool,
}

/// Le % de match et ce qui le justifie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScoreMatch {
    /// Pourcentage (0 à 100) ; absent si aucune exigence n'est tranchée (tout est « à vérifier »).
    pub pourcentage: Option<u8>,
    /// Pourcentage si tous les points « à vérifier » étaient manquants.
    pub bas: u8,
    /// Pourcentage si tous les points « à vérifier » étaient remplis.
    pub haut: u8,
    /// Exigences tranchées (remplies, partielles, manquantes).
    pub tranchees: usize,
    /// Exigences « à vérifier », comptées à part.
    pub a_verifier: usize,
    /// Remplies, partielles, manquantes.
    pub remplies: usize,
    /// Partielles.
    pub partielles: usize,
    /// Manquantes.
    pub manquantes: usize,
    /// Raisons principales (manques obligatoires d'abord, puis partielles, puis preuves centrales).
    pub raisons: Vec<Raison>,
    /// Plafond appliqué (exigence centrale manquante), sinon absent.
    pub plafond: Option<u8>,
    /// Exigences centrales manquantes (cause du plafond).
    pub coeur_manquant: Vec<String>,
}

fn poids(e: &Exigence) -> u32 {
    if e.obligatoire {
        POIDS_OBLIGATOIRE
    } else {
        POIDS_SOUHAITEE
    }
}

/// Points obtenus, en demi-points (remplie 2, partielle 1, manquante 0).
fn demi_points(s: Statut) -> Option<u32> {
    match s {
        Statut::Ok => Some(2),
        Statut::Partiel => Some(1),
        Statut::Manque => Some(0),
        Statut::AVerifier | Statut::SansCv => None,
    }
}

/// Une part du % (cœur ou reste) : demi-points obtenus, poids tranchés, poids à vérifier.
#[derive(Default, Clone, Copy)]
struct Part {
    obtenus: u32,
    total: u32,
    doute: u32,
}

impl Part {
    fn ajouter(&mut self, e: &Exigence) {
        match demi_points(e.statut) {
            Some(p) => {
                self.obtenus += p * poids(e);
                self.total += poids(e);
            }
            None if e.statut == Statut::AVerifier => self.doute += poids(e),
            None => {}
        }
    }

    /// Fraction obtenue (0 à 1) ; `doute_en` = demi-points donnés à chaque point à vérifier
    /// (`None` : ils sont laissés de côté).
    fn fraction(self, doute_en: Option<u32>) -> Option<f64> {
        let (obtenus, total) = match doute_en {
            None => (self.obtenus, self.total),
            Some(d) => (self.obtenus + d * self.doute, self.total + self.doute),
        };
        (total > 0).then(|| f64::from(obtenus) / f64::from(2 * total))
    }
}

/// Combine les deux parts en pourcentage arrondi.
fn combiner(coeur: Option<f64>, reste: Option<f64>) -> Option<u8> {
    let f = match (coeur, reste) {
        (Some(c), Some(r)) => PART_COEUR * c + (1.0 - PART_COEUR) * r,
        (Some(x), None) | (None, Some(x)) => x,
        (None, None) => return None,
    };
    let p = (f * 100.0).round().clamp(0.0, 100.0);
    // Valeur bornée à 0..=100 juste au-dessus : la conversion ne perd rien.
    Some(p as u8)
}

/// Rang d'une exigence dans les raisons (plus petit = plus important).
fn rang(e: &Exigence) -> u8 {
    match (e.statut, e.obligatoire, e.central) {
        (Statut::Manque, true, true) => 0,
        (Statut::Manque, true, false) => 1,
        (Statut::Partiel, true, _) => 2,
        (Statut::Ok, _, true) => 3,
        (Statut::Ok, true, false) => 4,
        (Statut::Manque, false, _) => 5,
        (Statut::Partiel, false, _) => 6,
        _ => 7,
    }
}

/// Calcule le % de match d'une appréciation. `avec_cv` faux → aucun %.
#[must_use]
pub fn calculer(appreciation: &Appreciation, avec_cv: bool) -> Option<ScoreMatch> {
    if !avec_cv || appreciation.exigences.is_empty() {
        return None;
    }
    let ex = &appreciation.exigences;
    let (mut coeur, mut reste) = (Part::default(), Part::default());
    for e in ex {
        if e.central {
            coeur.ajouter(e);
        } else {
            reste.ajouter(e);
        }
    }
    let coeur_manquant: Vec<String> = ex
        .iter()
        .filter(|e| e.central && e.statut == Statut::Manque)
        .map(|e| e.libelle.clone())
        .collect();
    let plafond = (!coeur_manquant.is_empty()).then_some(PLAFOND_COEUR_MANQUANT);
    let pct = |d: Option<u32>| {
        combiner(coeur.fraction(d), reste.fraction(d)).map(|p| plafond.map_or(p, |m| p.min(m)))
    };
    let compte = |s: Statut| ex.iter().filter(|e| e.statut == s).count();
    let tranchees = compte(Statut::Ok) + compte(Statut::Partiel) + compte(Statut::Manque);
    let mut tri: Vec<&Exigence> = ex.iter().filter(|e| rang(e) < 7).collect();
    tri.sort_by_key(|e| rang(e));
    Some(ScoreMatch {
        pourcentage: pct(None),
        bas: pct(Some(0)).unwrap_or(0),
        haut: pct(Some(2)).unwrap_or(0),
        tranchees,
        a_verifier: compte(Statut::AVerifier),
        remplies: compte(Statut::Ok),
        partielles: compte(Statut::Partiel),
        manquantes: compte(Statut::Manque),
        raisons: tri
            .into_iter()
            .take(RAISONS_MAX)
            .map(|e| Raison {
                libelle: e.libelle.clone(),
                statut: e.statut,
                obligatoire: e.obligatoire,
                central: e.central,
            })
            .collect(),
        plafond,
        coeur_manquant,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appreciation::{Auteur, Verdict};
    use crate::exigence::Nature;

    fn ex(libelle: &str, statut: Statut, obligatoire: bool) -> Exigence {
        Exigence {
            libelle: libelle.into(),
            citation_offre: String::new(),
            terme: String::new(),
            citation_cv: String::new(),
            statut,
            central: false,
            obligatoire,
            nature: Nature::Competence,
            alternatives: vec![],
            note: String::new(),
        }
    }

    fn appreciation(exigences: Vec<Exigence>) -> Appreciation {
        Appreciation {
            besoin: "b".into(),
            apport: "a".into(),
            exigences,
            verdict: Verdict::AVerifier,
            doute: None,
            alertes: vec![],
            auteur: Auteur::Humain,
            date: String::new(),
        }
    }

    #[test]
    fn obligatoires_pesent_plus_que_souhaitees() {
        // Obligatoire remplie (2/2) + souhaitée manquante (0/1) = 2/3 = 67 %.
        let a = appreciation(vec![
            ex("Python", Statut::Ok, true),
            ex("Kafka", Statut::Manque, false),
        ]);
        assert_eq!(calculer(&a, true).and_then(|s| s.pourcentage), Some(67));
        // L'inverse : 1/3 = 33 %.
        let a = appreciation(vec![
            ex("Python", Statut::Manque, true),
            ex("Kafka", Statut::Ok, false),
        ]);
        assert_eq!(calculer(&a, true).and_then(|s| s.pourcentage), Some(33));
    }

    #[test]
    fn partielle_vaut_moitie() {
        let a = appreciation(vec![ex("Python", Statut::Partiel, true)]);
        assert_eq!(calculer(&a, true).and_then(|s| s.pourcentage), Some(50));
    }

    #[test]
    fn a_verifier_compte_a_part_avec_fourchette() {
        let a = appreciation(vec![
            ex("Python", Statut::Ok, true),
            ex("SQL", Statut::AVerifier, true),
        ]);
        let s = calculer(&a, true).expect("score");
        assert_eq!(s.pourcentage, Some(100));
        assert_eq!((s.bas, s.haut, s.a_verifier), (50, 100, 1));
    }

    #[test]
    fn tout_a_verifier_pas_de_pourcentage() {
        let a = appreciation(vec![ex("Python", Statut::AVerifier, true)]);
        let s = calculer(&a, true).expect("score");
        assert_eq!(s.pourcentage, None);
    }

    #[test]
    fn sans_cv_pas_de_pourcentage() {
        let a = appreciation(vec![ex("Python", Statut::Ok, true)]);
        assert!(calculer(&a, false).is_none());
    }

    #[test]
    fn coeur_du_metier_manquant_tire_le_pourcentage_vers_le_bas() {
        // Offre de développeur Rust, candidate sans Rust mais avec tout le reste (cas réel du 14/12).
        let mut rust = ex("Rust", Statut::Manque, true);
        rust.central = true;
        let a = appreciation(vec![
            rust,
            ex("Tests unitaires", Statut::Ok, true),
            ex("Revues de code", Statut::Ok, true),
            ex("Git", Statut::Ok, true),
            ex("Multiplateforme", Statut::Partiel, true),
        ]);
        let p = calculer(&a, true).and_then(|s| s.pourcentage).expect("%");
        assert_eq!(p, 35, "0 % de cœur × 60 + 87,5 % du reste × 40");
    }

    #[test]
    fn centrale_manquante_plafonne_le_pourcentage() {
        // Cas réel du 14/12 (TSE France) : 2 centrales sur 3 manquent, le reste remonte à 50 %.
        let central = |l: &str, s: Statut| {
            let mut e = ex(l, s, true);
            e.central = true;
            e
        };
        let a = appreciation(vec![
            central("Administration Linux", Statut::Partiel),
            central("Administration Windows", Statut::Manque),
            central("PHP", Statut::Manque),
            ex("Anglais", Statut::Ok, true),
            ex("Script", Statut::Ok, true),
            ex("Support", Statut::AVerifier, true),
        ]);
        let s = calculer(&a, true).expect("score");
        assert!(s.pourcentage.is_some_and(|p| p <= PLAFOND_COEUR_MANQUANT));
        assert!(s.haut <= PLAFOND_COEUR_MANQUANT && s.bas <= s.haut);
        assert_eq!(s.plafond, Some(PLAFOND_COEUR_MANQUANT));
        assert_eq!(s.coeur_manquant, vec!["Administration Windows", "PHP"]);
        assert_eq!(s.raisons[0].libelle, "Administration Windows");
        // Sans centrale manquante : pas de plafond.
        let a = appreciation(vec![central("Python", Statut::Ok), ex("Kafka", Statut::Manque, false)]);
        assert_eq!(calculer(&a, true).expect("score").plafond, None);
    }

    #[test]
    fn raisons_manques_obligatoires_d_abord() {
        let a = appreciation(vec![
            ex("Python", Statut::Ok, true),
            ex("Java", Statut::Manque, true),
            ex("Kafka", Statut::Manque, false),
        ]);
        let s = calculer(&a, true).expect("score");
        assert_eq!(s.raisons[0].libelle, "Java");
    }
}
