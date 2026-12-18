// Filtres du tableau : mode, % minimum, source, colonne, lieu, télétravail, contrat, date.
// Gardés dans le navigateur (localStorage) ; un compteur dit combien d'offres restent affichées.
import { h, quantite } from "./format.js";
import { icone } from "./icones.js";

const CLE = "tamis.filtres";
const VIDES = { mode: "", min: "", source: "", colonne: "", lieu: "", teletravail: "", contrat: "", date: "" };
const SOURCES = { web: "Recherche web", linkedin: "LinkedIn", indeed: "Indeed", glassdoor: "Glassdoor" };
const COLONNES = { a_lire: "À lire", gardees: "Gardées", brouillon_pret: "Brouillon prêt", envoyee: "Envoyée", ecartees: "Écartées" };
const TELETRAVAIL = { complet: "100 % télétravail", hybride: "Hybride", sur_site: "Sur site" };
const CONTRATS = { cdi: "CDI", cdd: "CDD", freelance: "Freelance", interim: "Intérim", stage: "Stage", alternance: "Alternance" };
const DATES = { "0": "Aujourd'hui", "7": "7 derniers jours", "30": "30 derniers jours" };

let filtres = lire();

function lire() {
  try {
    return { ...VIDES, ...JSON.parse(localStorage.getItem(CLE) || "{}") };
  } catch {
    return { ...VIDES };
  }
}

function plier(texte) {
  return String(texte || "").normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
}

function joursDepuis(jour) {
  const [a, m, j] = String(jour || "").split("-").map(Number);
  if (!a) return Infinity;
  const debut = new Date(a, m - 1, j);
  const aujourdhui = new Date();
  aujourdhui.setHours(0, 0, 0, 0);
  return Math.round((aujourdhui - debut) / 86400000);
}

/** L'offre passe-t-elle les filtres ? */
function garde(o) {
  const f = filtres;
  const at = o.attributs || { modes: [], contrats: [], teletravail: "non_precise" };
  // Mode : on n'écarte que les offres qui relèvent clairement de l'autre mode (contrat non précisé gardé).
  if (f.mode && at.modes.length && !at.modes.includes(f.mode)) return false;
  if (f.min && !(o.score?.pourcentage >= Number(f.min))) return false;
  if (f.source && o.source !== f.source) return false;
  if (f.colonne && o.colonne !== f.colonne) return false;
  if (f.lieu && !plier(o.lieu).includes(plier(f.lieu.trim()))) return false;
  if (f.teletravail && at.teletravail !== f.teletravail) return false;
  if (f.contrat && !at.contrats.includes(f.contrat)) return false;
  if (f.date && joursDepuis(o.premiere_vue) > Number(f.date)) return false;
  return true;
}

/** Offres qui passent les filtres. */
export function filtrer(offres) {
  return offres.filter(garde);
}

function choix(nom, libelle, options, tous) {
  const opts = Object.entries(options)
    .map(([v, t]) => `<option value="${h(v)}" ${filtres[nom] === v ? "selected" : ""}>${h(t)}</option>`)
    .join("");
  return `<label class="filtre"><span>${h(libelle)}</span>
    <select data-filtre="${nom}"><option value="">${h(tous)}</option>${opts}</select></label>`;
}

function resume(offres, gardees) {
  const actifs = Object.values(filtres).filter(Boolean).length;
  const sansScore = filtres.min ? offres.filter((o) => !o.score || o.score.pourcentage == null).length : 0;
  const nonPrecis = filtres.mode ? gardees.filter((o) => !o.attributs?.modes.length).length : 0;
  const notes = [
    sansScore ? `${quantite(sansScore, "offre", "offres")} sans % masquée${sansScore > 1 ? "s" : ""} (pas encore appréciée${sansScore > 1 ? "s" : ""} par l'IA, ou tout y est à vérifier)` : "",
    nonPrecis ? `dont ${quantite(nonPrecis, "offre", "offres")} au contrat non précisé` : "",
  ].filter(Boolean);
  return {
    texte: actifs ? `${gardees.length} sur ${quantite(offres.length, "offre", "offres")}` : quantite(offres.length, "offre", "offres"),
    notes,
    actifs,
  };
}

/** Affiche la barre de filtres ; `changer` est rappelé à chaque modification. */
export function rendreFiltres(offres, gardees, changer) {
  const zone = document.getElementById("filtres");
  if (!zone) return;
  const sources = Object.fromEntries(
    [...new Set(offres.map((o) => o.source))].sort().map((s) => [s, SOURCES[s] || s]));
  const r = resume(offres, gardees);
  const ouvert = zone.dataset.ouvert ?? (matchMedia("(min-width: 900px)").matches ? "1" : "");
  zone.dataset.ouvert = ouvert;
  const focus = document.activeElement?.dataset?.filtre;
  zone.innerHTML = `
    <div class="filtres-tete">
      <button class="bouton petit fantome" type="button" data-plier aria-expanded="${ouvert ? "true" : "false"}">
        ${icone("loupe")}Filtres${r.actifs ? ` <span class="badge accent">${r.actifs}</span>` : ""}
      </button>
      <p class="filtres-compte" aria-live="polite"><b>${h(r.texte)}</b>${r.notes.map((n) => ` · ${h(n)}`).join("")}</p>
      ${r.actifs ? `<button class="bouton petit fantome" type="button" data-effacer>Effacer les filtres</button>` : ""}
    </div>
    <div class="filtres-champs" ${ouvert ? "" : "hidden"}>
      ${choix("mode", "Mode", { emploi: "Emploi", freelance: "Freelance" }, "Tous")}
      ${choix("min", "Match minimum", { 50: "50 %", 60: "60 %", 70: "70 %", 80: "80 %", 90: "90 %" }, "Tous")}
      ${choix("source", "Source", sources, "Toutes")}
      ${choix("colonne", "Colonne", COLONNES, "Toutes")}
      <label class="filtre"><span>Lieu</span><input type="search" data-filtre="lieu" value="${h(filtres.lieu)}" placeholder="Ville, région…"></label>
      ${choix("teletravail", "Télétravail", TELETRAVAIL, "Tous")}
      ${choix("contrat", "Contrat", CONTRATS, "Tous")}
      ${choix("date", "Vue depuis", DATES, "Toujours")}
    </div>`;
  if (focus) zone.querySelector(`[data-filtre="${focus}"]`)?.focus();
  const appliquer = (nom, valeur) => {
    filtres = { ...filtres, [nom]: valeur };
    localStorage.setItem(CLE, JSON.stringify(filtres));
    changer();
  };
  zone.querySelectorAll("select[data-filtre]").forEach((el) =>
    el.addEventListener("change", () => appliquer(el.dataset.filtre, el.value)));
  const lieu = zone.querySelector('input[data-filtre="lieu"]');
  lieu.addEventListener("input", () => {
    filtres = { ...filtres, lieu: lieu.value };
    localStorage.setItem(CLE, JSON.stringify(filtres));
  });
  lieu.addEventListener("change", () => appliquer("lieu", lieu.value));
  lieu.addEventListener("keydown", (e) => { if (e.key === "Enter") appliquer("lieu", lieu.value); });
  zone.querySelector("[data-effacer]")?.addEventListener("click", () => {
    filtres = { ...VIDES };
    localStorage.removeItem(CLE);
    changer();
  });
  zone.querySelector("[data-plier]").addEventListener("click", () => {
    zone.dataset.ouvert = zone.dataset.ouvert ? "" : "1";
    changer();
  });
}
