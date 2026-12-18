// Tiroir de détail d'une offre : profil recherché face au profil du
// candidat, exigence par exigence, avec les deux citations.
import { api } from "./api.js";
import { CLASSES, classeMatch, dateCourte, dateHeure, h, lienWeb, quantite, SYMBOLES, toast, VERDICTS } from "./format.js";
import { icone } from "./icones.js";
import { rendreBrouillon } from "./brouillon.js";

const LIBELLES_STATUT = { ok: "Rempli : prouvé par le CV", partiel: "Rempli en partie", manque: "Manque dans le CV", a_verifier: "À vérifier" };
const NATURES = { experience: "années", diplome: "diplôme", langue: "langue", modalite: "modalité" };
const tiroir = () => document.getElementById("detail");
let courant = { id: null, onglet: "face" };

/** Citation de l'offre, le mot qui porte l'exigence mis en évidence. */
function citationOffre(e) {
  const texte = h(e.citation_offre);
  const terme = e.terme ? h(e.terme) : "";
  const i = terme ? texte.indexOf(terme) : -1;
  if (i < 0) return texte;
  return `${texte.slice(0, i)}<mark>${terme}</mark>${texte.slice(i + terme.length)}`;
}

function ligneExigence(e) {
  const note = e.note ? `<p class="note">${h(e.note)}</p>` : "";
  const offre = e.citation_offre
    ? `<p class="citation">« ${citationOffre(e)} »</p>`
    : `<p class="citation vide">Aucune citation retrouvée dans l'offre</p>`;
  const etiquettes = [
    e.central ? `<span class="centrale-etiquette">central</span>` : "",
    e.obligatoire === false ? `<span class="etiquette-souhaitee">souhaité</span>` : "",
    NATURES[e.nature] ? `<span class="etiquette-nature">${NATURES[e.nature]}</span>` : "",
  ].join("");
  const libelle = `<div class="libelle">${h(e.libelle)}${etiquettes}</div>`;
  const options = e.alternatives?.length
    ? `<p class="options">Au choix, une seule suffit : ${e.alternatives.map(h).join(", ")}</p>`
    : "";
  if (e.statut === "sans_cv") return `<div class="exigence sans-cv"><div>${libelle}${offre}</div>${note}</div>`;
  const cv = e.citation_cv
    ? `<p class="citation">« ${h(e.citation_cv)} »</p>`
    : `<p class="citation vide">Rien de tel dans le CV</p>`;
  return `
    <div class="exigence ${e.central ? "centrale" : ""}">
      <div>${libelle}${offre}${options}</div>
      <div class="symbole"><span class="badge ${CLASSES[e.statut]}" title="${h(LIBELLES_STATUT[e.statut] || e.statut)}">${icone(SYMBOLES[e.statut])}</span></div>
      <div><div class="libelle">&nbsp;</div>${cv}</div>
      ${note}
    </div>`;
}

/** Raison lisible du verdict, recalculée comme la porte de Tamis. */
function raison(a) {
  const centrales = a.exigences.filter((e) => e.central);
  const noms = (statut) => centrales.filter((e) => e.statut === statut).map((e) => e.libelle).join(", ");
  if (a.verdict === "ecartee") return `exigence centrale manquante : ${noms("manque")}.`;
  if (a.verdict === "gardee") return `les ${centrales.length} exigences centrales sont prouvées par le CV.`;
  if (a.doute) return a.doute;
  if (!centrales.length) return "aucune exigence centrale désignée.";
  const doutes = [noms("a_verifier"), noms("partiel")].filter(Boolean).join(", ");
  return `à confirmer : ${doutes}.`;
}

