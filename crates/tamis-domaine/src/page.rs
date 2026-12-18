//! Page d'annonce lue en Markdown : intitulé, entreprise et lieu tirés de la PAGE (titre `#`, champs
//! « **Lieu** : … ») avant le titre du résultat Google ; nettoyage des menus et des « offres
//! similaires » collés autour de l'annonce. Règles pures : rien n'est deviné, une valeur absente reste
//! vide. (Le JSON-LD `JobPosting` n'existe pas dans le Markdown rendu par Bright Data : pas lu ici.)

use crate::annonce::titre_et_entreprise;
use crate::texte::plier;

/// Lignes de tête parcourues pour trouver le titre `#` de l'annonce.
const LIGNES_TETE: usize = 120;

/// Titres de section qui ouvrent la liste des AUTRES offres du site (texte plié).
const AUTRES_OFFRES: [&str; 8] = [
    "pourraient aussi vous correspondre",
    "offres similaires",
    "offres d'emploi similaires",
    "vous pourriez aussi aimer",
    "autres offres",
    "similar jobs",
    "parcourir plus d'offres",
    "ces offres pourraient",
];

/// Ce que la page dit d'elle-même.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnTete {
    /// Intitulé.
    pub titre: String,
    /// Entreprise (vide si la page ne la donne pas).
    pub entreprise: String,
    /// Lieu (vide si la page ne le donne pas en champ).
    pub lieu: String,
}

/// Retire liens Markdown (`[texte](adresse)` → texte), images et échappements (`\-`).
fn sans_balisage(ligne: &str) -> String {
    let mut s = ligne.replace("\\-", "-").replace("**", "");
    while let Some(debut) = s.find("![") {
        let Some(fin) = s[debut..].find(')') else { break };
        s.replace_range(debut..debut + fin + 1, "");
    }
    while let (Some(a), Some(b)) = (s.find('['), s.find("](")) {
        if b < a {
            break;
        }
        let Some(c) = s[b..].find(')') else { break };
        let texte = s[a + 1..b].to_string();
        s.replace_range(a..b + c + 1, &texte);
    }
    s.trim().to_string()
}

/// Ligne faite seulement de liens ou d'images (menu, pied de page) : rien d'autre que des puces.
#[must_use]
pub fn ligne_de_menu(ligne: &str) -> bool {
    let t = ligne.trim();
    if !t.contains("](") {
        return false;
    }
    let mut reste = t.to_string();
    while let Some(a) = reste.find('[') {
        let Some(b) = reste[a..].find("](").map(|i| a + i) else { break };
        let Some(c) = reste[b..].find(')').map(|i| b + i) else { break };
        reste.replace_range(a.saturating_sub(usize::from(reste[..a].ends_with('!')))..=c, " ");
    }
    !reste.chars().any(char::is_alphanumeric)
}

/// Texte de l'annonce sans les lignes de menu ni la liste des autres offres du site.
#[must_use]
pub fn nettoyer_page(markdown: &str) -> String {
    let mut lignes = Vec::new();
    for ligne in markdown.lines() {
        let t = ligne.trim_start();
        if t.starts_with('#') && AUTRES_OFFRES.iter().any(|m| plier(t).contains(m)) {
            break;
        }
        if !ligne_de_menu(ligne) {
            lignes.push(ligne);
        }
    }
    lignes.join("\n").trim().to_string()
}

fn parties(titre: &str) -> Vec<String> {
    titre
        .split(['|', '–', '—'])
        .flat_map(|p| p.split(" - "))
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

fn mots_forts(t: &str) -> Vec<String> {
    plier(t)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| m.chars().count() >= 4 && !matches!(*m, "offre" | "emploi" | "poste"))
        .map(str::to_string)
        .collect()
}

/// Page lue qui n'est pas l'annonce (connexion, menus du site affiché par script) : AUCUN mot fort de
/// l'intitulé n'apparaît dans le texte. Cas réel du 14/12/2026 : annonce Apec lue sans son texte.
#[must_use]
pub fn page_illisible(titre: &str, texte: &str) -> bool {
    let forts = mots_forts(titre);
    let plie = plier(texte);
    !forts.is_empty() && !forts.iter().any(|m| plie.contains(m.as_str()))
}

/// Raison de pré-filtre d'une page illisible (préfixe reconnu par l'interface).
pub const RAISON_ILLISIBLE: &str =
    "Page illisible : le texte lu n'est pas l'annonce (connexion ou menus du site)";

/// Valeur d'un champ « Libellé : valeur » (« **Lieu** : Lille »), libellés pliés acceptés.
fn champ(markdown: &str, libelles: &[&str]) -> String {
    for ligne in markdown.lines().take(LIGNES_TETE * 2) {
        let propre = sans_balisage(ligne.trim_start_matches(['*', '-', '•', ' ']));
        let Some((cle, valeur)) = propre.split_once(':') else { continue };
        let cle = plier(cle.trim());
        let valeur = valeur.trim();
        if libelles.contains(&cle.as_str()) && !valeur.is_empty() && valeur.chars().count() <= 80 {
            return valeur.to_string();
        }
    }
    String::new()
}

