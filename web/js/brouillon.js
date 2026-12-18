// Onglet Brouillon : lettre + CV adapté (Emploi) ou message de prise de contact (Freelance).
// Relire, corriger en pleine page, copier, mettre dans Gmail (sans jamais envoyer).
import { api } from "./api.js";
import { page } from "./apercu.js";
import { blocGmail, brancherGmail } from "./brouillon-gmail.js";
import { ouvrirEditeur } from "./editeur.js";
import { libelleMesure, mesurer } from "./editeur-mesure.js";
import { dateHeure, h, toast } from "./format.js";
import { icone } from "./icones.js";
import { chargerMessagesTypes, ouvrirMessagesTypes, USAGES } from "./messages-types.js";
import { confirmer } from "./vues.js";

const PIECES = {
  lettre: { libelle: "Lettre", pages: 1, aide: "l'entreprise et l'offre d'abord, puis ton apport, prouvé par ton CV." },
  cv_adapte: { libelle: "CV adapté (pièce jointe)", pages: 2, aide: "ton CV réorganisé pour l'offre, rien d'ajouté." },
  message: { libelle: "Message", pages: 0, aide: "600 caractères au plus · le besoin du client d'abord, jamais de prix." },
};

/** Une pièce du brouillon : la page en réduction, cliquable, et sa mesure. */
function piece(champ, texte, cle = champ) {
  const p = PIECES[cle];
  const contenu = texte.trim()
    ? `<article class="feuille">${page(texte, null, false)}</article>`
    : `<span class="brouillon-vide">${icone("crayon")}Vide pour l'instant : ouvre la page pour écrire.</span>`;
  const mesure = cle === "message" ? `${[...texte.trim()].length} caractères` : libelleMesure(mesurer(texte), p.pages).texte;
  return `
    <section class="brouillon-piece" data-piece="${champ}">
      <div class="brouillon-piece-tete">
        <h3>${p.libelle}</h3>
        <div class="boutons">
          ${cle === "message" ? `<button class="bouton petit" type="button" data-copier-message>${icone("document")}Copier</button>` : ""}
          <button class="bouton petit" type="button" data-editer="${champ}">${icone("crayon")}Éditer en pleine page</button>
        </div>
      </div>
      <button type="button" class="brouillon-feuille" data-editer="${champ}" aria-label="${h(`Ouvrir « ${p.libelle} » en pleine page`)}">${contenu}</button>
      <p class="aide">${h(mesure)} · ${p.aide}</p>
    </section>`;
}

/** Ce que Tamis a vérifié : passages de l'offre repris et preuves du CV. */
function verifications(b) {
  const n = (b.citations_offre || []).length + (b.appuis || []).length;
  if (!n) return "";
  const offre = (b.citations_offre || []).map((c) => `<li>${icone("coche")}Offre : « ${h(c)} »</li>`).join("");
  const cv = (b.appuis || []).map((a) => `<li>${icone("coche")}« ${h(a.phrase)} » ← CV : « ${h(a.citation_cv)} »</li>`).join("");
  return `<details class="verifications"><summary>${icone("bouclier")}Vérifié par Tamis : ${n} citation${n > 1 ? "s" : ""} retrouvée${n > 1 ? "s" : ""} mot pour mot</summary><ul>${offre}${cv}</ul></details>`;
}

async function videBrouillon(zone, offre, recharger) {
  zone.innerHTML = `
    <div class="vide-brouillon">
      <div class="grand-icone">${icone("enveloppe")}</div>
      <p><b>Pas encore de brouillon.</b></p>
      <p>Ton IA l'écrit pour toi (Réglages › Ton IA) : lettre et CV adaptés à l'entreprise et à l'offre, ou message type adapté, chaque fait vérifié dans ton CV.</p>
      <p>Sans IA, pars d'un modèle de base honnête : ce que Tamis ne sait pas reste « [À compléter] ».</p>
      <div class="choix-modele">
        <button class="bouton" type="button" data-modele="lettre">${icone("document")}Lettre + CV (emploi)</button>
        <span class="ligne-champ"><select id="b-modele" aria-label="Message type"></select>
          <button class="bouton" type="button" data-modele="message">${icone("enveloppe")}Message (freelance)</button></span>
      </div>
    </div>`;
  const choix = zone.querySelector("#b-modele");
  try {
    choix.innerHTML = (await chargerMessagesTypes()).map((m) => `<option value="${h(m.id)}">${h(m.nom)}</option>`).join("");
  } catch (e) { toast(e.message, "erreur"); }
  zone.querySelectorAll("[data-modele]").forEach((b) => b.addEventListener("click", async () => {
    const corps = b.dataset.modele === "lettre" ? { genre: "lettre" } : { genre: "message", modele_id: choix.value };
    try {
      await api(`/api/offres/${encodeURIComponent(offre.id)}/brouillon/modele`, { methode: "POST", corps });
      toast("Modèle de base posé (sans IA) : complète les passages « [À compléter] ».", "succes");
      recharger();
    } catch (e) { toast(e.message, "erreur"); }
  }));
}

/** Barre de choix du message type (Freelance). */
function barreModele(b, modeles) {
  const options = modeles.map((m) => `<option value="${h(m.id)}" ${m.id === b.modele ? "selected" : ""}>${h(m.nom)}${USAGES[m.usage] && USAGES[m.usage] !== m.nom ? ` · ${h(USAGES[m.usage])}` : ""}</option>`).join("");
  return `
    <div class="barre-modele">
      <label for="b-modele">Message type</label>
      <select id="b-modele">${options}</select>
      <button class="bouton petit" type="button" id="b-repartir">Repartir de ce modèle</button>
      <button class="bouton fantome petit" type="button" id="b-gerer">Mes messages types</button>
    </div>`;
}

