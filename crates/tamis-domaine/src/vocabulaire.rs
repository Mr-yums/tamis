//! Vocabulaire des exigences reconnues par règles (sans IA).
//! Les motifs s'appliquent à un texte « plié » (minuscules, sans accents, voir `texte::plier`).
//! Liste ouverte : ajouter un terme = une ligne, testée par `tests::chaque_motif_compile`.

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

/// Famille d'une exigence : sert à l'affichage et à l'ordre des cartes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Famille {
    /// Langage, outil, méthode.
    Technique,
    /// Domaine métier (nucléaire, électronique…).
    Metier,
    /// Langue étrangère.
    Langue,
    /// Diplôme.
    Diplome,
    /// Durée d'expérience.
    Experience,
}

/// Un terme du vocabulaire : libellé affiché et motif de reconnaissance.
#[derive(Debug)]
pub struct Terme {
    /// Libellé affiché (ex. « Python »).
    pub libelle: &'static str,
    /// Famille.
    pub famille: Famille,
    motif: Regex,
}

impl Terme {
    /// Le terme apparaît-il dans ce texte plié ?
    #[must_use]
    pub fn present_dans(&self, texte_plie: &str) -> bool {
        self.motif.is_match(texte_plie)
    }
}

const DEFINITIONS: &[(&str, Famille, &str)] = &[
    ("Python", Famille::Technique, r"\bpython\b"),
    (
        "SQL",
        Famille::Technique,
        r"\bsql\b|\bpostgre(s|sql)\b|\bmysql\b|\bclickhouse\b",
    ),
    ("Java", Famille::Technique, r"\bjava\b"),
    (
        "JavaScript / TypeScript",
        Famille::Technique,
        r"\bjavascript\b|\btypescript\b|\bnode\.?js\b",
    ),
    ("C++", Famille::Technique, r"c\+\+"),
    (
        "Langage C",
        Famille::Technique,
        r"\blangage c(?:[^+#\w]|$)|\bc/c\+\+|\ben c(?:[^+#\w/]|$)|\bc embarque\b",
    ),
    ("C# / .NET", Famille::Technique, r"\bc#|\.net\b"),
    ("Rust", Famille::Technique, r"\brust\b"),
    ("Fortran", Famille::Technique, r"\bfortran\b"),
    (
        "Matlab / Simulink",
        Famille::Technique,
        r"\bmatlab\b|\bsimulink\b",
    ),
    (
        "Docker / conteneurs",
        Famille::Technique,
        r"\bdocker\b|\bconteneur",
    ),
    (
        "Kubernetes",
        Famille::Technique,
        r"\bkubernetes\b|\bk8s\b|\bopenshift\b",
    ),
    ("Cloud AWS", Famille::Technique, r"\baws\b|amazon web services"),
    ("Cloud Azure", Famille::Technique, r"\bazure\b"),
    ("Cloud GCP", Famille::Technique, r"\bgcp\b|google cloud"),
    ("Spark", Famille::Technique, r"\bspark\b|\bpyspark\b"),
    (
        "Airflow / orchestration",
        Famille::Technique,
        r"\bairflow\b|\bdagster\b|\bprefect\b",
    ),
    ("dbt", Famille::Technique, r"\bdbt\b"),
    ("Kafka / flux", Famille::Technique, r"\bkafka\b|\bstreaming\b"),
    (
        "Pandas / NumPy",
        Famille::Technique,
        r"\bpandas\b|\bnumpy\b|\bpolars\b",
    ),
    (
        "Machine learning",
        Famille::Technique,
        r"machine learning|apprentissage automatique|scikit|\bsklearn\b",
    ),
    (
        "Deep learning",
        Famille::Technique,
        r"deep learning|\bpytorch\b|tensorflow|\bkeras\b",
    ),
    (
        "NLP / LLM",
        Famille::Technique,
        r"\bnlp\b|\bllm\b|traitement du langage",
    ),
    ("MLOps", Famille::Technique, r"\bmlops\b|\bmlflow\b"),
    (
        "Intelligence artificielle",
        Famille::Technique,
        r"intelligence artificielle|\bia\b",
    ),
    (
        "Data / ETL",
        Famille::Technique,
        r"\betl\b|\belt\b|pipelines? de donnees|data ?warehouse|entrepot de donnees",
    ),
    (
        "Visualisation de données",
        Famille::Technique,
        r"power ?bi|tableau software|\bdashboard|visualisation de donnees|\bmetabase\b",
    ),
    (
        "Statistiques",
        Famille::Technique,
        r"\bstatistiques?\b|\bstatistical\b",
    ),
    // « GitHub Copilot » est un assistant d'IA, pas la maîtrise de Git.
    (
        "Git",
        Famille::Technique,
        r"\bgit\b|\bgitlab\b|\bgithub(?:$|[^ \w]| [^c]| c[^o]| co[^p])",
    ),
    (
        "CI/CD",
        Famille::Technique,
        r"\bci ?/ ?cd\b|integration continue|deploiement continu|\bjenkins\b",
    ),
    ("Linux", Famille::Technique, r"\blinux\b|\bunix\b"),
    (
        "Infrastructure as code",
        Famille::Technique,
        r"\bterraform\b|\bansible\b",
    ),
    ("API REST", Famille::Technique, r"\brest\b|\bapi\b|\bfastapi\b"),
    (
        "Frameworks web Python",
        Famille::Technique,
        r"\bdjango\b|\bflask\b|\bfastapi\b",
    ),
    (
        "Front-end web",
        Famille::Technique,
        r"\breact\b|\bangular\b|\bvue\.?js\b|\bhtml\b",
    ),
    (
        "Tests automatisés",
        Famille::Technique,
        r"tests? (automatis|unitaire)|\bpytest\b|\bselenium\b|\bappium\b|\bcypress\b",
    ),
    (
        "Mobile (Android / iOS)",
        Famille::Technique,
        r"\bandroid\b|\bios\b|\bmobile\b",
    ),
    (
        "Sécurité / DevSecOps",
        Famille::Technique,
        r"devsecops|cybersecurite|\bsecurite\b",
    ),
    (
        "SRE / supervision",
        Famille::Technique,
        r"\bsre\b|supervision|\bmonitoring\b|\bprometheus\b|\bgrafana\b",
    ),
    (
        "Réseau",
        Famille::Technique,
        r"\breseaux?\b|\btcp/ip\b|\bcisco\b|\brouting\b|\bswitching\b",
    ),
    (
        "Agile / Scrum",
        Famille::Technique,
        r"\bagile\b|\bscrum\b|\bkanban\b",
    ),
    (
        "Embarqué / RTOS",
        Famille::Technique,
        r"\bembarque|\bfirmware\b|\brtos\b|\bzephyr\b|microcontroleur",
    ),
    (
        "Électronique",
        Famille::Metier,
        r"electronique|\bpcb\b|haute tension|electrotechnique",
    ),
    (
        "Automatisme",
        Famille::Metier,
        r"automatisme|automates?\b|\bplc\b|\bgrafcet\b|\bscada\b",
    ),
    ("PLM / Teamcenter", Famille::Metier, r"\bplm\b|teamcenter"),
    (
        "CAO / conception",
        Famille::Metier,
        r"\bcao\b|\bcatia\b|solidworks|\bcreo\b|conception mecanique",
    ),
    (
        "Calcul / simulation numérique",
        Famille::Metier,
        r"elements finis|simulation numerique|\bansys\b|\babaqus\b|calcul de structure|\bcfd\b|modelisation (?:numerique|physique|multiphysique)",
    ),
    (
        "Mathématiques appliquées",
        Famille::Metier,
        r"mathematiques appliquees|analyse numerique|\bmathematiques\b",
    ),
    ("Nucléaire", Famille::Metier, r"nucleaire"),
    (
        "Instrumentation",
        Famille::Metier,
        r"instrumentation|\bcapteurs?\b|metrologie",
    ),
    (
        "Thermique / fluides",
        Famille::Metier,
        r"thermique|\bfluides?\b|\bhvac\b|thermohydraulique",
    ),
    (
        "Santé / médical",
        Famille::Metier,
        r"\bhospital|\bmedical|\bsante\b",
    ),
    ("Anglais", Famille::Langue, r"\banglais\b|\benglish\b"),
    ("Allemand", Famille::Langue, r"\ballemand\b|\bgerman\b"),
    (
        "Diplôme bac+5 / ingénieur",
        Famille::Diplome,
        r"bac ?\+ ?5|ecole d'ingenieurs?|diplome d'ingenieur|\bmaster\b|\bdoctorat\b|\bphd\b",
    ),
    (
        "Années d'expérience",
        Famille::Experience,
        r"\b\d+\s*(?:a \d+\s*)?ans? (?:d'|minimum d')?experience|experience (?:de |d'au moins )?\d+\s*ans|\bconfirme\b|\bexperimente\b|\bsenior\b|premiere experience",
    ),
];

