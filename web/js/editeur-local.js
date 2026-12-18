// Sauvegarde locale de l'éditeur pleine page : la frappe en cours est gardée dans le navigateur
// (jamais envoyée au serveur sans « Enregistrer »), pour la proposer à la réouverture.
// Fonctions pures : le stockage (localStorage ou faux stockage de test) est passé en argument.

const PREFIXE = "tamis-editeur:";

/** Lit la sauvegarde d'un document ; null si absente ou illisible. */
export function lireLocal(stockage, cle) {
  try {
    const v = JSON.parse(stockage.getItem(PREFIXE + cle));
    return v && typeof v.texte === "string" && typeof v.quand === "string" ? v : null;
  } catch { return null; }
}

/** Garde le texte en cours ; `base` est le texte du serveur à l'ouverture. */
export function ecrireLocal(stockage, cle, texte, base, quand = new Date()) {
  try { stockage.setItem(PREFIXE + cle, JSON.stringify({ texte, base, quand: quand.toISOString() })); }
  catch { /* stockage plein ou interdit : l'éditeur continue sans filet */ }
}

export function effacerLocal(stockage, cle) {
  try { stockage.removeItem(PREFIXE + cle); } catch { /* rien à effacer */ }
}

/**
 * Proposition de reprise à l'ouverture, ou null s'il n'y a rien d'utile à reprendre.
 * `change` : le document a été modifié ailleurs depuis cette sauvegarde.
 */
export function proposition(sauvegarde, texteServeur) {
  if (!sauvegarde || sauvegarde.texte === texteServeur) return null;
  const d = new Date(sauvegarde.quand);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  return { texte: sauvegarde.texte, heure: `${hh}:${mm}`, change: sauvegarde.base !== texteServeur };
}