export async function rendreBrouillon(zone, offre, brouillon, etat, recharger) {
  if (!brouillon) { await videBrouillon(zone, offre, recharger); return; }
  const message = brouillon.genre === "message";
  const modeles = message ? await chargerMessagesTypes().catch(() => []) : [];
  const alertes = brouillon.alertes?.length
    ? `<div class="alertes" style="margin:0 0 18px"><b>À relire</b><ul>${brouillon.alertes.map((a) => `<li>${h(a)}</li>`).join("")}</ul></div>`
    : "";
  const auteur = brouillon.auteur ? `Préparé par ${h(brouillon.auteur)} le ${h(dateHeure(brouillon.maj))}` : "";
  const rappel = message
    ? "<strong>Tamis ne poste rien.</strong> Copie le message et colle-le sur la plateforme ou dans ton courriel."
    : "<strong>Tamis n'envoie rien.</strong> Le brouillon va dans ton dossier Brouillons : tu relis, tu cliques « Envoyer » toi-même.";
  const pieces = message
    ? piece("lettre", brouillon.lettre, "message") + (brouillon.cv_adapte?.trim() ? piece("cv_adapte", brouillon.cv_adapte) : "")
    : piece("lettre", brouillon.lettre) + piece("cv_adapte", brouillon.cv_adapte);
  zone.innerHTML = `
    <div class="rappel">${icone("bouclier")}<span>${rappel}</span></div>
    ${alertes}
    ${message ? barreModele(brouillon, modeles) : ""}
    <div class="deux-champs">
      <div class="champ"><label for="b-objet">Objet</label><input id="b-objet" value="${h(brouillon.objet)}"></div>
      <div class="champ"><label for="b-dest">Destinataire</label><input id="b-dest" placeholder="adresse du recruteur (facultatif)" value="${h(brouillon.destinataire || "")}"></div>
    </div>
    <div class="brouillon-pieces${message ? " seul" : ""}">${pieces}</div>
    ${verifications(brouillon)}
    <p class="colonne-aide">${auteur}</p>
    <div class="actions-detail"><button class="bouton" type="button" id="b-enregistrer">Enregistrer</button></div>
    ${blocGmail(offre, brouillon, etat)}`;
  const textes = { lettre: brouillon.lettre, cv_adapte: brouillon.cv_adapte || "" };
  // Le corps renvoyé garde genre, modèle et citations : une correction ne les perd pas.
  const lire = () => ({
    ...brouillon,
    objet: zone.querySelector("#b-objet").value,
    destinataire: zone.querySelector("#b-dest").value || null,
    ...textes,
  });
  const chemin = `/api/offres/${encodeURIComponent(offre.id)}/brouillon`;
  const enregistrer = () => api(chemin, { methode: "PUT", corps: lire() });
  const brancherPiece = (section) => {
    section.querySelectorAll("[data-editer]").forEach((b) => b.addEventListener("click", () => editer(b.dataset.editer, b)));
    section.querySelector("[data-copier-message]")?.addEventListener("click", async () => {
      try { await navigator.clipboard.writeText(textes.lettre); toast("Message copié.", "succes"); } catch { toast("Copie impossible ici : sélectionne le texte à la main.", "erreur"); }
    });
  };
  const cleDe = (champ) => (message && champ === "lettre" ? "message" : champ);
  // Enregistré depuis l'éditeur : seule la pièce est redessinée, le tiroir garde sa position.
  const editer = async (champ, depuis) => {
    const cle = cleDe(champ);
    const { enregistre } = await ouvrirEditeur({
      cle: `brouillon:${offre.id}:${champ}`,
      genre: `${PIECES[cle].libelle}${offre.entreprise ? ` · ${offre.entreprise}` : ""}`,
      titre: offre.titre,
      texte: textes[champ],
      pagesConseillees: PIECES[cle].pages,
      enregistrer: async (texte) => { await api(chemin, { methode: "PUT", corps: { ...lire(), [champ]: texte } }); textes[champ] = texte; },
    });
    if (!enregistre) return;
    zone.querySelector(`[data-piece="${champ}"]`).outerHTML = piece(champ, textes[champ], cle);
    const nouvelle = zone.querySelector(`[data-piece="${champ}"]`);
    brancherPiece(nouvelle);
    nouvelle.querySelector(depuis.classList.contains("brouillon-feuille") ? ".brouillon-feuille" : "[data-editer].bouton").focus({ preventScroll: true });
    toast("Brouillon enregistré.", "succes");
  };
  zone.querySelectorAll("[data-piece]").forEach(brancherPiece);
  zone.querySelector("#b-enregistrer").addEventListener("click", async () => {
    try { await enregistrer(); toast("Brouillon enregistré.", "succes"); recharger(); } catch (e) { toast(e.message, "erreur"); }
  });
  zone.querySelector("#b-gerer")?.addEventListener("click", async () => { await ouvrirMessagesTypes(); recharger(); });
  zone.querySelector("#b-repartir")?.addEventListener("click", async () => {
    const ok = await confirmer({ titre: "Repartir de ce modèle ?", texte: "Le message actuel sera remplacé par le message type choisi, rempli pour cette offre.", bouton: "Remplacer" });
    if (!ok) return;
    try {
      await api(`${chemin}/modele`, { methode: "POST", corps: { genre: "message", modele_id: zone.querySelector("#b-modele").value } });
      recharger();
    } catch (e) { toast(e.message, "erreur"); }
  });
  brancherGmail(zone, offre, { lire, enregistrer, recharger });
}
