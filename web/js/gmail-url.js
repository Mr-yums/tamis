// Adresse de rédaction Gmail pré-remplie (destinataire, objet, corps). Paramètres connus par usage,
// non documentés par Google ; aucune pièce jointe possible par ce chemin. Logique pure, testée hors navigateur.

/** Longueur au-delà de laquelle une adresse risque d'être coupée par le navigateur ou par Gmail. */
export const LONGUEUR_MAX = 7500;

/**
 * Renvoie `{ url, corpsInclus }`. Si la lettre rend l'adresse trop longue, le corps est retiré (le
 * candidat le colle depuis le presse-papiers) : jamais une lettre coupée en silence.
 */
export function redactionGmail({ destinataire = "", objet = "", corps = "" }, max = LONGUEUR_MAX) {
  const base = "https://mail.google.com/mail/?view=cm&fs=1";
  const parametre = (cle, valeur) => (valeur ? `&${cle}=${encodeURIComponent(valeur)}` : "");
  const tete = base + parametre("to", destinataire.trim()) + parametre("su", objet.trim());
  const complete = tete + parametre("body", corps);
  if (complete.length <= max) return { url: complete, corpsInclus: true };
  return { url: tete, corpsInclus: false };
}
