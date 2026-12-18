//! Fiche de profil tirée du CV : par règles à chaque import, complétée par l'agent IA branché (MCP),
//! relue et corrigée par l'utilisateur à l'écran. Le mode (emploi / freelance) vit dans les critères.

use tamis_domaine::{FicheProfil, Mode, Origine, PropositionFiche};

use crate::acteur::{Acteur, Evenement};
use crate::erreur::{ErreurService, Resultat};
use crate::formulation::{compter, Nom, Phrase};
use crate::horloge::{horodatage, lisible};
use crate::profils::Profils;

const FICHE: &str = "profil.fiche";

impl Profils {
    /// Fiche courante : celle enregistrée, sinon tirée du CV par règles (sans IA), sinon aucune.
    pub async fn fiche(&self) -> Resultat<Option<FicheProfil>> {
        if let Some(v) = self.depot.valeur(FICHE).await? {
            if let Ok(f) = serde_json::from_value::<FicheProfil>(v) {
                return Ok(Some(f));
            }
            tracing::warn!("fiche de profil illisible : refaite depuis le CV");
        }
        let Some(profil) = self.depot.profil().await? else {
            return Ok(None);
        };
        let numero = self.versions().await?.last().map_or(1, |v| v.numero);
        let mut fiche = tamis_domaine::fiche::extraire(&profil.texte);
        fiche.cv_version = numero;
        Ok(Some(fiche))
    }

    async fn enregistrer_fiche(&self, fiche: &FicheProfil) -> Resultat<()> {
        let v = serde_json::to_value(fiche).map_err(|e| ErreurService::Stockage(e.to_string()))?;
        Ok(self.depot.ecrire_valeur(FICHE, &v).await?)
    }

    /// Nouveau CV : fiche refaite par règles, saisies de l'utilisateur conservées.
    pub(crate) async fn refaire_fiche(&self, cv: &str, numero: u32) -> Resultat<()> {
        let mut neuve = tamis_domaine::fiche::extraire(cv);
        if let Some(ancienne) = self.fiche().await? {
            neuve = neuve.reprendre_saisies(&ancienne, cv);
        }
        neuve.cv_version = numero;
        self.enregistrer_fiche(&neuve).await
    }

    async fn appliquer(&self, proposition: &PropositionFiche, acteur: &Acteur) -> Resultat<FicheProfil> {
        let profil = self.depot.profil().await?.ok_or_else(|| {
            ErreurService::Refus("aucun CV : importe d'abord ton CV, la fiche en est tirée".into())
        })?;
        let mut fiche = self.fiche().await?.unwrap_or_default();
        let origine = match acteur {
            Acteur::Agent(_) => Origine::Agent,
            _ => Origine::Toi,
        };
        fiche.appliquer(proposition, origine, &profil.texte)?;
        if origine == Origine::Agent {
            fiche.proposee_par = Some(format!("{}, {}", acteur.libelle(), lisible(&horodatage())));
        }
        self.enregistrer_fiche(&fiche).await?;
        Ok(fiche)
    }

    /// L'agent IA propose des valeurs : elles complètent la fiche sans écraser tes saisies ; une valeur
    /// dont les mots ne sont pas dans le CV est marquée « absente du CV ».
    pub async fn proposer_fiche(
        &self,
        proposition: &PropositionFiche,
        acteur: &Acteur,
    ) -> Resultat<FicheProfil> {
        let fiche = self.appliquer(proposition, acteur).await?;
        let hors_cv = fiche.hors_cv().len() as u64;
        let suite = if hors_cv == 0 {
            String::new()
        } else {
            format!(
                ", {} à relire",
                compter(hors_cv, Nom::f("valeur absente du CV", "valeurs absentes du CV"))
            )
        };
        self.depot
            .noter(&Evenement::new(
                acteur,
                Phrase::passe(
                    acteur,
                    &format!("complété {{ta}} fiche de profil depuis le CV{suite}"),
                ),
                None,
            ))
            .await?;
        Ok(fiche)
    }

    /// L'utilisateur corrige sa fiche à l'écran (il a toujours le dernier mot).
    pub async fn corriger_fiche(
        &self,
        proposition: &PropositionFiche,
        acteur: &Acteur,
    ) -> Resultat<FicheProfil> {
        let fiche = self.appliquer(proposition, acteur).await?;
        self.depot
            .noter(&Evenement::new(
                acteur,
                Phrase::passe(acteur, "corrigé {ta} fiche de profil"),
                None,
            ))
            .await?;
        Ok(fiche)
    }

    /// Change le mode (emploi / freelance) : il oriente les prochaines collectes.
    pub async fn changer_mode(&self, mode: Mode, acteur: &Acteur) -> Resultat<Mode> {
        let mut criteres = self.depot.criteres().await?;
        if criteres.mode == mode {
            return Ok(mode);
        }
        criteres.mode = mode;
        self.depot.enregistrer_criteres(&criteres).await?;
        let quoi = match mode {
            Mode::Emploi => "un emploi",
            Mode::Freelance => "des missions freelance",
        };
        self.depot
            .noter(&Evenement::new(
                acteur,
                Phrase::passe(acteur, &format!("choisi de chercher {quoi}")),
                None,
            ))
            .await?;
        Ok(mode)
    }
}
