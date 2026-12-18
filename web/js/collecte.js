// Panneau « Nouvelle collecte » : l'utilisateur choisit quoi collecter, voit le coût estimé AVANT,
// confirme explicitement tout appel payant, enregistre et relance ses recherches.
import { api } from "./api.js";
import { dateHeure, dollars, h, quantite, toast } from "./format.js";
import { icone } from "./icones.js";
import { confirmer } from "./vues.js";
import { aConfirmer, basculer, blocCout, blocMode, blocSources } from "./collecte-sources.js";

const tiroir = () => document.getElementById("collecte");
const PALIERS = [10, 25, 50, 100, 250, 500, 1000];
let options = null;
let rafraichirTout = async () => {};
let form = { mots_cles: "", lieu: "", pays: "FR", nombre: 25, contrats: [], sources: ["demo"], mode: "emploi" };
let estimation = null;
let confirmation = false;
let bilan = null;
let enCours = false;

function paliers() {
  const p = PALIERS.filter((v) => v <= options.plafond_offres);
  if (!p.includes(options.plafond_offres)) p.push(options.plafond_offres);
  return p;
}

function recherche() {
  return { mots_cles: form.mots_cles, lieu: form.lieu, pays: form.pays, nombre: form.nombre, contrats: form.contrats, mode: form.mode };
}

function blocRecherches(recherches) {
  if (!recherches.length) return `<p class="aide">Aucune recherche enregistrée. Remplis le formulaire puis « Enregistrer cette recherche ».</p>`;
  return `<ul class="recherches">${recherches.map((r) => `
    <li>
      <button type="button" class="charger" data-charger="${h(r.id)}" title="Remplir le formulaire">
        <strong>${h(r.nom)}</strong><span>${h(r.recherche.mots_cles)}${r.recherche.lieu ? ` · ${h(r.recherche.lieu)}` : ""}${r.recherche.mode === "freelance" ? " · freelance" : ""} · ${r.recherche.nombre} offres${r.lancee_le ? ` · lancée le ${h(dateHeure(r.lancee_le))}` : ""}</span>
      </button>
      <button type="button" class="bouton petit" data-relancer="${h(r.id)}">Relancer</button>
      <button type="button" class="retirer" data-supprimer="${h(r.id)}" aria-label="Supprimer ${h(r.nom)}">${icone("croix")}</button>
    </li>`).join("")}</ul>`;
}

function blocHistorique(collectes) {
  if (!collectes.length) return `<p class="aide">Aucune collecte pour l'instant.</p>`;
  return `<table class="historique"><thead><tr><th>Quand</th><th>Critères</th><th>Retenues</th><th>Nouvelles</th><th>Crédits</th></tr></thead><tbody>
    ${collectes.slice(0, 12).map((c) => `
      <tr class="${c.reussie ? "" : "echec"}">
        <td>${h(dateHeure(c.date))}</td>
        <td><span class="resume">${h(c.resume || "toutes les offres de la démo")}</span><span class="source-ligne">${h(c.source)}${c.lancee_par ? ` · lancée par ${h(c.lancee_par)}` : ""}</span></td>
        <td>${c.reussie ? c.trouvees : "échec"}</td>
        <td>${c.nouvelles}</td>
        <td>${c.payante ? `${dollars(c.cout_estime_usd)} <span class="etiquette-estimation">est.</span>` : c.credits ? quantite(c.credits, "crédit", "crédits") : "gratuit"}</td>
      </tr>`).join("")}
  </tbody></table>`;
}

