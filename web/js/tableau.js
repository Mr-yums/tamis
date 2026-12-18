// Le tableau : colonnes, cartes, glisser-déposer.
import { aujourdhui, CLASSES, classeMatch, h, quantite, SYMBOLES, texteRaison, VERDICTS } from "./format.js";
import { icone } from "./icones.js";

export const COLONNES = [
  { code: "a_lire", titre: "À lire", aide: "Nouvelles offres, à trier." },
  { code: "gardees", titre: "Gardées", aide: "Ça colle : preuves à l'appui." },
  { code: "brouillon_pret", titre: "Brouillon prêt", aide: "CV adapté + lettre à relire." },
  { code: "envoyee", titre: "Envoyée (par toi)", aide: "C'est toi qui envoies." },
  { code: "ecartees", titre: "Écartées", aide: "Hors cible ou exigence manquante." },
];

let ecarteesOuvertes = false;

/** % de match : jamais sans les exigences qui le fondent (rendues juste en dessous). */
function pastilleMatch(s, ecartee) {
  if (!s) return "";
  if (s.pourcentage == null) return `<span class="match" title="Toutes les exigences sont à vérifier">% à venir</span>`;
  const plafond = s.plafond != null ? ` ; plafonné à ${s.plafond} % : manque ${s.coeur_manquant.join(", ")}` : "";
  const titre = `Calculé sur ${s.tranchees} exigences tranchées par l'IA (cœur du métier 60 %, obligatoires comptées double)${plafond}`;
  // Une offre écartée garde son % en gris : jamais une couleur qui ressemble à « à moitié bon ».
  return `<span class="match ${ecartee ? "neutre" : classeMatch(s.pourcentage)}" title="${h(titre)}">${s.pourcentage}&nbsp;%</span>`;
}

function raisons(s) {
  if (!s?.raisons?.length) return "";
  const lignes = s.raisons.slice(0, 2).map((r) =>
    `<li><span class="${CLASSES[r.statut]}">${icone(SYMBOLES[r.statut])}</span>${h(texteRaison(r))}</li>`);
  return `<ul class="raisons">${lignes.join("")}</ul>`;
}

function badges(o) {
  if (illisible(o)) return `<span class="badge manque" title="Le texte lu n'est pas l'annonce : ouvre le lien pour la lire">${icone("alerte")}Illisible</span>`;
  if (o.verdict) {
    const b = o.bilan;
    const s = o.score;
    const partiels = s ? s.partielles : 0;
    return `
      ${pastilleMatch(s, o.colonne === "ecartees" || o.verdict === "ecartee")}
      <span class="verdict ${h(o.verdict)}">${h(VERDICTS[o.verdict])}</span>
      <span class="badge ok" title="Exigences remplies">${icone("coche")}${b.ok}</span>
      ${partiels ? `<span class="badge partiel" title="Exigences remplies en partie">${icone("moitie")}${partiels}</span>` : ""}
      <span class="badge manque" title="Exigences manquantes">${icone("croix")}${b.manque}</span>
      <span class="badge doute" title="Points à vérifier, comptés à part du %">${icone("question")}${b.a_verifier}</span>`;
  }
  if (!o.prefiltre.passe) return `<span class="badge neutre">Pré-filtre</span>`;
  if (!o.regles.total) return `<span class="badge neutre" title="Extraction par règles, sans IA">aucune exigence repérée</span>`;
  if (o.regles.sans_cv === o.regles.total) {
    return `<span class="badge neutre" title="Extraction par règles, sans IA : importe ton CV pour comparer">${quantite(o.regles.total, "exigence", "exigences")} · sans CV</span>`;
  }
  return `<span class="badge neutre" title="Extraction par règles, sans IA : pas de % sans l'appréciation de l'IA">${o.regles.ok}/${o.regles.total} dans le CV</span>
          <span class="etiquette-regles">règles, sans IA</span>`;
}

/** Page web lue sans l'annonce (connexion, menus) : ce n'est pas une offre à trier. */
const illisible = (o) => o.prefiltre.raisons.some((r) => r.startsWith("Page illisible"));

function carte(o) {
  const nouvelle = o.colonne === "a_lire" && o.premiere_vue === aujourdhui() && !o.verdict;
  const raison = (!o.verdict || illisible(o)) && !o.prefiltre.passe ? `<p class="raison">${h(o.prefiltre.raisons.join(" · "))}</p>` : "";
  const besoin = o.besoin ? `<p class="besoin">${h(o.besoin)}</p>` : "";
  const brouillon = o.a_brouillon ? `<span class="badge accent" title="Brouillon prêt">${icone("enveloppe")}brouillon</span>` : "";
  return `
    <article class="carte" draggable="true" data-id="${h(o.id)}" data-verdict="${h(o.verdict || "")}" tabindex="0">
      ${nouvelle ? `<span class="nouvelle">Nouveau</span>` : ""}
      <h3>${h(o.titre)}</h3>
      <p class="ou">${[o.entreprise, o.lieu].filter(Boolean).map(h).join(" · ") || "Entreprise non indiquée"}${o.salaire ? ` · ${h(o.salaire.replace(" (estimation employeur)", ""))}` : ""}</p>
      ${besoin}
      <div class="ligne-badges">${badges(o)} ${brouillon}</div>
      ${o.verdict && !illisible(o) ? raisons(o.score) : ""}
      ${raison}
    </article>`;
}

function colonne(def, offres) {
  const liste = offres.filter((o) => o.colonne === def.code);
  const repliee = def.code === "ecartees" && !ecarteesOuvertes;
  const bascule = def.code === "ecartees"
    ? `<button class="bouton petit fantome bascule-ecartees" type="button" data-bascule>${repliee ? "Afficher" : "Replier"}</button>`
    : "";
  return `
    <div class="colonne ${repliee ? "repliee" : ""}" data-colonne="${def.code}">
      <div class="colonne-tete"><h2>${h(def.titre)}</h2><span class="nombre">${liste.length}</span></div>
      <p class="colonne-aide">${h(def.aide)}</p>
      <div class="cartes">${liste.map(carte).join("") || `<p class="liste-vide">Rien ici pour l'instant</p>`}</div>
      ${bascule}
    </div>`;
}

export function rendreTableau(offres, { ouvrir, deplacer, rerendre }) {
  const zone = document.getElementById("tableau");
  zone.classList.toggle("ecartees-ouvertes", ecarteesOuvertes);
  zone.innerHTML = COLONNES.map((c) => colonne(c, offres)).join("");

  zone.querySelectorAll(".carte").forEach((el) => {
    el.addEventListener("click", () => ouvrir(el.dataset.id));
    el.addEventListener("keydown", (e) => { if (e.key === "Enter") ouvrir(el.dataset.id); });
    el.addEventListener("dragstart", (e) => {
      e.dataTransfer.setData("text/plain", el.dataset.id);
      el.classList.add("glisse");
    });
    el.addEventListener("dragend", () => el.classList.remove("glisse"));
  });
  zone.querySelectorAll(".colonne").forEach((col) => {
    col.addEventListener("dragover", (e) => { e.preventDefault(); col.classList.add("survol"); });
    col.addEventListener("dragleave", () => col.classList.remove("survol"));
    col.addEventListener("drop", (e) => {
      e.preventDefault();
      col.classList.remove("survol");
      const id = e.dataTransfer.getData("text/plain");
      if (id) deplacer(id, col.dataset.colonne);
    });
  });
  zone.querySelector("[data-bascule]")?.addEventListener("click", () => {
    ecarteesOuvertes = !ecarteesOuvertes;
    rerendre();
  });
}
