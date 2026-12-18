// Réglages › Sources de collecte (à cocher) et Consommation Bright Data (compteur de Tamis à côté
// du relevé réel du compte). Rien n'est créé chez Bright Data : une clé, une zone, et c'est tout.
import { apiReglages } from "./api.js";
import { dateHeure, h } from "./format.js";
import { icone } from "./icones.js";

const LIEN_COUT_ZONE = "https://docs.brightdata.com/api-reference/account-management-api/Get_the_total_cost_and_bandwidth_stats_for_a_Zone";
const nombre = (n) => Number(n).toLocaleString("fr-FR");

/** Carte « Sources de collecte ». */
export function carteSources(r) {
  const lignes = r.sources.map((s) => `
    <li class="ligne-source">
      <label class="case">
        <input type="checkbox" data-source-cochee="${h(s.code)}" ${s.cochee ? "checked" : ""}>
        <span><strong>${h(s.nom)}</strong><small>${h(s.cout)}</small></span>
      </label>
      ${s.utilisable ? `<span class="statut ok">Prête</span>` : `<span class="statut eteint">Manque : ${h(s.manque)}</span>`}
      ${s.id_jeu ? `<div class="id-jeu"><label for="j-${h(s.code)}">Identifiant du jeu</label>
        <input id="j-${h(s.code)}" data-id-jeu="${h(s.code)}" class="masque" spellcheck="false" value="${h(s.id_jeu)}" placeholder="${h(s.id_par_defaut)}">
        <a href="${h(s.documentation)}" target="_blank" rel="noopener">Catalogue officiel</a></div>` : ""}
    </li>`).join("");
  return `
    <section class="carte-reglage" id="carte-sources">
      <header><span class="pictogramme">${icone("liste")}</span><div><h3>Sources de collecte</h3><p>Cochées = proposées à chaque collecte.</p></div></header>
      <ul class="liste-sources">${lignes}</ul>
      <p class="provenance">Bright Data collecte des offres publiques : aucun de tes comptes LinkedIn ou Indeed n'est utilisé. Une seule clé et une seule zone pour tout. Chaque crédit est pris sur les 5 000 gratuits du mois, sous ton plafond. Les identifiants viennent du catalogue officiel de Bright Data ; ne les change que s'il les modifie.</p>
      <div class="boutons"><button class="bouton" data-action="sources">Enregistrer les sources</button></div>
    </section>`;
}

/** Corps de l'enregistrement des sources. */
export function corpsSources(zone) {
  const actives = [...zone.querySelectorAll("[data-source-cochee]")].filter((c) => c.checked).map((c) => c.dataset.sourceCochee);
  const id = (code) => zone.querySelector(`[data-id-jeu="${code}"]`)?.value ?? "";
  return { actives, linkedin: id("linkedin"), indeed: id("indeed"), glassdoor: id("brightdata") };
}

/** Carte « Consommation Bright Data » (remplie après coup : le relevé réel peut prendre quelques secondes). */
export function carteConsommation() {
  return `
    <section class="carte-reglage" id="carte-conso">
      <header><span class="pictogramme">${icone("signal")}</span><div><h3>Consommation Bright Data</h3><p>Ce mois-ci : ce que Tamis a compté, et ce que dit ton compte.</p></div></header>
      <div id="conso-contenu"><div class="squelette" style="height:140px"></div></div>
    </section>`;
}

const NOMS = { web: "Recherche web", linkedin: "LinkedIn Jobs", indeed: "Indeed", glassdoor: "Glassdoor" };

function reelZone(z) {
  if (z.statut !== "ok") return `<span class="inconnu">${h(z.message || "inconnu")}</span>`;
  const req = z.requetes == null ? "requêtes : inconnu" : `${nombre(z.requetes)} requêtes`;
  const cout = z.cout_usd == null ? "" : ` · ${z.cout_usd.toLocaleString("fr-FR", { style: "currency", currency: "USD" })}`;
  return `${req}${cout} <span class="aide-inline">zone ${h(z.zone)}</span>`;
}

function rendre(c) {
  const g = c.reel.offre_gratuite;
  const lignes = Object.entries(NOMS).map(([code, nom]) => `
    <tr><th scope="row">${nom}</th><td>${nombre(c.tamis_par_source[code] ?? 0)}</td>
      <td>${code === "web" ? reelZone(c.reel.zone) : `<span class="inconnu">non lisible par source</span>`}</td></tr>`).join("");
  const reste = g.statut === "ok"
    ? (g.active === false ? `Offre gratuite inactive sur ce compte` : `<strong>${nombre(g.restantes ?? 0)}</strong> restants sur ${nombre(g.incluses ?? c.offre_publiee)} (${nombre(g.utilisees ?? 0)} utilisés, tous usages)`)
    : `<span class="inconnu">Inconnu : ${h(g.message || "lecture impossible")}</span>`;
  return `
    <table class="conso">
      <thead><tr><th></th><th>Tamis</th><th>Bright Data</th></tr></thead>
      <tbody>${lignes}
        <tr class="total"><th scope="row">Total</th><td>${nombre(c.tamis_utilises)} <span class="aide-inline">/ ${nombre(c.tamis_plafond)} (plafond)</span></td><td>${reste}</td></tr>
      </tbody>
    </table>
    <p class="note-test">Période du ${h(c.du.split("-").reverse().join("/"))} au ${h(c.au_exclu.split("-").reverse().join("/"))} exclu. Relevé ${c.depuis_cache ? "gardé en mémoire" : "lu"} le ${h(dateHeure(c.releve_le))}, relu au plus toutes les 15 minutes. Le relevé par zone (<a href="${LIEN_COUT_ZONE}" target="_blank" rel="noopener">documentation</a>) ne couvre pas les jeux LinkedIn, Indeed et Glassdoor : pour eux, seul le compteur de Tamis et le total du compte font foi.</p>`;
}

/** Lit la consommation et remplit la carte. */
export async function chargerConsommation() {
  const zone = document.getElementById("conso-contenu");
  if (!zone) return;
  try {
    const { consommation } = await apiReglages("/api/reglages/consommation");
    zone.innerHTML = rendre(consommation);
  } catch (e) {
    zone.innerHTML = `<div class="resultat echoue"><strong>${icone("croix")}Consommation indisponible</strong><span>${h(e.message)}</span></div>`;
  }
}