function formulaire() {
  const p = paliers();
  const index = Math.max(0, p.findIndex((v) => v >= form.nombre));
  const contrats = options.contrats.map((c) => `
    <button type="button" class="puce-choix ${form.contrats.includes(c.code) ? "active" : ""}" data-contrat="${h(c.code)}" aria-pressed="${form.contrats.includes(c.code)}">${h(c.libelle)}</button>`).join("");
  return `
    <section class="bloc">
      <h3>Recherche</h3>
      <div class="champ"><label for="k-mots">Poste ou mots-clés</label><input id="k-mots" value="${h(form.mots_cles)}" placeholder="Ex. data engineer, développeur python"></div>
      <div class="deux-champs">
        <div class="champ"><label for="k-lieu">Lieu</label><input id="k-lieu" value="${h(form.lieu)}" placeholder="Ex. Lyon"><p class="aide">La ville saisie, sans rayon autour. Lieu vide : tout le pays.</p></div>
        <div class="champ"><label for="k-pays">Pays</label><select id="k-pays">${["FR", "BE", "CH", "LU", "CA"].map((c) => `<option ${c === form.pays ? "selected" : ""}>${c}</option>`).join("")}</select></div>
      </div>
      <div class="champ"><label for="k-nombre">Nombre d'offres visé · <strong id="k-nombre-valeur">${p[index]}</strong></label>
        <input id="k-nombre" type="range" min="0" max="${p.length - 1}" step="1" value="${index}">
        <div class="graduations">${p.map((v) => `<span>${v}</span>`).join("")}</div>
        <p class="aide">Plafond actuel : ${options.plafond_offres} (réglable dans Réglages).</p>
      </div>
    </section>
    <section class="bloc">
      <h3>Filtres</h3>
      <div class="champ"><label>Fraîcheur des offres</label>
        <div class="choix-ligne">${["24 h", "7 jours", "30 jours"].map((f) => `<button type="button" class="puce-choix" disabled>${f}</button>`).join("")}</div>
        <p class="aide">Indisponible : ${h(options.filtres.indisponibles.fraicheur)}.</p>
      </div>
      <div class="champ"><label>Type de contrat</label><div class="choix-ligne">${contrats}</div>
        <p class="aide"><span class="badge doute">après coup</span> Filtré sur le texte de chaque offre reçue : une offre qui ne dit rien de son contrat est gardée.</p>
      </div>
    </section>
    <section class="bloc"><h3>Emploi ou freelance</h3><div id="k-mode">${blocMode(form.mode, options.modes)}</div></section>
    <section class="bloc"><h3>Sources</h3>${blocSources(options, form.sources)}</section>
    <section class="bloc" id="k-cout">${blocCout(estimation, confirmation, options)}</section>
    <div class="lancer">
      <button class="bouton principal grand-bouton" type="button" data-action="lancer">Lancer la collecte</button>
      <div class="enregistrer"><input id="k-nom" placeholder="Nom (ex. Data Lyon)" aria-label="Nom de la recherche"><button class="bouton" type="button" data-action="enregistrer">Enregistrer cette recherche</button></div>
    </div>`;
}

async function estimer() {
  try {
    estimation = (await api("/api/collecte/estimation", { methode: "POST", corps: { recherche: recherche(), sources: form.sources } })).estimation;
  } catch (e) { estimation = { payante: false, phrase: e.message, cout_estime_usd: 0 }; }
  const zone = document.getElementById("k-cout");
  if (zone) { zone.innerHTML = blocCout(estimation, confirmation, options); brancherCout(zone); }
}

/** Affiche la confirmation si la collecte l'exige, sinon lance. */
async function demanderPuisLancer(zone) {
  await estimer();
  if (!aConfirmer(estimation)) { lancer(false); return; }
  confirmation = true;
  const c = zone.querySelector("#k-cout");
  c.innerHTML = blocCout(estimation, confirmation, options);
  brancherCout(c);
  c.scrollIntoView({ block: "center", behavior: "smooth" });
}

async function lancer(confirme) {
  // Tout le panneau est figé pendant la collecte : un double clic ne lance jamais deux collectes.
  if (enCours) return;
  enCours = true;
  document.querySelectorAll("#collecte button").forEach((b) => { b.disabled = true; });
  const bouton = document.querySelector("#collecte [data-action='confirmer'], #collecte [data-action='lancer']");
  if (bouton) bouton.textContent = "Collecte en cours…";
  try {
    const { rapport: r } = await api("/api/collecte", {
      methode: "POST",
      corps: { recherche: recherche(), sources: form.sources, confirmer_cout: confirme, recherche_id: form.recherche_id },
    });
    bilan = r;
    toast(`${r.bilan}${r.payante ? ` · coût estimé ${dollars(r.cout_estime_usd)}` : ""}`, "succes");
  } catch (e) {
    toast(e.message, "erreur");
  }
  enCours = false;
  confirmation = false;
  await rafraichirTout();
  await ouvrirCollecte(rafraichirTout, true);
}