/// Intitulé, entreprise et lieu : la page d'abord, le titre du résultat de recherche ensuite.
#[must_use]
pub fn en_tete(markdown: &str, titre_resultat: &str) -> EnTete {
    let (titre_google, entreprise_google) = titre_et_entreprise(titre_resultat);
    let parties_google = parties(titre_resultat);
    let h1 = markdown
        .lines()
        .take(LIGNES_TETE)
        .find_map(|l| l.trim().strip_prefix("# ").map(sans_balisage))
        .filter(|h| (3..=160).contains(&h.chars().count()));
    // Le titre de la page n'est pris que s'il parle du même poste que le résultat (tous ses mots forts)
    // et n'est pas un titre de liste (« Emplois : développeur python - Lyon ») : un titre de site
    // (« Vous avez déjà un compte ? ») ne remplace jamais l'intitulé.
    let h1 = h1.filter(|h| {
        let dans_h1 = mots_forts(h);
        let forts = mots_forts(&titre_google);
        let liste = ["emploi", "offres", "jobs", "recherche", "resultats"]
            .iter()
            .any(|d| plier(h).starts_with(d));
        !liste && !forts.is_empty() && forts.iter().all(|m| dans_h1.contains(m))
    });
    let mut entete = EnTete {
        titre: titre_google,
        entreprise: champ(markdown, &["entreprise", "societe", "employeur", "company"]),
        lieu: champ(markdown, &["lieu", "localisation", "ville", "location", "lieu de travail"]),
    };
    if let Some(h1) = h1 {
        let mut p = parties(&h1);
        // Entreprise : dernière partie du titre de la page aussi présente, seule, dans le titre Google.
        if p.len() >= 2 && p.last().is_some_and(|d| parties_google.iter().skip(1).any(|g| g == d)) {
            if entete.entreprise.is_empty() {
                entete.entreprise = p.last().cloned().unwrap_or_default();
            }
            p.pop();
        }
        entete.titre = p.join(" - ");
    }
    if entete.entreprise.is_empty() {
        entete.entreprise = entreprise_google;
    }
    entete
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIJI: &str = "Offre emploi Développeur Python - IA Lyon (69) en CDI - Niji | Jobintree\n\n\
        [Jobintree](/)\n\n*   [Emploi](/emploi.html)\n*   [Métier](/metier.html)\n\n\
        # Développeur Python - IA H/F \\- Niji\n\n*   CDI\n*   Lyon 2e 69\n\n## Les missions du poste\n\
        Conception de modèles en Python.\n\n## Ces offres pourraient aussi vous correspondre.\n\
        ### [Développeur·se Python - React](https://exemple.fr/1)\nReact, Kubernetes, alternance";

    #[test]
    fn niji_lu_dans_la_page_et_pas_dans_le_titre_google() {
        let e = en_tete(NIJI, "Offre emploi Développeur Python - IA Lyon (69) en CDI - Niji | Jobintree");
        assert_eq!(e.titre, "Développeur Python - IA H/F");
        assert_eq!(e.entreprise, "Niji");
    }

    #[test]
    fn lieu_lu_dans_un_champ() {
        let md = "# Développeur Rust\n\n**Poste** : Développeur système RUST  \n**Type** : CDI  \n\
                  **Lieu** : Lille (Villeneuve d'Ascq)  \n";
        let e = en_tete(md, "Développeur Rust - welovedevs");
        assert_eq!(e.lieu, "Lille (Villeneuve d'Ascq)");
        assert_eq!(e.titre, "Développeur Rust");
    }

    #[test]
    fn titre_de_liste_ignore() {
        let md = "# Emplois : développeur python - Lyon\n\n[Développeur Python / SQL / IA – Lyon](/rc/clk?jk=1)";
        assert_eq!(en_tete(md, "Développeur Python / SQL / IA").titre, "Développeur Python / SQL / IA");
    }

    #[test]
    fn titre_de_site_ignore() {
        let md = "Recherche emploi | Apec\n\n# Vous avez déjà un compte ?\n";
        let e = en_tete(md, "Développeur Python (IA addict) - Apec");
        assert_eq!(e.titre, "Développeur Python (IA addict)");
        assert_eq!(e.entreprise, "");
    }

    #[test]
    fn coquille_apec_illisible() {
        let coquille = "Recherche emploi | Apec\n## Vous avez déjà un compte ?\nMot de passe oublié ?";
        assert!(page_illisible("Développeur Python (IA addict)", coquille));
        assert!(!page_illisible("Développeur Python", "Nous cherchons un développeur Python."));
        assert!(!page_illisible("H/F", "texte"), "titre sans mot fort : on ne conclut pas");
    }

    #[test]
    fn menus_et_autres_offres_retires() {
        let t = nettoyer_page(NIJI);
        assert!(!t.contains("[Emploi]"));
        assert!(!t.contains("React"), "{t}");
        assert!(!t.contains("alternance"));
        assert!(t.contains("Conception de modèles en Python."));
        assert!(t.contains("*   CDI"));
        assert!(ligne_de_menu("[Télétravail hybride (2 jours semaine)](/app/fr/emploi-teletravail)"));
        assert!(ligne_de_menu("*   ![logo](/l.png) [Accueil](/)"));
        assert!(!ligne_de_menu("Postulez sur [notre site](https://x.fr) avant lundi"));
    }
}
