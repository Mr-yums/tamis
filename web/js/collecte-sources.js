// Panneau « Nouvelle collecte » : choix des sources (plusieurs sources réelles, ou la démo seule),
// du mode (emploi / freelance), et ce que la collecte consommera, source par source.
import { dollars, h } from "./format.js";

const nombre = (n) => Number(n ?? 0).toLocaleString("fr-FR");

/** Sources cochables : les sources réelles des Réglages, puis la démo (exclusive). */
export function blocSources(options, choisies) {
  const carte = (code, actif, titre, texte) => `
    <button type="button" role="checkbox" class="source ${choisies.includes(code) ? "choisie" : ""}" data-source="${code}" ${actif ? "" : "disabled"} aria-checked="${choisies.includes(code)}">
      <strong>${h(titre)}</strong><span>${texte}</span>
    </button>`;
  const reelles = options.sources.map((s) => carte(
    s.code,
    s.utilisable,
    s.nom,
    s.utilisable ? h(s.cout) : `Manque : ${h(s.manque)} (Réglages)`,
  )).join("");
  return `
    <div class="sources" role="group" aria-label="Sources">${reelles}
      ${carte("demo", true, "Démo", "20 vraies offres déjà collectées, filtrées sur ta machine · gratuit")}
    </div>
    <p class="aide">Plusieurs sources se lancent l'une après l'autre. Les sources cochées par défaut se règlent dans Réglages › Sources de collecte.</p>`;
}

/** Bascule une source : la démo ne se combine pas avec une source réelle. */
export function basculer(choisies, code) {
  if (code === "demo") return ["demo"];
  const sans = choisies.filter((c) => c !== "demo" && c !== code);
  return choisies.includes(code) ? (sans.length ? sans : ["demo"]) : [...sans, code];
}

/** Emploi ou freelance, pour cette collecte. */
export function blocMode(mode, modes) {
  return `<div class="choix-ligne" role="radiogroup" aria-label="Mode">${modes.map((m) => `
    <button type="button" role="radio" class="puce-choix ${mode === m.code ? "active" : ""}" data-mode="${m.code}" aria-checked="${mode === m.code}">${h(m.libelle)}</button>`).join("")}</div>
    <p class="aide">${mode === "freelance" ? "Missions : « freelance » est ajouté aux mots-clés, et la recherche web vise aussi les plateformes de missions." : "Offres d'emploi."} Par défaut, le mode choisi dans ton profil.</p>`;
}

/** Ce que la collecte consommera, et la confirmation si elle peut dépasser les crédits gratuits. */
export function blocCout(estimation, confirmation, options) {
  if (!estimation) return `<div class="cout"><span class="squelette" style="height:18px;width:60%"></span></div>`;
  const payant = estimation.payante;
  const detail = (estimation.detail || []).filter((d) => d.credits_max != null);
  const lignes = detail.length > 1 || (detail.length === 1 && detail[0].source !== "web")
    ? `<ul class="detail-cout">${detail.map((d) => `<li><span>${h(d.nom)}</span><span>jusqu'à ${nombre(d.credits_max)} · ${h(d.detail)}</span></li>`).join("")}</ul>` : "";
  const raison = estimation.a_confirmer || (payant ? `Tamis va demander ~${estimation.nombre} offres à Bright Data, pour environ ${dollars(estimation.cout_estime_usd)} (estimation).` : "");
  return `
    <div class="cout ${payant ? "payant" : "gratuit"}">
      <div><span class="etiquette-estimation">${payant ? "estimation" : estimation.credits_max ? "crédits gratuits" : "gratuit"}</span></div>
      <p class="phrase">${payant ? `~${estimation.nombre} offres ≈ ${dollars(estimation.cout_estime_usd)}` : h(estimation.phrase)}</p>
      ${lignes}
      ${payant ? `<p class="aide">Estimation à ${dollars(options.tarif_pour_mille_usd)} les 1 000 offres.</p>` : ""}
      ${estimation.a_confirmer && !confirmation ? `<p class="aide alerte-cout">${h(estimation.a_confirmer)}. Tamis te demandera de confirmer.</p>` : ""}
    </div>
    ${confirmation ? `
      <div class="confirmer-cout" role="alertdialog" aria-label="Confirmer la dépense">
        <p><strong>Confirmer ?</strong> ${h(raison.charAt(0).toUpperCase() + raison.slice(1))}.</p>
        <div class="boutons">
          <button class="bouton principal" type="button" data-action="confirmer">Oui, lancer</button>
          <button class="bouton" type="button" data-action="annuler">Annuler</button>
        </div>
      </div>` : ""}`;
}

/** La collecte exige-t-elle une confirmation explicite ? */
export function aConfirmer(estimation) {
  return Boolean(estimation && (estimation.payante || estimation.a_confirmer));
}