function brancherCout(zone) {
  zone.querySelector("[data-action='confirmer']")?.addEventListener("click", () => lancer(true));
  zone.querySelector("[data-action='annuler']")?.addEventListener("click", () => { confirmation = false; zone.innerHTML = blocCout(estimation, confirmation, options); brancherCout(zone); });
}

function brancher(zone, recherches) {
  const p = paliers();
  const relire = () => {
    form.mots_cles = zone.querySelector("#k-mots").value;
    form.lieu = zone.querySelector("#k-lieu").value;
    form.pays = zone.querySelector("#k-pays").value;
    form.nombre = p[Number(zone.querySelector("#k-nombre").value)];
    form.recherche_id = undefined;
    zone.querySelector("#k-nombre-valeur").textContent = form.nombre;
    confirmation = false;
  };
  let minuterie;
  zone.querySelectorAll("#k-mots, #k-lieu, #k-pays, #k-nombre").forEach((c) => c.addEventListener("input", () => {
    relire();
    clearTimeout(minuterie);
    minuterie = setTimeout(estimer, 250);
  }));
  zone.querySelectorAll("[data-contrat]").forEach((b) => b.addEventListener("click", () => {
    const c = b.dataset.contrat;
    form.contrats = form.contrats.includes(c) ? form.contrats.filter((x) => x !== c) : [...form.contrats, c];
    b.classList.toggle("active");
    b.setAttribute("aria-pressed", form.contrats.includes(c));
  }));
  zone.querySelectorAll("[data-source]").forEach((b) => b.addEventListener("click", () => {
    form.sources = basculer(form.sources, b.dataset.source);
    zone.querySelectorAll("[data-source]").forEach((x) => { const oui = form.sources.includes(x.dataset.source); x.classList.toggle("choisie", oui); x.setAttribute("aria-checked", oui); });
    confirmation = false;
    estimer();
  }));
  const brancherModes = () => zone.querySelectorAll("[data-mode]").forEach((b) => b.addEventListener("click", () => {
    form.mode = b.dataset.mode;
    form.recherche_id = undefined;
    zone.querySelector("#k-mode").innerHTML = blocMode(form.mode, options.modes);
    brancherModes();
    confirmation = false;
    estimer();
  }));
  brancherModes();
  zone.querySelector("[data-action='lancer']").addEventListener("click", async () => {
    relire();
    if (!form.mots_cles.trim()) { toast("Renseigne un poste ou des mots-clés avant de collecter.", "erreur"); return; }
    await demanderPuisLancer(zone);
  });
  zone.querySelector("[data-action='enregistrer']").addEventListener("click", async () => {
    relire();
    try {
      const { recherche: r } = await api("/api/recherches", { methode: "POST", corps: { nom: zone.querySelector("#k-nom").value, recherche: recherche() } });
      toast(`Recherche « ${r.nom} » enregistrée.`, "succes");
      ouvrirCollecte(rafraichirTout, true);
    } catch (e) { toast(e.message, "erreur"); }
  });
  const trouver = (id) => recherches.find((r) => r.id === id);
  const charger = (r) => { form = { ...form, mode: "emploi", ...r.recherche, recherche_id: r.id }; };
  zone.querySelectorAll("[data-charger]").forEach((b) => b.addEventListener("click", () => { charger(trouver(b.dataset.charger)); ouvrirCollecte(rafraichirTout, true); }));
  zone.querySelectorAll("[data-relancer]").forEach((b) => b.addEventListener("click", async () => {
    charger(trouver(b.dataset.relancer));
    await ouvrirCollecte(rafraichirTout, true);
    await demanderPuisLancer(document.getElementById("collecte-contenu"));
  }));
  zone.querySelectorAll("[data-supprimer]").forEach((b) => b.addEventListener("click", async () => {
    const r = trouver(b.dataset.supprimer);
    if (!(await confirmer({ titre: `Supprimer « ${r.nom} » ?`, texte: "La recherche enregistrée disparaît ; les offres déjà collectées restent.", bouton: "Supprimer", danger: true }))) return;
    try { await api(`/api/recherches/${encodeURIComponent(r.id)}`, { methode: "DELETE" }); ouvrirCollecte(rafraichirTout, true); } catch (e) { toast(e.message, "erreur"); }
  }));
  zone.querySelector("[data-fermer]").addEventListener("click", fermerCollecte);
}

