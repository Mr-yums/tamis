// Vue « Documents » : bibliothèque (CV de base et ses versions, CV adaptés, lettres), filtres,
// aperçu façon page avec ce qui a été adapté, édition pleine page, téléchargement, dépôt Gmail, suppression.
import { api } from "./api.js";
import { dateHeure, h, quantite, toast } from "./format.js";
import { icone } from "./icones.js";
import { legende, page } from "./apercu.js";
import { ouvrirEditeur } from "./editeur.js";
import { ouvrirProfil } from "./profil.js";
import { confirmer } from "./vues.js";

const ETATS = {
  actuel: ["Actuel", "ok"], ancien: ["Ancienne version", "neutre"], brouillon: ["Brouillon", "accent"],
  depose: ["Déposé dans Gmail", "ok"], envoye: ["Envoyé par toi", "doute"],
};
const TYPES = { cv_base: "CV de base", cv_adapte: "CV adapté", lettre: "Lettre" };
const ICONES = { cv_base: "cv", cv_adapte: "crayon", lettre: "enveloppe" };

let docs = null;
let erreur = null;
let filtres = { texte: "", type: "", etat: "", entreprise: "" };
let choisi = null;
let lu = null;
let montrerRetraits = false;
// Sur écran étroit, on montre soit la liste, soit l'aperçu (avec un bouton retour).
let apercuOuvert = false;
let rafraichirTout = async () => {};

const zone = () => document.getElementById("vue-documents");

function visibles() {
  const t = filtres.texte.trim().toLowerCase();
  return docs.filter((d) =>
    (!filtres.type || d.genre === filtres.type)
    && (!filtres.etat || d.etat === filtres.etat)
    && (!filtres.entreprise || d.entreprise === filtres.entreprise)
    && (!t || [d.titre, d.entreprise, d.offre_titre].some((x) => (x || "").toLowerCase().includes(t))));
}

function ligne(d) {
  const [etat, classe] = ETATS[d.etat];
  return `
    <button type="button" class="doc ${d.id === choisi ? "choisi" : ""}" data-doc="${h(d.id)}">
      <span class="doc-icone ${h(d.genre)}" aria-hidden="true">${icone(ICONES[d.genre])}</span>
      <span class="doc-texte">
        <span class="doc-type">${h(TYPES[d.genre])}${d.entreprise ? ` · ${h(d.entreprise)}` : ""}</span>
        <strong>${h(d.titre)}</strong>
        <span class="doc-meta">${d.date ? h(dateHeure(d.date)) : "date d'import inconnue"}</span>
      </span>
      <span class="doc-etats">
        <span class="badge ${classe}">${etat}</span>
        ${d.alertes.length ? `<span class="badge manque" title="Alertes de contrôle">${icone("alerte")}${d.alertes.length}</span>` : ""}
      </span>
    </button>`;
}

function outils() {
  const entreprises = [...new Set(docs.map((d) => d.entreprise).filter(Boolean))].sort();
  const option = (v, l, courant) => `<option value="${h(v)}" ${v === courant ? "selected" : ""}>${h(l)}</option>`;
  return `
    <div class="outils-docs">
      <input type="search" id="d-recherche" placeholder="Rechercher un titre ou une entreprise" value="${h(filtres.texte)}">
      <div class="segment" role="group" aria-label="Type">
        ${[["", "Tous"], ["cv_base", "CV de base"], ["cv_adapte", "CV adaptés"], ["lettre", "Lettres"]].map(([v, l]) =>
          `<button type="button" data-type="${v}" aria-pressed="${filtres.type === v}">${l}</button>`).join("")}
      </div>
      <select id="d-etat" aria-label="État">${option("", "Tous les états", filtres.etat)}${Object.entries(ETATS).map(([v, [l]]) => option(v, l, filtres.etat)).join("")}</select>
      <select id="d-entreprise" aria-label="Entreprise">${option("", "Toutes les entreprises", filtres.entreprise)}${entreprises.map((e) => option(e, e, filtres.entreprise)).join("")}</select>
    </div>`;
}

