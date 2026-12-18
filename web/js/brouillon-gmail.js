// Bloc « Mettre dans Gmail » de l'onglet Brouillon. Trois voies, rien n'est jamais envoyé :
// 1. ton IA (Claude + son connecteur Gmail officiel + Tamis branché) crée le brouillon ;
// 2. sans IA : Gmail s'ouvre pré-rempli, le CV se joint à la main ;
// 3. avancé : dépôt IMAP avec un mot de passe d'application (réglé dans Réglages).
import { api } from "./api.js";
import { deposerDansLaBoite } from "./depot-gmail.js";
import { dateHeure, h, toast } from "./format.js";
import { redactionGmail } from "./gmail-url.js";
import { icone } from "./icones.js";

/** Phrase à dire à son IA pour cette offre. */
export function phraseIa(offre) {
  const titre = offre.titre || offre.brute?.titre || "";
  const chez = offre.entreprise ? ` chez ${offre.entreprise}` : "";
  return `Mets le brouillon de Tamis pour « ${titre} »${chez} dans mes brouillons Gmail, avec le CV en pièce jointe si tu peux. N'envoie rien.`;
}

function etatGmail(b) {
  if (!b.depose_le) return "";
  return `<div class="rappel depose">${icone("coche")}<span><strong>Dans Gmail</strong> : ${h(b.dossier || "Brouillons")}, le ${h(dateHeure(b.depose_le))}. Rien n'a été envoyé.${b.voie === "ia_sans_cv" ? " Pense à glisser le CV dans le brouillon." : ""}</span></div>`;
}

/** Bloc HTML. `avecCv` : le brouillon a un CV à joindre. */
export function blocGmail(offre, b, etat) {
  const avecCv = Boolean(b.cv_adapte?.trim());
  const cv = `/api/offres/${encodeURIComponent(offre.id)}/brouillon/cv`;
  return `
    <section class="gmail-voies" aria-labelledby="g-titre">
      <h3 id="g-titre">${icone("enveloppe")}Mettre dans Gmail</h3>
      ${etatGmail(b)}
      <div class="voie">
        <p class="voie-tete"><span class="badge ok">Recommandé</span><strong>Par ton IA</strong></p>
        <p class="aide">Claude (connecteur Gmail activé, Tamis branché : Réglages › Ton IA) crée le brouillon pour toi${avecCv ? " et joint le CV si son outil le permet ; sinon il te dit de le glisser" : ""}. Dis-lui :</p>
        <div class="ligne-champ"><code class="commande" id="g-phrase">${h(phraseIa(offre))}</code>
          <button class="bouton petit" type="button" data-g="copier-phrase">Copier</button></div>
      </div>
      <div class="voie">
        <p class="voie-tete"><strong>Sans IA</strong></p>
        <p class="aide">Gmail s'ouvre avec ${b.destinataire ? "le destinataire, " : ""}l'objet et ${b.genre === "message" ? "le message" : "la lettre"}.${avecCv ? " La pièce jointe ne passe pas par ce chemin : télécharge le CV et glisse-le dans le brouillon." : ""}</p>
        <div class="boutons">
          <button class="bouton" type="button" data-g="ouvrir">${icone("enveloppe")}Ouvrir dans Gmail</button>
          ${avecCv ? `<a class="bouton" href="${cv}?format=pdf" download>${icone("deposer")}Télécharger le CV (PDF)</a>` : ""}
          <button class="bouton fantome" type="button" data-g="fait" hidden>${icone("coche")}C'est fait, il est dans Gmail</button>
        </div>
      </div>
      <details class="voie avancee">
        <summary>Avancé : dépôt direct par IMAP (mot de passe d'application)</summary>
        <p class="aide">Pour qui a réglé l'IMAP dans Réglages › Gmail › Avancé.${etat.boite_reelle || /démonstration|Faux/.test(etat.boite || "") ? ` Boîte : ${h(etat.boite)}.` : " Pas encore réglé."}</p>
        <button class="bouton" type="button" data-g="imap">${icone("deposer")}Déposer dans ${etat.boite_reelle ? "Gmail" : "la boîte"} (Brouillons)</button>
      </details>
    </section>`;
}

async function copier(texte, message) {
  try {
    await navigator.clipboard.writeText(texte);
    toast(message, "succes");
    return true;
  } catch {
    toast("Copie impossible ici : sélectionne le texte à la main.", "erreur");
    return false;
  }
}

/** Branche le bloc. `lire()` rend le brouillon courant ; `enregistrer()` l'enregistre avant un dépôt. */
export function brancherGmail(zone, offre, { lire, enregistrer, recharger }) {
  const chemin = `/api/offres/${encodeURIComponent(offre.id)}/brouillon`;
  const bouton = (nom) => zone.querySelector(`[data-g="${nom}"]`);
  bouton("copier-phrase")?.addEventListener("click", () =>
    copier(zone.querySelector("#g-phrase").textContent, "Phrase copiée : colle-la à ton IA."));
  bouton("ouvrir")?.addEventListener("click", async () => {
    const b = lire();
    const { url, corpsInclus } = redactionGmail({ destinataire: b.destinataire || "", objet: b.objet, corps: b.lettre });
    if (!corpsInclus) await copier(b.lettre, "Texte trop long pour l'adresse : il est copié, colle-le dans Gmail.");
    window.open(url, "_blank", "noopener");
    bouton("fait").hidden = false;
  });
  bouton("fait")?.addEventListener("click", async () => {
    try {
      await api(`${chemin}/gmail-ouvert`, { methode: "POST", corps: {} });
      toast("Noté : le brouillon est dans Gmail. Rien n'a été envoyé.", "succes");
      recharger();
    } catch (e) { toast(e.message, "erreur"); }
  });
  bouton("imap")?.addEventListener("click", async (ev) => {
    const b = ev.currentTarget;
    b.disabled = true;
    try {
      await enregistrer();
      const r = await deposerDansLaBoite(`${chemin}/gmail`);
      if (r) toast(`Déposé dans « ${r.brouillon.dossier} » (${r.boite}). Rien n'a été envoyé.`, "succes");
      recharger();
    } catch (e) {
      toast(e.message, "erreur");
      b.disabled = false;
    }
  });
}