/// Vocabulaire compilé une fois pour toutes.
pub static VOCABULAIRE: LazyLock<Vec<Terme>> = LazyLock::new(|| {
    DEFINITIONS
        .iter()
        .filter_map(|(libelle, famille, motif)| {
            Regex::new(motif).ok().map(|motif| Terme {
                libelle,
                famille: *famille,
                motif,
            })
        })
        .collect()
});

/// Termes techniques ou métier présents dans un texte plié (compétences, sans langue ni diplôme).
#[must_use]
pub fn competences_trouvees(texte_plie: &str) -> Vec<&'static Terme> {
    VOCABULAIRE
        .iter()
        .filter(|t| matches!(t.famille, Famille::Technique | Famille::Metier))
        .filter(|t| t.present_dans(texte_plie))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_motif_compile() {
        assert_eq!(VOCABULAIRE.len(), DEFINITIONS.len());
    }

    #[test]
    fn java_ne_confond_pas_javascript() {
        let java = VOCABULAIRE
            .iter()
            .find(|t| t.libelle == "Java")
            .expect("Java est défini");
        assert!(!java.present_dans("javascript"));
        assert!(java.present_dans("java et spring"));
    }

    #[test]
    fn langage_c_ne_confond_pas_cpp() {
        let c = VOCABULAIRE
            .iter()
            .find(|t| t.libelle == "Langage C")
            .expect("C est défini");
        assert!(!c.present_dans("experience en c++ et rust"));
        assert!(!c.present_dans("developpeur en c#"));
        assert!(c.present_dans("developpement en c, linux"));
        assert!(c.present_dans("maitrise du langage c"));
    }

    #[test]
    fn git_pas_dans_github_copilot() {
        let git = VOCABULAIRE.iter().find(|t| t.libelle == "Git").expect("Git est défini");
        assert!(!git.present_dans("assistants de codage (github copilot, claude code)"));
        assert!(git.present_dans("gitlab ci ou github actions"));
        assert!(git.present_dans("code sur github."));
        assert!(git.present_dans("maitrise de git"));
    }

    #[test]
    fn experience_en_annees() {
        let t = VOCABULAIRE
            .iter()
            .find(|t| t.famille == Famille::Experience)
            .expect("expérience définie");
        assert!(t.present_dans("3 ans d'experience minimum"));
        assert!(t.present_dans("une experience de 5 ans"));
    }
}
