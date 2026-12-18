//! JSON-RPC 2.0 du protocole MCP : initialisation, liste et appel des
//! outils. Indépendant du transport (stdio ou HTTP).

use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use tamis_services::{Acteur, Application};

use crate::outils;

/// Versions du protocole acceptées (la plus récente en premier).
pub const VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

/// Serveur MCP lié à une application Tamis.
#[derive(Clone)]
pub struct ServeurMcp {
    app: Application,
    agent: Arc<Mutex<String>>,
}

fn erreur(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn resultat(id: &Value, r: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": r})
}

impl ServeurMcp {
    /// Crée le serveur.
    #[must_use]
    pub fn new(app: Application) -> Self {
        Self {
            app,
            agent: Arc::new(Mutex::new("agent".into())),
        }
    }

    /// Acteur courant (nom déclaré par le client MCP).
    #[must_use]
    pub fn acteur(&self) -> Acteur {
        let nom = self
            .agent
            .lock()
            .map(|n| n.clone())
            .unwrap_or_else(|_| "agent".into());
        Acteur::Agent(nom)
    }

    fn initialiser(&self, id: &Value, params: &Value) -> Value {
        if let Some(nom) = params.pointer("/clientInfo/name").and_then(Value::as_str) {
            if let Ok(mut n) = self.agent.lock() {
                *n = nom.chars().filter(|c| !c.is_control()).take(40).collect();
            }
        }
        let demandee = params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or("");
        let version = VERSIONS.iter().find(|v| **v == demandee).unwrap_or(&VERSIONS[0]);
        resultat(
            id,
            json!({
                "protocolVersion": version,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": "tamis", "version": env!("CARGO_PKG_VERSION")},
                "instructions": crate::REGLES,
            }),
        )
    }

    /// Traite un message JSON-RPC. `None` pour une notification (pas de réponse).
    pub async fn traiter(&self, message: Value) -> Option<Value> {
        let id = message.get("id").cloned();
        let methode = message.get("method").and_then(Value::as_str).unwrap_or("");
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        let Some(id) = id else {
            // Notification (ex. notifications/initialized) : rien à répondre.
            return None;
        };
        Some(match methode {
            "initialize" => self.initialiser(&id, &params),
            "ping" => resultat(&id, json!({})),
            "tools/list" => resultat(&id, json!({"tools": outils::definitions()})),
            "tools/call" => {
                let nom = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let r = outils::appeler(&self.app, &self.acteur(), nom, &args).await;
                resultat(&id, r)
            }
            "" => erreur(&id, -32600, "requête invalide"),
            _ => erreur(&id, -32601, "méthode inconnue"),
        })
    }

    /// Traite un texte (une ligne stdio ou un corps HTTP) ; gère aussi les lots JSON-RPC.
    pub async fn traiter_texte(&self, texte: &str) -> Option<Value> {
        match serde_json::from_str::<Value>(texte) {
            Ok(Value::Array(lot)) => {
                let mut reponses = Vec::new();
                for m in lot {
                    if let Some(r) = self.traiter(m).await {
                        reponses.push(r);
                    }
                }
                (!reponses.is_empty()).then_some(Value::Array(reponses))
            }
            Ok(m) => self.traiter(m).await,
            Err(_) => Some(erreur(&Value::Null, -32700, "JSON illisible")),
        }
    }
}
