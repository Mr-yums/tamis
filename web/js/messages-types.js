// Bibliothèque des messages types (mode Freelance) : le candidat les choisit, les modifie, en ajoute.
// Champs remplis par Tamis : {poste}, {entreprise}, {besoin}, {apport}, {nom} ; ce qu'il ne sait pas
// reste « [À compléter] ». Règle : le besoin du client d'abord, jamais de prix.
import { api } from "./api.js";
import { h, toast } from "./format.js";
import { icone } from "./icones.js";
import { confirmer } from "./vues.js";

export const USAGES = { reponse_mission: "Réponse à une mission", contact_reseau: "Prise de contact réseau", relance: "Relance" };

export async function chargerMessagesTypes() {
  return (await api("/api/messages-types")).messages_types;
}

function fiche(m) {
  const options = Object.entries(USAGES).map(([v, l]) => `<option value="${v}" ${v === m.usage ? "selected" : ""}>${l}</option>`).join("");
  return `
    <fieldset class="message-type" data-id="${h(m.id)}">
      <div class="deux-champs">
        <div class="champ"><label for="mt-nom-${h(m.id)}">Nom</label><input id="mt-nom-${h(m.id)}" data-champ="nom" value="${h(m.nom)}"></div>
        <div class="champ"><label for="mt-usage-${h(m.id)}">Usage</label><select id="mt-usage-${h(m.id)}" data-champ="usage">${options}</select></div>
      </div>
      <div class="champ"><label for="mt-objet-${h(m.id)}">Objet</label><input id="mt-objet-${h(m.id)}" data-champ="objet" value="${h(m.objet)}"></div>
      <div class="champ"><label for="mt-corps-${h(m.id)}">Texte</label><textarea id="mt-corps-${h(m.id)}" data-champ="corps" rows="7">${h(m.corps)}</textarea></div>
      <div class="boutons">
        <button class="bouton principal petit" type="button" data-mt="enregistrer">Enregistrer</button>
        <button class="bouton fantome rouge petit" type="button" data-mt="supprimer">${icone("corbeille")}Supprimer</button>
      </div>
    </fieldset>`;
}

function lireFiche(f) {
  const champ = (c) => f.querySelector(`[data-champ="${c}"]`).value;
  return { id: f.dataset.id, nom: champ("nom"), usage: champ("usage"), objet: champ("objet"), corps: champ("corps") };
}

function dialogue() {
  let d = document.getElementById("messages-types");
  if (!d) {
    d = document.createElement("dialog");
    d.id = "messages-types";
    d.className = "confirmation messages-types";
    d.setAttribute("aria-labelledby", "mt-titre");
    document.body.append(d);
  }
  return d;
}

/** Ouvre la bibliothèque ; résout la liste à jour à la fermeture. */
export async function ouvrirMessagesTypes() {
  const d = dialogue();
  let liste = await chargerMessagesTypes();
  // Identifiants connus du serveur (un « nouveau » non enregistré se retire sans appel).
  let enregistres = new Set(liste.map((m) => m.id));
  const dessiner = () => {
    d.innerHTML = `
      <div class="corps">
        <div class="mt-tete"><h3 id="mt-titre">Mes messages types</h3>
          <button class="bouton rond" type="button" data-mt="fermer" aria-label="Fermer">${icone("croix")}</button></div>
        <p class="aide">Champs remplis par Tamis : <code>{poste}</code> <code>{entreprise}</code> <code>{besoin}</code> <code>{apport}</code> <code>{nom}</code>. Ce que Tamis ne sait pas reste « [À compléter] ». Le besoin du client d'abord, jamais de prix : Tamis le vérifie.</p>
        ${liste.map(fiche).join("")}
        <button class="bouton" type="button" data-mt="nouveau">${icone("crayon")}Nouveau message type</button>
      </div>`;
    d.querySelectorAll("[data-mt]").forEach((b) => b.addEventListener("click", () => agir(b)));
  };
  const agir = async (b) => {
    const f = b.closest("fieldset");
    try {
      if (b.dataset.mt === "fermer") { d.close(); return; }
      if (b.dataset.mt === "nouveau") {
        liste = [...liste, { id: `perso-${Date.now().toString(36)}`, nom: "Nouveau message", usage: "reponse_mission", objet: "{poste}", corps: "Bonjour,\n\n{besoin}\n\n{apport}\n\n{nom}" }];
      } else if (b.dataset.mt === "enregistrer") {
        liste = (await api("/api/messages-types", { methode: "PUT", corps: lireFiche(f) })).messages_types;
        toast("Message type enregistré.", "succes");
      } else if (b.dataset.mt === "supprimer") {
        if (!(await confirmer({ titre: "Supprimer ce message type ?", texte: "Les brouillons déjà écrits ne changent pas.", bouton: "Supprimer", danger: true }))) return;
        const id = f.dataset.id;
        liste = enregistres.has(id)
          ? (await api(`/api/messages-types/${encodeURIComponent(id)}`, { methode: "DELETE" })).messages_types
          : liste.filter((m) => m.id !== id);
      }
      enregistres = new Set([...enregistres].filter((id) => liste.some((m) => m.id === id)));
      if (b.dataset.mt === "enregistrer") enregistres.add(f.dataset.id);
      dessiner();
    } catch (e) { toast(e.message, "erreur"); }
  };
  dessiner();
  d.showModal();
  return new Promise((resoudre) => d.addEventListener("close", () => resoudre(liste), { once: true }));
}
