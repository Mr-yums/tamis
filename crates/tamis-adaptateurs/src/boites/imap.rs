//! Dépôt d'un brouillon par IMAP (Gmail avec mot de passe
//! d'application). Le protocole utilisé se limite à LOGIN, LIST, APPEND et LOGOUT : aucune commande
//! IMAP ne permet d'envoyer un courriel, et Tamis ne contient aucun client SMTP.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tamis_services::ports::{Boite, DepotEffectue, ErreurBoite, MessageBrouillon};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

use super::mime::composer;
use crate::secret::Secret;

/// Dossier de repli si le serveur n'annonce pas l'attribut `\Drafts`.
pub const DOSSIER_PAR_DEFAUT: &str = "[Gmail]/Drafts";
const DELAI: Duration = Duration::from_secs(30);
/// Durée maximale d'une session complète (connexion, TLS, LOGIN, LIST, APPEND, LOGOUT).
const DELAI_SESSION: Duration = Duration::from_secs(90);

fn erreur(texte: &str) -> ErreurBoite {
    ErreurBoite(texte.to_string())
}

/// Chaîne IMAP entre guillemets (refuse les fins de ligne).
fn citer(valeur: &str) -> Result<String, ErreurBoite> {
    if valeur.contains(['\r', '\n']) {
        return Err(erreur("valeur IMAP invalide (fin de ligne)"));
    }
    Ok(format!(
        "\"{}\"",
        valeur.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

/// Extrait le nom du dossier d'une réponse `* LIST (\HasNoChildren \Drafts) "/" "[Gmail]/Drafts"`.
#[must_use]
pub fn dossier_brouillons(lignes: &[String]) -> Option<String> {
    lignes
        .iter()
        .filter(|l| l.starts_with("* LIST") && l.contains("\\Drafts"))
        .find_map(|l| {
            let l = l.trim_end();
            if let Some(sans_fin) = l.strip_suffix('"') {
                sans_fin
                    .rfind('"')
                    .map(|i| sans_fin[i + 1..].replace("\\\"", "\""))
            } else {
                l.rsplit(' ').next().map(str::to_string)
            }
        })
}

/// Session IMAP sur un flux quelconque (TLS en vrai, TCP simple dans les tests).
pub struct SessionImap<S> {
    flux: BufReader<S>,
    numero: u32,
}

impl<S: AsyncRead + AsyncWrite + Unpin> SessionImap<S> {
    /// Ouvre la session : lit l'accueil du serveur.
    pub async fn ouvrir(flux: S) -> Result<Self, ErreurBoite> {
        let mut s = Self {
            flux: BufReader::new(flux),
            numero: 0,
        };
        let accueil = s.ligne().await?;
        if !accueil.starts_with("* OK") {
            return Err(erreur("le serveur IMAP n'a pas accepté la connexion"));
        }
        Ok(s)
    }

    async fn ligne(&mut self) -> Result<String, ErreurBoite> {
        let mut ligne = String::new();
        let lu = tokio::time::timeout(DELAI, self.flux.read_line(&mut ligne))
            .await
            .map_err(|_| erreur("le serveur IMAP ne répond plus"))?
            .map_err(|_| erreur("connexion IMAP coupée"))?;
        if lu == 0 {
            return Err(erreur("connexion IMAP fermée par le serveur"));
        }
        Ok(ligne.trim_end_matches(['\r', '\n']).to_string())
    }

    async fn ecrire(&mut self, octets: &[u8]) -> Result<(), ErreurBoite> {
        let flux = self.flux.get_mut();
        flux.write_all(octets)
            .await
            .map_err(|_| erreur("écriture IMAP impossible"))?;
        flux.flush().await.map_err(|_| erreur("écriture IMAP impossible"))
    }

    fn etiquette(&mut self) -> String {
        self.numero += 1;
        format!("t{}", self.numero)
    }

    /// Lit jusqu'à la réponse étiquetée ; renvoie les lignes non étiquetées si OK.
    async fn terminer(&mut self, etiquette: &str, action: &str) -> Result<Vec<String>, ErreurBoite> {
        let mut lignes = Vec::new();
        loop {
            let l = self.ligne().await?;
            if let Some(reste) = l.strip_prefix(&format!("{etiquette} ")) {
                return if reste.starts_with("OK") {
                    Ok(lignes)
                } else {
                    Err(ErreurBoite(format!("{action} refusé par le serveur IMAP")))
                };
            }
            lignes.push(l);
        }
    }

    async fn commande(&mut self, texte: &str, action: &str) -> Result<Vec<String>, ErreurBoite> {
        let etiquette = self.etiquette();
        self.ecrire(format!("{etiquette} {texte}\r\n").as_bytes()).await?;
        self.terminer(&etiquette, action).await
    }

    /// Authentification (le mot de passe n'apparaît dans aucun message d'erreur).
    pub async fn connecter(&mut self, adresse: &str, mot_de_passe: &Secret) -> Result<(), ErreurBoite> {
        let texte = format!("LOGIN {} {}", citer(adresse)?, citer(mot_de_passe.exposer())?);
        self.commande(&texte, "identification")
            .await
            .map(|_| ())
            .map_err(|_| erreur("identifiants refusés : vérifie l'adresse et le mot de passe d'application"))
    }

    /// Cherche le dossier Brouillons (attribut `\Drafts`, nom localisé chez Gmail).
    pub async fn trouver_brouillons(&mut self) -> Result<String, ErreurBoite> {
        let lignes = self.commande("LIST \"\" \"*\"", "liste des dossiers").await?;
        Ok(dossier_brouillons(&lignes).unwrap_or_else(|| DOSSIER_PAR_DEFAUT.to_string()))
    }

    /// Ajoute un message, marqué brouillon, dans un dossier.
    pub async fn ajouter(&mut self, dossier: &str, message: &str) -> Result<(), ErreurBoite> {
        let etiquette = self.etiquette();
        let entete = format!(
            "{etiquette} APPEND {} (\\Draft) {{{}}}\r\n",
            citer(dossier)?,
            message.len()
        );
        self.ecrire(entete.as_bytes()).await?;
        let suite = self.ligne().await?;
        if !suite.starts_with('+') {
            return Err(erreur("dépôt du brouillon refusé par le serveur IMAP"));
        }
        self.ecrire(message.as_bytes()).await?;
        self.ecrire(b"\r\n").await?;
        self.terminer(&etiquette, "dépôt du brouillon").await.map(|_| ())
    }

    /// Ferme poliment la session.
    pub async fn deconnecter(&mut self) {
        // Une erreur à la fermeture ne change rien au dépôt déjà confirmé.
        let _ = self.commande("LOGOUT", "déconnexion").await;
    }
}

/// Dépose un message complet par une session déjà ouverte.
pub async fn deposer_par_session<S: AsyncRead + AsyncWrite + Unpin>(
    flux: S,
    adresse: &str,
    mot_de_passe: &Secret,
    message: &str,
) -> Result<String, ErreurBoite> {
    let mut session = SessionImap::ouvrir(flux).await?;
    session.connecter(adresse, mot_de_passe).await?;
    let dossier = session.trouver_brouillons().await?;
    session.ajouter(&dossier, message).await?;
    session.deconnecter().await;
    Ok(dossier)
}

/// Vérifie les identifiants : LOGIN puis LOGOUT, sans rien lire ni déposer.
pub async fn verifier_par_session<S: AsyncRead + AsyncWrite + Unpin>(
    flux: S,
    adresse: &str,
    mot_de_passe: &Secret,
) -> Result<(), ErreurBoite> {
    let mut session = SessionImap::ouvrir(flux).await?;
    session.connecter(adresse, mot_de_passe).await?;
    session.deconnecter().await;
    Ok(())
}

/// Ce qu'une session doit faire.
enum Operation<'a> {
    /// Déposer ce message MIME en brouillon.
    Deposer(&'a str),
    /// Seulement LOGIN puis LOGOUT.
    Verifier,
}

async fn executer<S: AsyncRead + AsyncWrite + Unpin>(
    flux: S,
    c: &ConfigImap,
    operation: Operation<'_>,
) -> Result<Option<String>, ErreurBoite> {
    match operation {
        Operation::Deposer(mime) => deposer_par_session(flux, &c.adresse, &c.mot_de_passe, mime)
            .await
            .map(Some),
        Operation::Verifier => verifier_par_session(flux, &c.adresse, &c.mot_de_passe)
            .await
            .map(|()| None),
    }
}

/// Réglages de la boîte IMAP.
#[derive(Debug, Clone)]
pub struct ConfigImap {
    /// Serveur (ex. imap.gmail.com).
    pub serveur: String,
    /// Port TLS (993).
    pub port: u16,
    /// Adresse de la boîte.
    pub adresse: String,
    /// Mot de passe d'application.
    pub mot_de_passe: Secret,
    /// TLS obligatoire, sauf vers un faux serveur local (tests de bout en bout).
    pub chiffrement: bool,
}

/// Boîte IMAP sur TLS (Gmail).
#[derive(Debug, Clone)]
pub struct BoiteImap {
    config: ConfigImap,
    delai_session: Duration,
}

impl BoiteImap {
    /// Crée la boîte.
    #[must_use]
    pub fn new(config: ConfigImap) -> Self {
        Self {
            config,
            delai_session: DELAI_SESSION,
        }
    }

    /// Règle la durée maximale d'une session (tests).
    #[must_use]
    pub fn avec_delai(mut self, delai: Duration) -> Self {
        self.delai_session = delai;
        self
    }

    // « ring » reste un fournisseur TLS 1.2/1.3 sûr ; il est seulement marqué obsolète faute d'échange
    // de clés post-quantique. Choisi pour éviter la chaîne de compilation lourde d'aws-lc.
    #[allow(deprecated)]
    fn connecteur() -> Result<TlsConnector, ErreurBoite> {
        let racines = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let fournisseur = Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
        let config = ClientConfig::builder_with_provider(fournisseur)
            .with_safe_default_protocol_versions()
            .map_err(|_| erreur("configuration TLS impossible"))?
            .with_root_certificates(racines)
            .with_no_client_auth();
        Ok(TlsConnector::from(Arc::new(config)))
    }

    /// Teste les identifiants (LOGIN puis LOGOUT) : rien n'est lu, rien n'est déposé.
    pub async fn verifier(&self) -> Result<(), ErreurBoite> {
        self.session(Operation::Verifier).await.map(|_| ())
    }

    /// Session bornée dans le temps : un serveur qui accepte la connexion puis se tait (pare-feu,
    /// proxy, poignée de main TLS bloquée) ne fige jamais le dépôt.
    async fn session(&self, operation: Operation<'_>) -> Result<Option<String>, ErreurBoite> {
        tokio::time::timeout(self.delai_session, self.session_sans_delai(operation))
            .await
            .map_err(|_| erreur("le serveur IMAP ne répond pas (délai dépassé)"))?
    }

    /// Ouvre la connexion (TLS, ou clair vers un serveur local seulement) et exécute l'opération.
    async fn session_sans_delai(&self, operation: Operation<'_>) -> Result<Option<String>, ErreurBoite> {
        let c = &self.config;
        let tcp = tokio::time::timeout(DELAI, TcpStream::connect((c.serveur.as_str(), c.port)))
            .await
            .map_err(|_| erreur("serveur IMAP injoignable (délai)"))?
            .map_err(|_| erreur("serveur IMAP injoignable"))?;
        if !c.chiffrement {
            if !self.local() {
                return Err(erreur("IMAP sans chiffrement refusé hors de la machine locale"));
            }
            return executer(tcp, c, operation).await;
        }
        let nom =
            ServerName::try_from(c.serveur.clone()).map_err(|_| erreur("nom de serveur IMAP invalide"))?;
        let tls = Self::connecteur()?
            .connect(nom, tcp)
            .await
            .map_err(|_| erreur("échec de la connexion chiffrée au serveur IMAP"))?;
        executer(tls, c, operation).await
    }

    /// Le serveur est-il local (seul cas où le clair est permis : faux serveur de test) ?
    fn local(&self) -> bool {
        matches!(self.config.serveur.as_str(), "127.0.0.1" | "localhost" | "::1")
    }
}

#[async_trait]
impl Boite for BoiteImap {
    fn description(&self) -> String {
        if self.local() {
            format!("Faux serveur IMAP local · {}", self.config.adresse)
        } else {
            format!("Gmail · {}", self.config.adresse)
        }
    }

    fn reelle(&self) -> bool {
        !self.local()
    }

    async fn deposer_brouillon(&self, message: &MessageBrouillon) -> Result<DepotEffectue, ErreurBoite> {
        let mime = composer(message, &self.config.adresse, &chrono::Local::now().to_rfc2822());
        let dossier = self
            .session(Operation::Deposer(&mime))
            .await?
            .unwrap_or_else(|| DOSSIER_PAR_DEFAUT.to_string());
        Ok(DepotEffectue { dossier })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dossier_localise() {
        let lignes = vec![
            "* LIST (\\HasNoChildren) \"/\" \"INBOX\"".to_string(),
            "* LIST (\\Drafts \\HasNoChildren) \"/\" \"[Gmail]/Brouillons\"".to_string(),
        ];
        assert_eq!(dossier_brouillons(&lignes).as_deref(), Some("[Gmail]/Brouillons"));
    }

    #[test]
    fn citation_imap() {
        assert_eq!(citer("a\"b\\c").ok().as_deref(), Some("\"a\\\"b\\\\c\""));
        assert!(citer("a\r\nb").is_err());
    }
}
