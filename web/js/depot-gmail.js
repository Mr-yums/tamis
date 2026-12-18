// Dépôt d'un brouillon dans la boîte : si le brouillon y est déjà, Tamis demande confirmation
// (sinon la boîte contiendrait deux brouillons identiques). Rien n'est jamais envoyé.
import { api } from "./api.js";
import { confirmer } from "./vues.js";

/** Dépose ; renvoie la réponse, ou null si l'humain renonce au second dépôt. */
export async function deposerDansLaBoite(chemin) {
  try {
    return await api(chemin, { methode: "POST", corps: {} });
  } catch (e) {
    if (e.statut !== 409) throw e;
    const ok = await confirmer({
      titre: "Déjà dans la boîte",
      texte: "Ce brouillon a déjà été déposé. Le déposer à nouveau crée un second brouillon identique dans ta boîte.",
      alerte: e.message,
      bouton: "Déposer quand même",
    });
    if (!ok) return null;
    return api(chemin, { methode: "POST", corps: { redeposer: true } });
  }
}
