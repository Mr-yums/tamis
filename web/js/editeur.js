// Éditeur pleine page : la lettre ou le CV s'ouvre au centre de l'écran, comme une feuille A4,
// au-dessus d'un fond atténué. Commun à la vue Documents et à l'onglet Brouillon.
// Fenêtre modale (focus gardé dedans), Ctrl+S enregistre, Échap ferme (confirmation si modifié),
// et le focus revient exactement sur l'élément d'où l'on vient. La frappe est gardée localement
// (reprise proposée à la réouverture) et le Markdown est coloré sous la zone de saisie.
import { h } from "./format.js";
import { icone } from "./icones.js";
import { page } from "./apercu.js";
import { libelleMesure, mesurer } from "./editeur-mesure.js";
import { ecrireLocal, effacerLocal, lireLocal, proposition } from "./editeur-local.js";
import { relief } from "./editeur-relief.js";
import { confirmer } from "./vues.js";

const FOCALISABLES = 'button:not([disabled]), textarea, [href], input, select, [tabindex]:not([tabindex="-1"])';
const fenetre = () => document.getElementById("editeur");
const INTERVALLE_LOCAL = 2000;

function gabarit({ genre, titre }) {
  return `
    <div class="editeur-barre">
      <div class="editeur-titre">
        <p class="doc-type">${h(genre)}</p>
        <h2 id="editeur-titre">${h(titre)}</h2>
      </div>
      <div class="segment" role="group" aria-label="Affichage">
        <button type="button" data-mode="texte" aria-pressed="true">${icone("crayon")}Texte</button>
        <button type="button" data-mode="apercu" aria-pressed="false">${icone("document")}Aperçu</button>
      </div>
      <div class="editeur-actions">
        <button type="button" class="bouton" data-editeur="annuler">Annuler</button>
        <button type="button" class="bouton principal" data-editeur="enregistrer">Enregistrer</button>
      </div>
      <p class="editeur-etat">
        <span class="editeur-mesure" aria-live="polite"></span>
        <span class="editeur-modifie" hidden>· modifié, non enregistré</span>
        <span class="editeur-raccourcis">Ctrl+S enregistre · Échap ferme</span>
      </p>
      <p class="editeur-erreur" role="alert" hidden></p>
      <div class="editeur-reprise" role="status" hidden>
        <span class="editeur-reprise-texte"></span>
        <button type="button" class="bouton petit principal" data-reprise="oui">Reprendre</button>
        <button type="button" class="bouton petit" data-reprise="non">Ignorer</button>
      </div>
    </div>
    <div class="editeur-scene">
      <div class="editeur-page">
        <div class="editeur-saisie">
          <div class="editeur-relief" aria-hidden="true"></div>
          <textarea class="editeur-texte" spellcheck="true" aria-label="${h(`Texte : ${titre}`)}"></textarea>
        </div>
        <article class="editeur-apercu" hidden></article>
      </div>
    </div>`;
}

/**
 * Ouvre l'éditeur. `enregistrer(texte)` (asynchrone) sauvegarde ; une erreur reste affichée dans
 * l'éditeur. Résout `{ enregistre, texte }` à la fermeture.
 */
