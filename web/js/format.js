// Petits outils d'affichage : échappement HTML, dates, montants, toasts.
const ENTITES = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };

/** Échappe un texte pour l'insérer dans du HTML. */
export function h(texte) {
  return String(texte ?? "").replace(/[&<>"']/g, (c) => ENTITES[c]);
}

/** Lien sûr pour un href : http ou https seulement (jamais `javascript:`), sinon chaîne vide. */
export function lienWeb(url) {
  return /^https?:\/\//i.test(String(url ?? "").trim()) ? String(url).trim() : "";
}

export function aujourdhui() {
  const d = new Date();
  const z = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${z(d.getMonth() + 1)}-${z(d.getDate())}`;
}

export function dateHeure(iso) {
  if (!iso) return "—";
  const d = new Date(iso);
  return d.toLocaleString("fr-FR", { day: "2-digit", month: "short", hour: "2-digit", minute: "2-digit" });
}

export function heure(iso) {
  const d = new Date(iso);
  const memeJour = d.toDateString() === new Date().toDateString();
  return memeJour
    ? d.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" })
    : d.toLocaleDateString("fr-FR", { day: "2-digit", month: "short" });
}

export function dateCourte(jour) {
  const [a, m, j] = String(jour || "").split("-");
  return a && m && j ? `${j}/${m}/${a}` : "—";
}

export function dollars(valeur) {
  const n = Number(valeur || 0);
  const chiffres = n > 0 && n < 1 ? 3 : 2;
  return `${n.toLocaleString("fr-FR", { minimumFractionDigits: 2, maximumFractionDigits: chiffres })}\u00a0$`;
}

/** Fait défiler un nombre jusqu'à sa nouvelle valeur. */
export function animerNombre(element, cible) {
  const depart = Number(element.dataset.valeur || 0);
  element.dataset.valeur = cible;
  const calme = matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (depart === cible || calme) { element.textContent = cible; return; }
  const duree = 900;
  const debut = performance.now();
  const pas = (t) => {
    const p = Math.min(1, (t - debut) / duree);
    const lisse = 1 - Math.pow(1 - p, 3);
    element.textContent = Math.round(depart + (cible - depart) * lisse);
    if (p < 1) requestAnimationFrame(pas);
  };
  requestAnimationFrame(pas);
}

export function toast(message, type = "info") {
  const zone = document.getElementById("toasts");
  const el = document.createElement("div");
  el.className = `toast ${type}`;
  const texte = String(message || "");
  el.textContent = texte.charAt(0).toUpperCase() + texte.slice(1);
  zone.append(el);
  setTimeout(() => el.remove(), type === "erreur" ? 9000 : 4500);
}

/** Quantité accordée : « aucune alerte », « 1 alerte », « 2 alertes ». Jamais de « (s) ». */
export function quantite(n, singulier, pluriel, feminin = true) {
  if (!n) return `${feminin ? "aucune" : "aucun"} ${singulier}`;
  return `${n.toLocaleString("fr-FR")} ${n === 1 ? singulier : pluriel}`;
}

export const SYMBOLES = { ok: "coche", partiel: "moitie", manque: "croix", a_verifier: "question" };
export const CLASSES = { ok: "ok", partiel: "partiel", manque: "manque", a_verifier: "doute" };

/** Classe de couleur d'un % de match. */
export function classeMatch(p) {
  return p >= 70 ? "haut" : p >= 45 ? "moyen" : "bas";
}

/** Raison lisible d'un % (« manque : Java », « en partie : AWS », « prouvé : Python »). */
export function texteRaison(r) {
  const etat = { ok: "prouvé", partiel: "en partie", manque: "manque" }[r.statut] || r.statut;
  return `${etat} : ${r.libelle}${r.obligatoire ? "" : " (souhaité)"}`;
}
export const VERDICTS = { gardee: "Gardée", a_verifier: "À vérifier", ecartee: "Écartée" };
