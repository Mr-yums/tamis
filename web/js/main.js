// Démarrage de l'interface : chargement, rafraîchissement régulier
// (on voit l'agent travailler en direct), boutons de l'en-tête.
import { api } from "./api.js";
import { rendreCompteur } from "./compteur.js";
import { rendreTableau } from "./tableau.js";
import { filtrer, rendreFiltres } from "./filtres.js";
import { fermerDetail, ouvrirDetail } from "./detail.js";
import { fermerProfil, ouvrirProfil } from "./profil.js";
import { rendreJournal } from "./activite.js";
import { initialiserTheme } from "./theme.js";
import { initialiserVerrouDefilement } from "./defilement.js";
import { toast } from "./format.js";
import { fermerCollecte, ouvrirCollecte } from "./collecte.js";
import { initialiserReglages, rendreReglages } from "./reglages.js";
import { initialiserDocuments, rendreDocuments } from "./documents.js";
import { afficherVue, rendreBandeau, surVue, vueCourante } from "./vues.js";

let etat = { boite: "", boite_reelle: false, configuration: {} };
let dernier = "";
let offres = [];

function rendre() {
  const affichees = filtrer(offres);
  rendreFiltres(offres, affichees, rendre);
  rendreTableau(affichees, {
    ouvrir: (id) => ouvrirDetail(id, rafraichir, etat),
    deplacer,
    rerendre: rendre,
  });
}

async function rafraichir() {
  const [e, c, o, j] = await Promise.all([
    api("/api/etat"), api("/api/compteur"), api("/api/offres"), api("/api/journal"),
  ]);
  etat = e;
  const empreinte = JSON.stringify([c, o, j, e]);
  if (empreinte === dernier) return;
  dernier = empreinte;
  offres = o.offres;
  rendreCompteur(c, e);
  rendreBandeau(e.configuration, c.collecte_reelle);
  rendre();
  rendreJournal(j.journal);
}

async function deplacer(id, colonne) {
  try {
    await api(`/api/offres/${encodeURIComponent(id)}/colonne`, { methode: "POST", corps: { colonne } });
    await rafraichir();
  } catch (e) { toast(e.message, "erreur"); }
}

function fermerTout() {
  fermerDetail(); fermerProfil(); fermerCollecte();
}

function demarrer() {
  initialiserTheme();
  initialiserVerrouDefilement();
  initialiserReglages(rafraichir);
  initialiserDocuments(rafraichir);
  surVue("reglages", rendreReglages);
  surVue("documents", () => rendreDocuments());
  window.addEventListener("hashchange", afficherVue);
  // Lien vers une carte précise d'une autre vue (« Branche ton IA » → carte « Ton IA » des Réglages).
  document.addEventListener("click", (e) => {
    const lien = e.target.closest("[data-aller]");
    if (lien) sessionStorage.setItem("tamis-aller", lien.dataset.aller);
  });
  document.getElementById("bouton-collecte").addEventListener("click", () => ouvrirCollecte(rafraichir));
  document.getElementById("bouton-profil").addEventListener("click", () => ouvrirProfil(rafraichir));
  document.addEventListener("tamis:ouvrir-offre", (e) => ouvrirDetail(e.detail, rafraichir, etat));
  document.querySelectorAll(".tiroir-fond").forEach((f) => f.addEventListener("click", fermerTout));
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !document.getElementById("confirmation").open) fermerTout(); });
  const parametres = new URLSearchParams(location.search);
  afficherVue();
  rafraichir()
    .then(() => {
      // Lien direct vers une offre ou le profil (pratique pour partager un écran).
      if (parametres.get("offre")) ouvrirDetail(parametres.get("offre"), rafraichir, etat, parametres.get("onglet"));
      if (parametres.get("profil")) ouvrirProfil(rafraichir);
      if (parametres.get("collecte")) ouvrirCollecte(rafraichir);
    })
    .catch((e) => toast(e.message, "erreur"));
  // Rafraîchissement régulier : une panne est dite une fois (pas un toast toutes les 5 s), le retour aussi.
  let enPanne = false;
  setInterval(() => {
    if (document.hidden || vueCourante() !== "tableau") return;
    rafraichir()
      .then(() => { if (enPanne) toast("Tamis répond de nouveau : le tableau est à jour.", "succes"); enPanne = false; })
      .catch((e) => { if (!enPanne) toast(`${e.message} Le tableau n'est plus à jour.`, "erreur"); enPanne = true; });
  }, 5000);
}

demarrer();