export function ouvrirEditeur({ cle, genre, titre, texte, enregistrer, pagesConseillees = 0 }) {
  const d = fenetre();
  const retour = document.activeElement;
  d.innerHTML = gabarit({ genre, titre });
  const zone = d.querySelector(".editeur-texte");
  const saisie = d.querySelector(".editeur-saisie");
  const fond = d.querySelector(".editeur-relief");
  const apercu = d.querySelector(".editeur-apercu");
  const scene = d.querySelector(".editeur-scene");
  const erreur = d.querySelector(".editeur-erreur");
  let reference = texte;
  zone.value = texte;

  const modifie = () => zone.value !== reference;
  // Le relief, dans le flux, donne la hauteur ; la zone de saisie transparente le recouvre exactement.
  const ajuster = () => { fond.innerHTML = relief(zone.value); };
  let minuterie = null;
  const garderLocal = () => {
    minuterie = null;
    if (modifie()) ecrireLocal(localStorage, cle, zone.value, texte);
    else effacerLocal(localStorage, cle);
  };
  const actualiser = () => {
    const { texte: libelle, depasse } = libelleMesure(mesurer(zone.value), pagesConseillees);
    const mesure = d.querySelector(".editeur-mesure");
    mesure.textContent = libelle;
    mesure.classList.toggle("depasse", depasse);
    d.querySelector(".editeur-modifie").hidden = !modifie();
  };
  const mode = (nom) => {
    const voirApercu = nom === "apercu";
    if (voirApercu) apercu.innerHTML = page(zone.value, null, false);
    saisie.hidden = voirApercu;
    apercu.hidden = !voirApercu;
    d.querySelectorAll("[data-mode]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.mode === nom)));
    if (!voirApercu) { ajuster(); zone.focus({ preventScroll: true }); }
  };
  const quitterPage = (ev) => { if (modifie()) ev.preventDefault(); };

  return new Promise((resoudre) => {
    let enCours = false;
    const fermer = (enregistre) => {
      window.removeEventListener("beforeunload", quitterPage);
      clearTimeout(minuterie);
      // Une reprise proposée mais ni acceptée ni ignorée reste disponible pour la prochaine fois.
      if (!repriseEnAttente) effacerLocal(localStorage, cle);
      d.close();
      d.innerHTML = "";
      if (retour?.isConnected) retour.focus({ preventScroll: true });
      resoudre({ enregistre, texte: zone.value });
    };
    const sauver = async () => {
      if (enCours) return;
      enCours = true;
      const bouton = d.querySelector('[data-editeur="enregistrer"]');
      bouton.disabled = true;
      erreur.hidden = true;
      try {
        await enregistrer(zone.value);
        reference = zone.value;
        fermer(true);
      } catch (e) {
        erreur.textContent = `Pas enregistré : ${e.message}`;
        erreur.hidden = false;
        bouton.disabled = false;
      } finally { enCours = false; }
    };
    const abandonner = async () => {
      if (enCours) return;
      if (!modifie()) return fermer(false);
      const ok = await confirmer({
        titre: "Fermer sans enregistrer ?",
        texte: "Ce que tu as changé depuis l'ouverture de l'éditeur sera perdu.",
        bouton: "Fermer sans enregistrer", danger: true,
      });
      if (ok) fermer(false);
      else if (saisie.hidden) d.querySelector('[data-mode="apercu"]').focus();
      else zone.focus();
    };

    zone.addEventListener("input", () => {
      ajuster(); actualiser();
      minuterie ??= setTimeout(garderLocal, INTERVALLE_LOCAL);
    });
    const reprise = proposition(lireLocal(localStorage, cle), texte);
    let repriseEnAttente = Boolean(reprise);
    proposerReprise(d, reprise, (repris) => {
      repriseEnAttente = false;
      if (repris === null) return effacerLocal(localStorage, cle);
      zone.value = repris;
      mode("texte"); actualiser();
      ecrireLocal(localStorage, cle, repris, texte);
    });
    d.querySelectorAll("[data-mode]").forEach((b) => b.addEventListener("click", () => mode(b.dataset.mode)));
    d.querySelector('[data-editeur="enregistrer"]').addEventListener("click", sauver);
    d.querySelector('[data-editeur="annuler"]').addEventListener("click", abandonner);
    d.oncancel = (ev) => { ev.preventDefault(); abandonner(); };
    d.onkeydown = (ev) => {
      if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); abandonner(); return; }
      if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "s") { ev.preventDefault(); sauver(); return; }
      if (ev.key === "Tab") garderLeFocus(d, ev);
    };
    window.addEventListener("beforeunload", quitterPage);

    d.showModal();
    scene.scrollTop = 0;
    actualiser();
    mode("texte");
    zone.setSelectionRange(0, 0);
  });
}

/** Bandeau « Reprendre la version non enregistrée du HH:MM ? » si une frappe locale existe. */
function proposerReprise(d, p, choisir) {
  if (!p) return;
  const bandeau = d.querySelector(".editeur-reprise");
  bandeau.querySelector(".editeur-reprise-texte").textContent = `Reprendre la version non enregistrée du ${p.heure} ?`
    + (p.change ? " Le document a changé depuis : elle remplacerait la version actuelle." : "");
  bandeau.hidden = false;
  bandeau.querySelectorAll("[data-reprise]").forEach((b) => b.addEventListener("click", () => {
    bandeau.hidden = true;
    choisir(b.dataset.reprise === "oui" ? p.texte : null);
  }));
}

/** Tab et Maj+Tab tournent dans l'éditeur sans jamais en sortir. */
function garderLeFocus(d, ev) {
  const liste = [...d.querySelectorAll(FOCALISABLES)].filter((el) => !el.hidden && el.offsetParent !== null);
  if (!liste.length) return;
  const premier = liste[0];
  const dernier = liste[liste.length - 1];
  if (ev.shiftKey && document.activeElement === premier) { ev.preventDefault(); dernier.focus(); }
  else if (!ev.shiftKey && document.activeElement === dernier) { ev.preventDefault(); premier.focus(); }
}