/** Bloc du % de match : le chiffre, la règle de calcul et ce qui reste à vérifier. */
function blocMatch(a, score) {
  if (!a) return "";
  if (!score) return `<div class="bloc-match"><p>Pas de % : importe ton CV pour que l'IA compare.</p></div>`;
  const doute = score.a_verifier
    ? ` ${quantite(score.a_verifier, "point à vérifier", "points à vérifier", false)}, compté${score.a_verifier > 1 ? "s" : ""} à part : entre ${score.bas}&nbsp;% et ${score.haut}&nbsp;% une fois tranché${score.a_verifier > 1 ? "s" : ""}.`
    : "";
  if (score.pourcentage == null) {
    return `<div class="bloc-match"><span class="match">% à venir</span><p>Toutes les exigences sont à vérifier : aucun % sans exigence tranchée.${doute}</p></div>`;
  }
  const plafond = score.plafond != null
    ? `<strong class="plafond">Plafonné à ${score.plafond}&nbsp;% : ${score.coeur_manquant.length > 1 ? "exigences centrales manquantes" : "exigence centrale manquante"} (${h(score.coeur_manquant.join(", "))}).</strong> `
    : "";
  return `<div class="bloc-match">
      <span class="match ${classeMatch(score.pourcentage)}">${score.pourcentage}&nbsp;% de match</span>
      <p>${plafond}Calculé sur ${quantite(score.tranchees, "exigence tranchée", "exigences tranchées")} ci-dessous :
      le cœur du métier (exigences centrales) compte pour 60&nbsp;%, le reste pour 40&nbsp;% ; obligatoire compte double,
      souhaitée simple ; remplie 1, en partie ½, manquante 0.${doute}</p>
    </div>`;
}

function faceAFace(offre, score) {
  const a = offre.appreciation;
  const exigences = a ? a.exigences : offre.extraction;
  const sansCv = !a && exigences.length > 0 && exigences.every((e) => e.statut === "sans_cv");
  const bandeau = sansCv
    ? `<div class="bandeau regles sans-cv">
         <p><b>Importe ton CV pour comparer.</b> En attendant, voici ce que l'offre demande (repéré par règles,
         sans IA) : rien n'est compté comme manquant.</p>
         <button class="bouton petit" type="button" data-ouvrir-profil>Importer mon CV</button>
       </div>`
    : a
    ? `<div class="bandeau ${h(a.verdict)}">
         <span class="grand-verdict">${h(VERDICTS[a.verdict])}</span>
         <p><b>Besoin</b>${h(a.besoin)}</p>
         <p><b>Apport</b>${h(a.apport)}</p>
         <p class="raison-verdict"><b>Pourquoi</b>${h(raison(a))}</p>
       </div>`
    : `<div class="bandeau regles">
         <p><b>Extraction automatique par règles, sans IA.</b> Mots-clés de l'offre retrouvés (ou non) dans le CV.
         Les règles ne concluent jamais à un manque : l'agent n'est pas encore passé sur cette offre.</p>
       </div>`;
  const alertes = a?.alertes?.length
    ? `<div class="alertes"><b>La porte a corrigé ${quantite(a.alertes.length, "point", "points", false)}</b><ul>${a.alertes.map((x) => `<li>${h(x)}</li>`).join("")}</ul></div>`
    : "";
  const auteur = a ? `<p class="colonne-aide" style="margin:14px 0 0">Évaluée par ${h(a.auteur.type === "agent" ? `l'agent ${a.auteur.nom}` : "toi")} le ${h(dateHeure(a.date))} · citations vérifiées par Tamis</p>` : "";
  const corps = exigences.length
    ? `<div class="face-a-face">
         ${sansCv
           ? `<div class="face-entete sans-cv"><span>Ce que demande l'offre</span></div>`
           : `<div class="face-entete"><span>Profil recherché (l'offre)</span><span></span><span>Ton profil (le CV)</span></div>`}
         ${exigences.map(ligneExigence).join("")}
       </div>`
    : `<p class="liste-vide">Aucune exigence reconnue.</p>`;
  return blocMatch(a, score) + bandeau + corps + alertes + auteur;
}

function actions(offre) {
  const boutons = [
    ["gardees", `${icone("coche")}Garder`],
    ["a_lire", `${icone("horloge")}Remettre à lire`],
    ["ecartees", `${icone("croix")}Écarter`],
    ["envoyee", `${icone("envoyer")}J'ai envoyé ma candidature`],
  ].filter(([c]) => c !== offre.colonne);
  return `<div class="actions-detail">${boutons
    .map(([c, t]) => `<button class="bouton petit" type="button" data-vers="${c}">${t}</button>`)
    .join("")}</div>`;
}