function apercu() {
  if (!choisi) return `<div class="etat-vue"><div class="grand-icone">${icone("document")}</div><h3>Choisis un document</h3><p>Son aperçu s'affiche ici, avec ce qui a été adapté pour l'offre.</p></div>`;
  if (!lu) return `<div class="feuille"><div class="squelette" style="height:22px;width:50%"></div><div class="squelette" style="height:340px;margin-top:18px"></div></div>`;
  const d = lu.document;
  const depot = d.genre !== "cv_base";
  const retour = `<button type="button" class="bouton retour-liste" data-action="liste">${icone("retour")}Tous les documents</button>`;
  const actions = `
    <div class="actions-doc">
      <button class="bouton" data-action="editer">${icone("crayon")}Éditer en pleine page</button>
      <a class="bouton" href="/api/documents/${encodeURIComponent(d.id)}/telecharger?format=md" download>${icone("deposer")}Markdown</a>
      <a class="bouton" href="/api/documents/${encodeURIComponent(d.id)}/telecharger?format=txt" download>${icone("deposer")}Texte</a>
      <button class="bouton" data-action="imprimer" title="Enregistrer en PDF depuis la fenêtre d'impression du navigateur">${icone("imprimante")}Imprimer / PDF</button>
      ${depot ? `<button class="bouton vert" data-action="gmail">${icone("enveloppe")}${d.etat === "depose" ? "Redéposer dans Gmail" : "Déposer dans Gmail"}</button>
                      <button class="bouton fantome rouge" data-action="supprimer">${icone("corbeille")}Supprimer</button>`
                   : `<button class="bouton principal" data-action="version">Importer une nouvelle version</button>`}
    </div>`;
  const alertes = d.alertes.length
    ? `<div class="alertes-doc"><strong>${quantite(d.alertes.length, "alerte", "alertes")} de contrôle</strong><ul>${d.alertes.map((a) => `<li>${h(a)}</li>`).join("")}</ul></div>` : "";
  return `
    ${retour}
    <div class="apercu-tete">
      <div>
        <p class="doc-type">${h(TYPES[d.genre])} · ${h(ETATS[d.etat][0])}${d.dossier ? ` · ${h(d.dossier)}` : ""}</p>
        <h3>${h(d.titre)}</h3>
        ${d.offre_id ? `<button type="button" class="lien" data-action="offre">${h(d.offre_titre)}${d.entreprise ? ` · ${h(d.entreprise)}` : ""} → voir la fiche</button>` : ""}
        ${lu.destinataire ? `<p class="doc-meta">Destinataire : ${h(lu.destinataire)}</p>` : ""}
      </div>
    </div>
    ${actions}
    ${alertes}
    ${legende(lu.diff, lu.base_version, montrerRetraits)}<article class="feuille">${page(lu.texte, lu.diff, montrerRetraits)}</article>`;
}

function dessiner() {
  const z = zone();
  // Le défilement de la liste survit au redessin (retour exact après l'éditeur ou un filtre).
  const defilement = z.querySelector(".liste-docs")?.scrollTop || 0;
  const aCv = docs?.some((d) => d.genre === "cv_base");
  const tete = `<div class="page-tete"><div><h2>Documents</h2><p>Ton CV de base, et pour chaque offre le CV adapté et la lettre. Rien ne part sans toi.</p></div>
    ${aCv ? `<button class="bouton" data-action="version">Importer une nouvelle version du CV</button>` : ""}</div>`;
  if (erreur) {
    z.innerHTML = `${tete}<div class="etat-vue"><div class="grand-icone erreur">${icone("alerte")}</div><h3>Documents indisponibles</h3><p>${h(erreur)}</p><button class="bouton" data-action="recharger">Réessayer</button></div>`;
  } else if (!docs) {
    z.innerHTML = `${tete}<div class="docs-grille"><div class="liste-docs">${"<div class='squelette' style='height:64px'></div>".repeat(5)}</div><div class="squelette" style="height:420px"></div></div>`;
  } else if (!docs.length) {
    z.innerHTML = `${tete}<div class="etat-vue"><div class="grand-icone">${icone("dossier")}</div><h3>Aucun document pour l'instant</h3><p>Importe ton CV : il devient ton CV de base. Les CV adaptés et les lettres apparaîtront ici dès qu'un brouillon sera préparé.</p><button class="bouton principal" data-action="version">Importer mon CV</button></div>`;
  } else {
    const liste = visibles();
    z.innerHTML = `${tete}${outils()}
      <div class="docs-grille ${apercuOuvert ? "montre-apercu" : ""}">
        <div class="liste-docs">${liste.length ? liste.map(ligne).join("")
          : `<div class="etat-vue petit"><div class="grand-icone">${icone("loupe")}</div><h3>Aucun document ne correspond</h3><button class="bouton petit" data-action="effacer">Effacer les filtres</button></div>`}</div>
        <section class="apercu" aria-live="polite">${apercu()}</section>
      </div>`;
  }
  const liste = z.querySelector(".liste-docs");
  if (liste) liste.scrollTop = defilement;
  brancher(z);
}

async function choisir(id) {
  choisi = id; lu = null; apercuOuvert = true;
  dessiner();
  try { lu = await api(`/api/documents/${encodeURIComponent(id)}`); } catch (e) { toast(e.message, "erreur"); choisi = null; }
  dessiner();
}

