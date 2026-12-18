// Page « Réglages » : clé Bright Data, compte Gmail, CV, plafonds de collecte. Un secret enregistré
// n'est jamais renvoyé par le serveur : seulement « •••• 4 derniers caractères ».
import { api, apiReglages } from "./api.js";
import { h, toast } from "./format.js";
import { icone } from "./icones.js";
import { ouvrirProfil } from "./profil.js";
import { confirmer } from "./vues.js";
import { carteConsommation, carteSources, chargerConsommation, corpsSources } from "./reglages-sources.js";
import { brancherCopie, carteIa } from "./reglages-ia.js";

const LIEN_CLE_BRIGHTDATA = "https://docs.brightdata.com/api-reference/authentication";
const LIEN_OFFRE_GRATUITE = "https://docs.brightdata.com/general/account/billing-and-pricing/free-tier";
const LIEN_MOTS_DE_PASSE_GOOGLE = "https://myaccount.google.com/apppasswords";
const LIEN_DEUX_ETAPES = "https://myaccount.google.com/signinoptions/twosv";

let rafraichirTout = async () => {};
let remplacer = { brightdata: false, gmail: false };
let resultats = { brightdata: null, gmail: null };
// Ancien plafond en dollars (sources payantes) : conservé tel quel à l'enregistrement.
let agentUsd = 0;
let zoneEnregistree = "";

const ICONES = { brightdata: icone("signal"), gmail: icone("enveloppe"), cv: icone("personne"), collecte: icone("tamis"), coffre: icone("cadenas") };

/** Pastille d'état d'un secret. */
function etatSecret(s) {
  if (!s.lisible && !s.present) return `<span class="statut doute">À ressaisir · clé de chiffrement changée</span>`;
  if (!s.present) return `<span class="statut eteint">Non configurée</span>`;
  const ou = s.provenance === "environnement" ? "Variable d'environnement" : "Enregistrée";
  return `<span class="statut ok">${h(ou)} · <span class="masque">${h(s.masque)}</span></span>`;
}

function provenance(s) {
  if (s.provenance === "environnement") {
    return `<p class="provenance">Valeur lue dans une variable d'environnement (secours pour développeurs). Une valeur saisie ici prend le dessus.</p>`;
  }
  if (s.provenance === "reglages") return `<p class="provenance">Saisie ici, chiffrée dans le volume de données de Tamis.</p>`;
  return "";
}

function resultat(r) {
  if (!r) return "";
  return `
    <div class="resultat ${r.reussie ? "reussi" : "echoue"}" role="status">
      <strong>${icone(r.reussie ? "coche" : "croix")}${h(r.message.charAt(0).toUpperCase() + r.message.slice(1))}</strong>
      <span>Vérifié : ${h(r.portee)}</span>
    </div>`;
}

function carteBrightdata(r) {
  const cle = r.brightdata.cle;
  const saisie = !cle.present || cle.provenance !== "reglages" || remplacer.brightdata;
  return `
    <section class="carte-reglage" id="carte-brightdata">
      <header><span class="pictogramme">${ICONES.brightdata}</span><div><h3>Bright Data</h3><p>Collecte des offres d'emploi.</p></div>${etatSecret(cle)}</header>
      ${saisie ? `
        <div class="champ"><label for="r-cle">Clé d'API</label>
          <input id="r-cle" type="password" autocomplete="new-password" spellcheck="false" placeholder="Colle ta clé ici">
          <p class="aide"><a href="${LIEN_CLE_BRIGHTDATA}" target="_blank" rel="noopener">Où trouver ma clé ?</a> · Bright Data ne l'affiche qu'une fois à sa création.</p>
        </div>` : provenance(cle)}
      ${saisie && cle.present ? provenance(cle) : ""}
      <div class="champ"><label for="r-zone">Zone Web Unlocker (recherche web gratuite)</label>
        <div class="ligne-champ"><input id="r-zone" autocomplete="off" spellcheck="false" placeholder="Ex. tamis_unlocker" value="${h(r.brightdata.zone || "")}">
          <button class="bouton" data-action="bd-zone">Enregistrer la zone</button></div>
        <p class="aide">Recherche d'annonces puis lecture de chacune, sur les <a href="${LIEN_OFFRE_GRATUITE}" target="_blank" rel="noopener">5 000 crédits gratuits par mois</a> de ton compte (1 crédit par recherche, par page de liste ou par annonce lue ; rien si Bright Data ne livre rien). Crée la zone dans ton tableau de bord Bright Data (type Web Unlocker), puis copie son nom ici. Le test ci-dessous liste les zones de ton compte.</p>
      </div>
      <div class="boutons">
        ${saisie
          ? `<button class="bouton principal" data-action="bd-enregistrer">Enregistrer</button>
             <button class="bouton" data-action="bd-tester">Tester la connexion</button>
             ${remplacer.brightdata ? `<button class="bouton fantome" data-action="bd-annuler">Annuler</button>` : ""}`
          : `<button class="bouton" data-action="bd-tester">Tester la connexion</button>
             <button class="bouton" data-action="bd-remplacer">Remplacer</button>
             <button class="bouton fantome rouge" data-action="bd-supprimer">Supprimer</button>`}
      </div>
      ${resultat(resultats.brightdata)}
      <p class="note-test">Le test ne lance aucune recherche et ne consomme aucun crédit : il lit seulement la liste des zones de ton compte. Sans réseau, seul le format de la clé est vérifié, et l'écran le dit.</p>
    </section>`;
}

