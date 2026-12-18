// Aperçu « page » d'un document : mise en forme légère du markdown et mise en évidence de ce qui a
// été adapté par rapport au CV de base (ajouts, retouches mot à mot, retraits sur demande).
import { h, quantite } from "./format.js";

/** Classe d'une ligne selon sa forme markdown (titre, puce, vide). */
function forme(texte) {
  const t = texte.trim();
  if (!t) return { classe: "l-vide", contenu: "" };
  const titre = t.match(/^(#{1,3})\s+(.*)$/);
  if (titre) return { classe: `l-t${titre[1].length}`, contenu: titre[2] };
  const puce = t.match(/^[-*•]\s+(.*)$/);
  if (puce) return { classe: "l-puce", contenu: puce[1] };
  return { classe: "l-texte", contenu: t };
}

/** Gras markdown simple, après échappement. */
function enrichir(texte) {
  return h(texte).replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>");
}

function ligneSimple(texte, extra = "") {
  const f = forme(texte);
  return `<div class="ligne ${f.classe} ${extra}">${enrichir(f.contenu) || "&nbsp;"}</div>`;
}

function ligneModifiee(segments) {
  const brut = segments.filter((s) => s.genre !== "retrait").map((s) => s.texte).join("");
  const f = forme(brut);
  const html = segments.map((s) => {
    if (s.genre === "ajout") return `<ins>${h(s.texte)}</ins>`;
    if (s.genre === "retrait") return `<del>${h(s.texte)}</del>`;
    return h(s.texte);
  }).join("").replace(/^(#{1,3}|[-*•])\s+/, "");
  return `<div class="ligne ${f.classe} retouche" title="Retouché pour cette offre">${html}</div>`;
}

/** Page HTML d'un document. `diff` (CV adapté) peut être nul. */
export function page(texte, diff, montrerRetraits) {
  if (!diff) return texte.split("\n").map((l) => ligneSimple(l)).join("");
  return diff.lignes.map((l) => {
    const texteLigne = l.segments.map((s) => s.texte).join("");
    if (l.genre === "ajout") return ligneSimple(texteLigne, "ajoutee");
    if (l.genre === "modif") return ligneModifiee(l.segments);
    if (l.genre === "retrait") return montrerRetraits ? ligneSimple(texteLigne, "retiree") : "";
    return ligneSimple(texteLigne);
  }).join("");
}

/** Légende de la comparaison. */
export function legende(diff, base, montrerRetraits) {
  if (!diff) return "";
  const rien = !diff.ajouts && !diff.retouches && !diff.retraits;
  if (rien) return `<p class="legende">Identique au CV de base (version ${base}).</p>`;
  return `
    <div class="legende">
      <span>Par rapport au CV de base (version ${base}) :</span>
      <span class="marque-ajout">${quantite(diff.ajouts, "ligne ajoutée", "lignes ajoutées")}</span>
      <span class="marque-retouche">${quantite(diff.retouches, "retouchée", "retouchées")}</span>
      <button type="button" class="marque-retrait" data-action="retraits" aria-pressed="${montrerRetraits}">${quantite(diff.retraits, "retirée", "retirées")} · ${montrerRetraits ? "masquer" : "montrer"}</button>
    </div>`;
}