function rendre(donnees, rafraichir, etat) {
  const { offre, brouillon } = donnees;
  const b = offre;
  const ong = (code, titre) => `<button class="onglet" role="tab" data-onglet="${code}" aria-selected="${courant.onglet === code}">${titre}</button>`;
  const contenu = document.getElementById("detail-contenu");
  contenu.innerHTML = `
    <div class="detail-tete">
      <div class="haut">
        <div>
          <h2 id="detail-titre">${h(b.titre)}</h2>
          <p class="ou">${[b.entreprise, b.lieu].filter(Boolean).map(h).join(" · ") || "Entreprise non indiquée"}</p>
        </div>
        <button class="bouton rond fermer" type="button" data-fermer aria-label="Fermer">${icone("croix")}</button>
      </div>
      <div class="meta">
        ${b.salaire ? `<span class="puce">${icone("argent")}${h(b.salaire)}</span>` : ""}
        <span class="puce">Vue le ${h(dateCourte(b.premiere_vue))}</span>
        ${lienWeb(b.url) ? `<a class="puce" href="${h(lienWeb(b.url))}" target="_blank" rel="noopener noreferrer">Voir l'offre ↗</a>` : ""}
      </div>
      <div class="onglets" role="tablist">
        ${ong("face", "Profil recherché ↔ ton profil")}${ong("brouillon", "Brouillon")}${ong("texte", "Offre complète")}
      </div>
    </div>
    <div class="detail-corps" id="detail-corps"></div>`;
  const corps = document.getElementById("detail-corps");
  if (courant.onglet === "face") {
    corps.innerHTML = faceAFace(offre, donnees.score) + actions(offre);
  } else if (courant.onglet === "texte") {
    corps.innerHTML = `<div class="texte-offre">${h(b.texte)}</div>`;
  } else {
    rendreBrouillon(corps, offre, brouillon, etat, () => ouvrirDetail(offre.id, rafraichir, etat));
  }
  contenu.querySelectorAll("[data-onglet]").forEach((o) =>
    o.addEventListener("click", () => { courant.onglet = o.dataset.onglet; rendre(donnees, rafraichir, etat); }));
  contenu.querySelector("[data-fermer]").addEventListener("click", fermerDetail);
  corps.querySelector("[data-ouvrir-profil]")?.addEventListener("click", () => {
    fermerDetail();
    document.getElementById("bouton-profil")?.click();
  });
  corps.querySelectorAll("[data-vers]").forEach((btn) =>
    btn.addEventListener("click", async () => {
      try {
        await api(`/api/offres/${encodeURIComponent(offre.id)}/colonne`, { methode: "POST", corps: { colonne: btn.dataset.vers } });
        await rafraichir();
        await ouvrirDetail(offre.id, rafraichir, etat);
      } catch (e) { toast(e.message, "erreur"); }
    }));
}

export async function ouvrirDetail(id, rafraichir, etat, onglet) {
  if (courant.id !== id) courant.onglet = "face";
  if (onglet) courant.onglet = onglet;
  courant.id = id;
  try {
    const donnees = await api(`/api/offres/${encodeURIComponent(id)}`);
    rendre(donnees, rafraichir, etat);
    tiroir().setAttribute("aria-hidden", "false");
  } catch (e) { toast(e.message, "erreur"); }
}

export function fermerDetail() {
  tiroir().setAttribute("aria-hidden", "true");
  courant.id = null;
}

export function detailOuvert() {
  return courant.id;
}