function carteGmail(r) {
  const g = r.gmail;
  const mdp = g.mot_de_passe;
  const saisie = !mdp.present || mdp.provenance !== "reglages" || remplacer.gmail;
  return `
    <section class="carte-reglage" id="carte-gmail">
      <header><span class="pictogramme">${ICONES.gmail}</span><div><h3>Gmail</h3><p>Tes brouillons dans Gmail. Tamis n'envoie jamais rien.</p></div>${mdp.present ? etatSecret(mdp) : ""}</header>
      <p class="provenance"><strong>Rien à régler ici.</strong> Ton IA (Claude, connecteur Gmail activé dans ses réglages, Tamis branché : carte « Ton IA ») crée le brouillon pour toi. Sans IA, le bouton « Ouvrir dans Gmail » de chaque brouillon ouvre Gmail pré-rempli ; le CV se glisse à la main.</p>
      <details class="gmail-avance" ${mdp.present || g.adresse || remplacer.gmail || resultats.gmail ? "open" : ""}>
      <summary>Avancé : dépôt direct par IMAP (mot de passe d'application)</summary>
      ${g.imposee ? `<p class="provenance">Mode démonstration : les brouillons vont dans « ${h(g.imposee)} ».</p>` : ""}
      <div class="champ"><label for="r-adresse">Adresse Gmail</label>
        <input id="r-adresse" type="email" autocomplete="off" spellcheck="false" placeholder="prenom.nom@gmail.com" value="${h(g.adresse || "")}">
        ${g.adresse_provenance === "environnement" ? `<p class="aide">Lue dans une variable d'environnement.</p>` : ""}
      </div>
      ${saisie ? `
        <div class="champ"><label for="r-mdp">Mot de passe d'application</label>
          <input id="r-mdp" type="password" autocomplete="new-password" spellcheck="false" placeholder="abcd efgh ijkl mnop">
          <p class="aide">Pas ton mot de passe Google : un mot de passe d'application de 16 lettres, que tu peux révoquer à tout moment.</p>
        </div>` : provenance(mdp)}
      <ol class="etapes">
        <li><span>1</span><div><strong>Active la validation en deux étapes</strong> sur ton compte Google. <a href="${LIEN_DEUX_ETAPES}" target="_blank" rel="noopener">Ouvrir</a></div></li>
        <li><span>2</span><div><strong>Crée un mot de passe d'application</strong> nommé « Tamis ». <a href="${LIEN_MOTS_DE_PASSE_GOOGLE}" target="_blank" rel="noopener">Page Google officielle</a></div></li>
        <li><span>3</span><div><strong>Colle les 16 lettres ici</strong> puis teste. Google ne les affiche qu'une fois.</div></li>
      </ol>
      <div class="boutons">
        ${saisie
          ? `<button class="bouton principal" data-action="gm-enregistrer">Enregistrer</button>
             <button class="bouton" data-action="gm-tester">Tester</button>
             ${remplacer.gmail ? `<button class="bouton fantome" data-action="gm-annuler">Annuler</button>` : ""}`
          : `<button class="bouton principal" data-action="gm-enregistrer">Enregistrer l'adresse</button>
             <button class="bouton" data-action="gm-tester">Tester</button>
             <button class="bouton" data-action="gm-remplacer">Remplacer</button>
             <button class="bouton fantome rouge" data-action="gm-supprimer">Supprimer</button>`}
      </div>
      ${resultat(resultats.gmail)}
      <p class="note-test">Le test fait un LOGIN puis un LOGOUT sur ${h(g.serveur)}, sans rien lire ni déposer.</p>
      </details>
    </section>`;
}

function carteProfil(profil) {
  return `
    <section class="carte-reglage">
      <header><span class="pictogramme">${ICONES.cv}</span><div><h3>Profil et CV</h3><p>La seule source des preuves côté candidat.</p></div>
        ${profil ? `<span class="statut ok">${h(profil.nom)}</span>` : `<span class="statut eteint">Aucun CV</span>`}</header>
      <p class="provenance">${profil ? "Un nouvel import remplace le CV de base ; les versions précédentes restent dans Documents." : "Importe ton CV (texte ou markdown) pour que le tri compare chaque offre à ton parcours."}</p>
      <div class="boutons">
        <button class="bouton principal" data-action="cv-importer">${profil ? "Importer une nouvelle version" : "Importer mon CV"}</button>
        <a class="bouton" href="#documents">Voir mes documents</a>
      </div>
    </section>`;
}

function carteCollecte(r) {
  const c = r.credits;
  return `
    <section class="carte-reglage">
      <header><span class="pictogramme">${ICONES.collecte}</span><div><h3>Collecte</h3><p>Garde-fous de dépense.</p></div></header>
      <div class="champ"><label for="r-plafond">Nombre maximal d'offres par collecte</label><input id="r-plafond" type="number" min="1" max="1000" value="${r.plafonds.offres}"></div>
      <label class="case case-agent"><input id="r-agent" type="checkbox" ${r.plafonds.agent_sans_confirmation ? "checked" : ""}>
        <span><strong>L'agent IA peut lancer une collecte sans me demander</strong><small>Toujours sous le plafond de crédits ci-dessous. Décoché (par défaut) : l'agent te demande de lancer toi-même ; il peut toujours utiliser la démo.</small></span></label>
      <div class="champ"><label for="r-credits">Crédits gratuits que Tamis peut utiliser par mois</label><input id="r-credits" type="number" min="0" max="100000" value="${r.plafonds.credits_mois}">
        <p class="aide">Ce mois-ci : <strong>${c.utilises_ce_mois.toLocaleString("fr-FR")}</strong> ${c.utilises_ce_mois > 1 ? "utilisés" : "utilisé"} par Tamis sur ${c.plafond_mensuel.toLocaleString("fr-FR")}. Les ${c.offre_gratuite_par_mois.toLocaleString("fr-FR")} crédits gratuits sont partagés avec tes autres usages de Bright Data, et un dépassement n'est pas bloqué chez Bright Data : Tamis s'arrête à ce plafond. Le solde réel du compte est dans la carte « Consommation Bright Data ».</p>
      </div>
      <p class="provenance">Au-delà des crédits gratuits restants, Tamis te demande une confirmation avant de lancer (la suite serait facturée par Bright Data) ; l'agent, lui, s'arrête.</p>
      <div class="boutons"><button class="bouton" data-action="plafonds">Enregistrer les plafonds</button></div>
    </section>`;
}

function carteCoffre() {
  return `
    <section class="carte-reglage discrete">
      <header><span class="pictogramme">${ICONES.coffre}</span><div><h3>Où vont tes secrets</h3><p>Chiffrés, sur ta machine.</p></div></header>
      <ul class="points">
        <li>Chiffrés (ChaCha20-Poly1305) dans le volume de données de Tamis.</li>
        <li>La clé de chiffrement est créée au premier démarrage dans un volume à part (en Docker) : une copie des données seules ne suffit pas à lire tes secrets. Elle ne quitte jamais ta machine.</li>
        <li>Une fois enregistré, un secret n'est plus jamais affiché ni renvoyé ; il n'apparaît dans aucun journal.</li>
        <li>Rien à modifier dans Docker : tout se règle ici.</li>
      </ul>
    </section>`;
}

function valeur(zone, id) {
  return zone.querySelector(id)?.value ?? "";
}

async function action(zone, nom) {
  const corpsBd = () => ({ cle: valeur(zone, "#r-cle") });
  const corpsGm = () => ({ adresse: valeur(zone, "#r-adresse"), mot_de_passe: valeur(zone, "#r-mdp") });
  switch (nom) {
    case "bd-enregistrer": {
      // Un seul bouton pour la clé ET la zone saisies (la zone garde aussi son bouton à elle).
      const z = valeur(zone, "#r-zone").trim();
      const faits = [];
      if (valeur(zone, "#r-cle")) {
        await apiReglages("/api/reglages/brightdata", corpsBd());
        remplacer.brightdata = false;
        faits.push("clé enregistrée (chiffrée)");
      }
      if (z && z !== zoneEnregistree) {
        await apiReglages("/api/reglages/zone", { zone: z });
        faits.push("zone enregistrée");
      }
      if (!faits.length) throw new Error("Colle ta clé (ou un nom de zone) avant d'enregistrer.");
      toast(`Bright Data : ${faits.join(", ")}.`, "succes");
      break;
    }
    case "bd-tester":
      resultats.brightdata = (await apiReglages("/api/reglages/brightdata/tester", corpsBd())).verification;
      break;
    case "bd-zone":
      await apiReglages("/api/reglages/zone", { zone: valeur(zone, "#r-zone") });
      toast("Zone enregistrée.", "succes");
      break;
    case "bd-remplacer": remplacer.brightdata = true; break;
    case "bd-annuler": remplacer.brightdata = false; break;
    case "bd-supprimer":
      if (!(await confirmer({ titre: "Supprimer la clé Bright Data ?", texte: "Tamis repassera en mode démo pour la collecte.", bouton: "Supprimer", danger: true }))) return;
      await apiReglages("/api/reglages/brightdata/supprimer");
      resultats.brightdata = null;
      toast("Clé Bright Data supprimée.", "succes");
      break;
    case "gm-enregistrer":
      await apiReglages("/api/reglages/gmail", corpsGm());
      remplacer.gmail = false;
      toast("Gmail enregistré (mot de passe chiffré).", "succes");
      break;
    case "gm-tester":
      resultats.gmail = (await apiReglages("/api/reglages/gmail/tester", corpsGm())).verification;
      break;
    case "gm-remplacer": remplacer.gmail = true; break;
    case "gm-annuler": remplacer.gmail = false; break;
    case "gm-supprimer":
      if (!(await confirmer({ titre: "Supprimer le compte Gmail ?", texte: "L'adresse et le mot de passe d'application seront effacés de Tamis. Pense aussi à révoquer le mot de passe chez Google.", bouton: "Supprimer", danger: true }))) return;
      await apiReglages("/api/reglages/gmail/supprimer");
      resultats.gmail = null;
      toast("Compte Gmail supprimé de Tamis.", "succes");
      break;
    case "plafonds":
      await apiReglages("/api/reglages/plafonds", { offres: Number(valeur(zone, "#r-plafond")), agent_usd: agentUsd, credits_mois: Number(valeur(zone, "#r-credits")), agent_sans_confirmation: zone.querySelector("#r-agent").checked });
      toast("Plafonds enregistrés.", "succes");
      break;
    case "sources":
      await apiReglages("/api/reglages/sources", corpsSources(zone));
      toast("Sources enregistrées.", "succes");
      break;
    case "cv-importer":
      ouvrirProfil(async () => { await rafraichirTout(); await rendreReglages(); });
      return;
    default: return;
  }
  await rafraichirTout();
  await rendreReglages();
}

/** Dessine la page Réglages (relit l'état à chaque fois : jamais de secret côté navigateur). */
export async function rendreReglages() {
  const zone = document.getElementById("vue-reglages");
  if (!zone.innerHTML) zone.innerHTML = `<div class="etat-vue"><div class="squelette" style="height:220px"></div></div>`;
  let r; let profil;
  try {
    [{ reglages: r }, { profil }] = await Promise.all([apiReglages("/api/reglages"), api("/api/profil")]);
  } catch (e) {
    zone.innerHTML = `<div class="etat-vue"><div class="grand-icone erreur">${icone("alerte")}</div><h3>Réglages indisponibles</h3><p>${h(e.message)}</p><button class="bouton" id="r-reessayer">Réessayer</button></div>`;
    zone.querySelector("#r-reessayer").addEventListener("click", rendreReglages);
    return;
  }
  zone.innerHTML = `
    <div class="page-tete"><div><h2>Réglages</h2><p>Tout se règle ici, sans toucher à Docker. Le mode démo reste utilisable sans aucune clé.</p></div></div>
    <div class="grille-reglages">
      ${carteBrightdata(r)}
      ${carteGmail(r)}
      ${carteProfil(profil)}
      ${carteIa(location.origin)}
      ${carteSources(r)}
      ${carteCollecte(r)}
      ${carteConsommation()}
      ${carteCoffre()}
    </div>`;
  agentUsd = r.plafonds.agent_usd;
  zoneEnregistree = r.brightdata.zone || "";
  chargerConsommation();
  brancherCopie(zone);
  const cible = sessionStorage.getItem("tamis-aller");
  if (cible) { sessionStorage.removeItem("tamis-aller"); document.getElementById(cible)?.scrollIntoView({ block: "start" }); }
  zone.querySelectorAll("[data-action]").forEach((b) => b.addEventListener("click", async (ev) => {
    const bouton = ev.currentTarget;
    bouton.disabled = true;
    // Rendu au clic suivant même quand l'action s'arrête sans redessiner (suppression annulée).
    try { await action(zone, bouton.dataset.action); } catch (e) { toast(e.message, "erreur"); } finally { bouton.disabled = false; }
  }));
}

export function initialiserReglages(rafraichir) {
  rafraichirTout = rafraichir;
}
