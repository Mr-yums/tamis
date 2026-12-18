// Fiche de profil tirée du CV : chaque valeur dit d'où elle vient (règles, IA, toi) et si ses mots
// figurent dans le CV. L'utilisateur relit et corrige ; ses saisies ne sont jamais remplacées.
import { api } from "./api.js";
import { h, toast } from "./format.js";
import { icone } from "./icones.js";

const ORIGINES = { regles: "règles", agent: "IA", toi: "toi" };

function etiquettes(c) {
  if (!c || !c.valeur) return "";
  const origine = `<span class="badge neutre">${ORIGINES[c.origine] || c.origine}</span>`;
  const hors = !c.dans_cv && c.origine !== "toi" ? `<span class="badge doute">${icone("alerte")}absent du CV</span>` : "";
  return `<span class="fiche-etiquettes">${origine}${hors}</span>`;
}

function provenance(donnees) {
  const f = donnees.fiche;
  const tete = f.proposee_par
    ? `Complétée par ${h(f.proposee_par)}, à partir de ton CV. Relis : ce qui est marqué « absent du CV » n'y figure pas mot pour mot.`
    : `Extraite par règles, sans IA : Tamis lit les titres de ton CV (« Compétences », « Expériences »…). Pour une lecture plus fine, demande à l'IA que tu as branchée à Tamis : « Complète ma fiche de profil Tamis depuis mon CV ».`;
  const manque = donnees.a_completer.length
    ? `<p class="fiche-manque"><strong>À compléter :</strong> ${donnees.a_completer.map(h).join(", ")}</p>` : "";
  return `<p class="provenance">${tete}</p>${manque}`;
}

/** Bloc HTML de la fiche (vide si aucun CV). */
export function blocFiche(donnees) {
  if (!donnees.fiche) return `<p class="aide">Importe ton CV : Tamis en tirera une fiche à relire.</p>`;
  const f = donnees.fiche;
  const champs = donnees.champs.map(({ code, libelle }) => {
    const c = f[code];
    const zone = code === "resume"
      ? `<textarea id="f-${code}" class="court" rows="4">${h(c.valeur)}</textarea>`
      : `<input id="f-${code}" value="${h(c.valeur)}" autocomplete="off">`;
    return `<div class="champ"><label for="f-${code}">${h(libelle)} ${etiquettes(c)}</label>${zone}</div>`;
  }).join("");
  const listes = donnees.listes.map(({ code, libelle }) => {
    const items = f[code];
    const hors = items.filter((c) => !c.dans_cv && c.origine !== "toi");
    return `<div class="champ"><label for="f-${code}">${h(libelle)} <span class="aide-inline">une par ligne</span></label>
      <textarea id="f-${code}" class="court" rows="${Math.min(10, Math.max(3, items.length + 1))}">${h(items.map((c) => c.valeur).join("\n"))}</textarea>
      ${hors.length ? `<p class="fiche-hors">${icone("alerte")}Absent du CV : ${hors.map((c) => h(c.valeur)).join(" · ")}</p>` : ""}</div>`;
  }).join("");
  return `${provenance(donnees)}<div class="fiche">${champs}${listes}</div>
    <button class="bouton principal" type="button" id="f-enregistrer">Enregistrer la fiche</button>`;
}

/** Branche le bouton d'enregistrement. */
export function brancherFiche(zone, donnees, apres) {
  zone.querySelector("#f-enregistrer")?.addEventListener("click", async (ev) => {
    const bouton = ev.currentTarget;
    const champs = {};
    const listes = {};
    donnees.champs.forEach(({ code }) => { champs[code] = zone.querySelector(`#f-${code}`).value; });
    donnees.listes.forEach(({ code }) => {
      listes[code] = zone.querySelector(`#f-${code}`).value.split("\n").map((l) => l.trim()).filter(Boolean);
    });
    bouton.disabled = true;
    try {
      await api("/api/profil/fiche", { methode: "PUT", corps: { champs, listes } });
      toast("Fiche enregistrée.", "succes");
      await apres();
    } catch (e) { toast(e.message, "erreur"); bouton.disabled = false; }
  });
}

/** Choix du mode : emploi ou missions freelance. */
export function blocMode(mode) {
  const choix = (code, titre, texte) => `
    <button type="button" role="radio" class="source ${mode === code ? "choisie" : ""}" data-mode="${code}" aria-checked="${mode === code}">
      <strong>${titre}</strong><span>${texte}</span>
    </button>`;
  return `<div class="sources" role="radiogroup" aria-label="Ce que tu cherches">
    ${choix("emploi", "Emploi", "CDI, CDD… : la collecte vise les offres d'emploi.")}
    ${choix("freelance", "Freelance", "Missions en indépendant : la collecte ajoute « freelance » et vise aussi les plateformes de missions.")}
  </div>`;
}

export function brancherMode(zone, apres) {
  zone.querySelectorAll("[data-mode]").forEach((b) => b.addEventListener("click", async () => {
    try {
      await api("/api/profil/mode", { methode: "PUT", corps: { mode: b.dataset.mode } });
      toast(b.dataset.mode === "freelance" ? "Mode freelance : les prochaines collectes visent des missions." : "Mode emploi : les prochaines collectes visent des offres d'emploi.", "succes");
      await apres();
    } catch (e) { toast(e.message, "erreur"); }
  }));
}