/** Ouvre (ou redessine) le panneau. */
export async function ouvrirCollecte(rafraichir, garder = false) {
  rafraichirTout = rafraichir;
  let recherches; let collectes;
  try {
    [options, { recherches }, { collectes }] = await Promise.all([api("/api/collecte/options"), api("/api/recherches"), api("/api/collectes")]);
  } catch (e) { toast(e.message, "erreur"); return; }
  // Par défaut : les sources cochées dans Réglages et utilisables, sinon la démo ; le mode du profil.
  const utilisables = options.sources.filter((s) => s.utilisable).map((s) => s.code);
  if (!garder) {
    form.sources = options.sources.filter((s) => s.cochee && s.utilisable).map((s) => s.code);
    form.mode = options.mode || "emploi";
    confirmation = false; bilan = null;
  }
  form.sources = form.sources.filter((c) => c === "demo" || utilisables.includes(c));
  if (!form.sources.length) form.sources = ["demo"];
  form.nombre = Math.min(form.nombre, options.plafond_offres);
  const zone = document.getElementById("collecte-contenu");
  zone.innerHTML = `
    <div class="detail-tete">
      <div class="haut">
        <div><h2 id="collecte-titre">Nouvelle collecte</h2><p class="ou">Choisis ce que tu veux collecter. Ce que la collecte consomme s'affiche avant de lancer.</p></div>
        <button class="bouton rond fermer" type="button" data-fermer aria-label="Fermer">${icone("croix")}</button>
      </div>
    </div>
    <div class="detail-corps collecte-corps">
      ${options.en_cours && !enCours ? `<div class="resultat echoue" role="status"><strong>Une collecte est déjà en cours.</strong><span>Lancée ailleurs (autre onglet, agent) ou avant un rechargement de la page : attends sa fin, le tableau se mettra à jour.</span></div>` : ""}
      ${bilan ? `<div class="resultat ${bilan.trouvees ? "reussi" : "echoue"}"><strong>${h(bilan.bilan)}</strong><span>${h(bilan.resume)} · ${h(bilan.source)}${bilan.hors_recherche ? ` · ${quantite(bilan.hors_recherche, "offre hors recherche", "offres hors recherche")}` : ""}${bilan.ecartees_apres_coup ? ` · ${quantite(bilan.ecartees_apres_coup, "offre écartée après coup", "offres écartées après coup")} (contrat)` : ""}${bilan.credits ? ` · ${quantite(bilan.credits, "crédit gratuit utilisé", "crédits gratuits utilisés")}` : ""}</span></div>` : ""}
      <section class="bloc"><h3>Recherches enregistrées</h3>${blocRecherches(recherches)}</section>
      ${formulaire()}
      <section class="bloc"><h3>Historique des collectes</h3>${blocHistorique(collectes)}</section>
    </div>`;
  brancher(zone, recherches);
  if (options.en_cours) zone.querySelectorAll("[data-action='lancer'], [data-relancer]").forEach((b) => { b.disabled = true; });
  tiroir().setAttribute("aria-hidden", "false");
  if (confirmation) { const c = zone.querySelector("#k-cout"); c.innerHTML = blocCout(estimation, confirmation, options); brancherCout(c); }
  estimer();
}

export function fermerCollecte() {
  tiroir().setAttribute("aria-hidden", "true");
}