async function action(nom) {
  const d = lu?.document;
  switch (nom) {
    case "recharger": return rendreDocuments();
    case "effacer": filtres = { texte: "", type: "", etat: "", entreprise: "" }; return dessiner();
    case "version": return ouvrirProfil(async () => { await rafraichirTout(); await rendreDocuments(); });
    case "liste": apercuOuvert = false; dessiner(); return window.scrollTo({ top: 0 });
    case "editer": {
      if (!await editer(d)) return;
      break;
    }
    case "retraits": montrerRetraits = !montrerRetraits; return dessiner();
    case "imprimer": return window.print();
    case "offre": return document.dispatchEvent(new CustomEvent("tamis:ouvrir-offre", { detail: d.offre_id }));
    case "gmail": {
      const r = await deposerDansLaBoite(`/api/documents/${encodeURIComponent(d.id)}/gmail`);
      if (!r) return;
      toast(`Déposé dans « ${r.brouillon.dossier} » (${r.boite}). Rien n'a été envoyé.`, "succes");
      break;
    }
    case "supprimer": {
      const depose = d.etat === "depose" || Boolean(d.dossier);
      const ok = await confirmer({
        titre: "Supprimer ce brouillon ?",
        texte: "Le CV adapté et la lettre de cette offre sont supprimés ensemble. Si la carte était en « Brouillon prêt », elle revient en « Gardées ».",
        alerte: depose ? `Il est aussi dans « ${d.dossier || "Brouillons"} » de Gmail : le supprimer ici ne le retire pas de Gmail.` : "",
        bouton: "Supprimer", danger: true,
      });
      if (!ok) return;
      const { suppression } = await api(`/api/documents/${encodeURIComponent(d.id)}`, { methode: "DELETE" });
      toast(suppression.message, "succes");
      choisi = null; lu = null;
      break;
    }
    default: return;
  }
  await rafraichirTout();
  await rendreDocuments(true);
  if (nom === "editer") zone().querySelector('[data-action="editer"]')?.focus({ preventScroll: true });
}

/** Ouvre le document dans l'éditeur pleine page ; vrai s'il a été enregistré. */
async function editer(d) {
  const { enregistre } = await ouvrirEditeur({
    cle: `document:${d.id}`,
    genre: `${TYPES[d.genre]}${d.entreprise ? ` · ${d.entreprise}` : ""}`,
    titre: d.titre,
    texte: lu.texte,
    pagesConseillees: d.genre === "lettre" ? 1 : 2,
    enregistrer: async (texte) => {
      lu = await api(`/api/documents/${encodeURIComponent(d.id)}`, { methode: "PUT", corps: { texte } });
      choisi = lu.document.id;
    },
  });
  if (enregistre) {
    toast(d.genre === "cv_base" ? "Nouvelle version du CV enregistrée ; l'ancienne est conservée." : "Document enregistré.", "succes");
  }
  return enregistre;
}

function brancher(z) {
  z.querySelectorAll("[data-action]").forEach((b) => b.addEventListener("click", async (ev) => {
    const el = ev.currentTarget;
    // L'éditeur est modal : son bouton reste actif pour y revenir au retour (focus rendu).
    if (el.dataset.action !== "editer") el.disabled = true;
    try { await action(el.dataset.action); } catch (e) { toast(e.message, "erreur"); } finally { if (el.isConnected) el.disabled = false; }
  }));
  z.querySelectorAll("[data-doc]").forEach((b) => b.addEventListener("click", () => choisir(b.dataset.doc)));
  z.querySelectorAll("[data-type]").forEach((b) => b.addEventListener("click", () => { filtres.type = b.dataset.type; dessiner(); }));
  z.querySelector("#d-etat")?.addEventListener("change", (e) => { filtres.etat = e.target.value; dessiner(); });
  z.querySelector("#d-entreprise")?.addEventListener("change", (e) => { filtres.entreprise = e.target.value; dessiner(); });
  const recherche = z.querySelector("#d-recherche");
  recherche?.addEventListener("input", (e) => {
    filtres.texte = e.target.value;
    const pos = e.target.selectionStart;
    dessiner();
    const r = zone().querySelector("#d-recherche");
    r.focus(); r.setSelectionRange(pos, pos);
  });
}

/** Charge et dessine la bibliothèque. `garder` conserve le document ouvert. */
export async function rendreDocuments(garder = false) {
  if (!garder) { docs = null; erreur = null; dessiner(); }
  try {
    docs = (await api("/api/documents")).documents;
    erreur = null;
  } catch (e) { erreur = e.message; }
  const demande = new URLSearchParams(location.search).get("document");
  if (!choisi && demande && docs?.some((d) => d.id === demande)) { choisi = demande; apercuOuvert = true; }
  if (!choisi && docs?.length) choisi = docs[0].id;
  if (choisi && docs && !docs.some((d) => d.id === choisi)) choisi = null;
  if (choisi && (!lu || lu.document.id !== choisi || garder)) {
    try { lu = await api(`/api/documents/${encodeURIComponent(choisi)}`); } catch { lu = null; }
  }
  dessiner();
}

export function initialiserDocuments(rafraichir) {
  rafraichirTout = rafraichir;
}
