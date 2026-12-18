// Navigation entre les vues (#tableau, #documents, #reglages) et bandeau d'invitation aux réglages.
import { h } from "./format.js";
import { icone } from "./icones.js";
import { texteBandeau } from "./entete-textes.js";

const VUES = ["tableau", "documents", "reglages"];
const ecouteurs = {};

export function vueCourante() {
  const v = location.hash.replace("#", "");
  return VUES.includes(v) ? v : "tableau";
}

/** Enregistre la fonction qui (re)dessine une vue quand on y arrive. */
export function surVue(nom, fonction) {
  ecouteurs[nom] = fonction;
}

export function afficherVue() {
  const v = vueCourante();
  document.querySelectorAll("[data-vue-contenu]").forEach((m) => { m.hidden = m.dataset.vueContenu !== v; });
  document.querySelectorAll(".nav-lien").forEach((a) => {
    if (a.dataset.vue === v) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  });
  if (ecouteurs[v]) ecouteurs[v]();
}

/** Bandeau doux selon ce qui manque : « démo » seulement si les offres affichées sont celles de la démo. */
export function rendreBandeau(configuration, collecteReelle) {
  const zone = document.getElementById("bandeau-reglages");
  const t = texteBandeau(configuration, collecteReelle);
  document.getElementById("nav-point-reglages").hidden = !t;
  if (!t || sessionStorage.getItem("tamis-bandeau-ferme")) { zone.innerHTML = ""; return; }
  zone.innerHTML = `
    <div class="bandeau-doux" role="note">
      <span class="bulle"><svg class="icone" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l2.6 5.6 6.1.7-4.5 4.2 1.2 6L12 16.6 6.6 19.5l1.2-6L3.3 9.3l6.1-.7z"/></svg></span>
      <p class="texte">
        <strong>${h(t.titre)}</strong>
        <span>${h(t.texte)}</span>
      </p>
      <a class="bouton principal petit" href="#reglages">Ouvrir les réglages</a>
      <button class="fermer-bandeau" type="button" aria-label="Masquer">${icone("croix")}</button>
    </div>`;
  zone.querySelector(".fermer-bandeau").addEventListener("click", () => {
    sessionStorage.setItem("tamis-bandeau-ferme", "1");
    zone.innerHTML = "";
  });
}

/** Dialogue de confirmation ; renvoie true si l'utilisateur confirme. */
export function confirmer({ titre, texte, alerte = "", bouton = "Confirmer", danger = false }) {
  const d = document.getElementById("confirmation");
  d.innerHTML = `
    <form method="dialog">
      <div class="corps"><h3>${h(titre)}</h3><p>${h(texte)}</p>${alerte ? `<p class="alerte-gmail">${h(alerte)}</p>` : ""}</div>
      <div class="pied">
        <button class="bouton" value="non">Annuler</button>
        <button class="bouton ${danger ? "danger" : "principal"}" value="oui">${h(bouton)}</button>
      </div>
    </form>`;
  return new Promise((resoudre) => {
    d.addEventListener("close", () => resoudre(d.returnValue === "oui"), { once: true });
    d.showModal();
  });
}
