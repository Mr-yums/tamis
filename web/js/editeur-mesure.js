// Mesure d'un texte pour l'éditeur pleine page : mots, caractères et nombre de pages A4 estimé.
// Fonctions pures (sans DOM), testées hors navigateur.

/** Caractères par ligne et lignes par page d'une page A4 en 11 pt avec marges de 2 cm. */
export const CARACTERES_PAR_LIGNE = 90;
export const LIGNES_PAR_PAGE = 46;

const MOT = /[\p{L}\p{N}][\p{L}\p{N}'’.\-+#]*/gu;

/** Compte les mots (les marques de titre ou de puce ne comptent pas). */
export function compterMots(texte) {
  return (texte.match(MOT) || []).length;
}

/** Lignes affichées une fois le texte replié à la largeur d'une page. */
export function lignesVisuelles(texte) {
  if (!texte.trim()) return 0;
  return texte.split("\n").reduce((total, ligne) =>
    total + Math.max(1, Math.ceil(ligne.trimEnd().length / CARACTERES_PAR_LIGNE)), 0);
}

/** Pages A4 estimées (0 pour un texte vide). */
export function compterPages(texte) {
  return Math.ceil(lignesVisuelles(texte) / LIGNES_PAR_PAGE);
}

export function mesurer(texte) {
  return { mots: compterMots(texte), caracteres: texte.length, pages: compterPages(texte) };
}

const nombre = (n) => n.toLocaleString("fr-FR");
const accord = (n, un, plusieurs) => `${nombre(n)} ${n > 1 ? plusieurs : un}`;

/** Libellé court ; `conseil` (pages conseillées) signale un dépassement. */
export function libelleMesure({ mots, caracteres, pages }, conseil = 0) {
  const base = `${accord(mots, "mot", "mots")} · ${accord(caracteres, "caractère", "caractères")}`;
  if (!pages) return { texte: base, depasse: false };
  const depasse = conseil > 0 && pages > conseil;
  const page = `environ ${accord(pages, "page", "pages")}`;
  const avis = depasse ? ` (${accord(conseil, "conseillée", "conseillées")})` : "";
  return { texte: `${base} · ${page}${avis}`, depasse };
}
