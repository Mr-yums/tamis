// Relief Markdown du mode Texte : titres, gras et puces colorés sous la zone de saisie transparente.
// Seules les couleurs changent (jamais la graisse ni la taille) : chaque caractère garde exactement sa
// place, le curseur de la zone de saisie tombe donc juste. Fonction pure.
import { h } from "./format.js";

function gras(html) {
  return html.replace(/\*\*(.+?)\*\*/g, '<span class="r-marque">**</span><span class="r-gras">$1</span><span class="r-marque">**</span>');
}

function ligne(texte) {
  const titre = texte.match(/^(#{1,3})(\s.*)?$/);
  if (titre) return `<span class="r-titre r-t${titre[1].length}"><span class="r-marque">${titre[1]}</span>${gras(h(titre[2] || ""))}</span>`;
  const puce = texte.match(/^(\s*)([-*•])(\s.*)$/);
  if (puce) return `${puce[1]}<span class="r-puce">${h(puce[2])}</span>${gras(h(puce[3]))}`;
  return gras(h(texte));
}

/** HTML du relief ; une espace finale garde la hauteur d'une dernière ligne vide. */
export function relief(texte) {
  return `${texte.split("\n").map(ligne).join("\n")} `;
}
