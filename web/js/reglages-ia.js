// Carte « Ton IA » des Réglages : Tamis ne contient aucune IA ; celle du candidat se branche par MCP.
// Sans cette carte, rien à l'écran ne disait comment faire trier les offres par une IA.
import { h, toast } from "./format.js";
import { icone } from "./icones.js";

/** Commande Claude Code pour brancher CE Tamis (même adresse que la page ouverte). */
export function commandeClaude(origine) {
  return `claude mcp add --transport http tamis ${origine}/mcp`;
}

export const CONSIGNE = "Trie les offres à lire dans Tamis et prépare les brouillons des offres gardées.";
export const CONSIGNE_GMAIL = "Mets les brouillons prêts de Tamis dans mes brouillons Gmail. N'envoie rien.";

export function carteIa(origine) {
  return `
    <section class="carte-reglage" id="carte-ia">
      <header><span class="pictogramme">${icone("agent")}</span><div><h3>Ton IA</h3><p>Le tri exigence par exigence et les brouillons.</p></div></header>
      <p class="provenance">Tamis ne contient aucune IA et ne stocke aucune clé d'IA : la tienne (Claude Code, ou tout client MCP sur cette machine) se branche sur Tamis. Sans elle, tu as déjà le pré-filtre et les mots-clés retrouvés dans ton CV, sans %.</p>
      <ol class="etapes">
        <li><span>1</span><div><strong>Branche Tamis</strong> dans ton terminal :
          <div class="ligne-champ"><code class="commande" id="r-commande-ia">${h(commandeClaude(origine))}</code>
          <button class="bouton petit" data-copier="r-commande-ia" type="button">Copier</button></div></div></li>
        <li><span>2</span><div><strong>Demande-lui</strong> : « ${h(CONSIGNE)} »</div></li>
        <li><span>3</span><div><strong>Regarde le tableau</strong> : chaque carte reçoit son % de match et ses raisons ; chaque citation est vérifiée par Tamis, dans les lettres aussi.</div></li>
        <li><span>4</span><div><strong>Pour Gmail</strong>, active le connecteur Gmail de Claude (claude.ai › Paramètres › Connecteurs), puis : « ${h(CONSIGNE_GMAIL)} »</div></li>
      </ol>
      <p class="note-test">L'IA ne lance jamais de collecte réelle sans ton accord (case dans « Collecte ») et n'envoie jamais rien. Adresse locale seulement : ne publie pas ce port sur le réseau.</p>
    </section>`;
}

/** Boutons « Copier » de la carte. */
export function brancherCopie(zone) {
  zone.querySelectorAll("[data-copier]").forEach((b) => b.addEventListener("click", async () => {
    const texte = zone.querySelector(`#${b.dataset.copier}`)?.textContent || "";
    try {
      await navigator.clipboard.writeText(texte);
      toast("Commande copiée.", "succes");
    } catch {
      toast("Copie impossible ici : sélectionne la commande à la main.", "erreur");
    }
  }));
}
