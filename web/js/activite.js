// Journal d'activité : qui a fait quoi, quand. Les phrases viennent toutes formulées du serveur
// (sujet d'un côté, reste de la phrase de l'autre) : ici, on n'assemble aucun texte.
import { h, heure } from "./format.js";
import { icone, pastilleActeur } from "./icones.js";

/** Sujet de secours pour les lignes enregistrées avant la formulation (sans champ « sujet »). */
function sujetDeSecours(acteur) {
  if (acteur.type === "agent") return acteur.nom ? `L'agent ${acteur.nom}` : "L'agent IA";
  if (acteur.type === "humain") return "Tu";
  return "Tamis";
}

export function rendreJournal(journal) {
  const liste = document.getElementById("journal");
  if (!journal.length) {
    liste.innerHTML = `<li class="vide"><span class="avatar">${icone("horloge")}</span><span class="quoi">Rien pour l'instant.</span><span></span></li>`;
    return;
  }
  liste.innerHTML = journal
    .map((e) => {
      const sujet = e.sujet || sujetDeSecours(e.acteur);
      return `
      <li>
        ${pastilleActeur(h(e.acteur.type))}
        <span class="quoi"><span class="qui">${h(sujet)}</span> ${h(e.action)}</span>
        <time datetime="${h(e.date)}">${h(heure(e.date))}</time>
      </li>`;
    })
    .join("");
}
