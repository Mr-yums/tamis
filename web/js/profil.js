// Tiroir du profil : import du CV et critères du pré-filtre.
import { api } from "./api.js";
import { h, toast } from "./format.js";
import { icone } from "./icones.js";
import { blocFiche, blocMode, brancherFiche, brancherMode } from "./profil-fiche.js";

const tiroir = () => document.getElementById("profil");

function liste(valeur) {
  return valeur.split(",").map((m) => m.trim()).filter(Boolean);
}

export async function ouvrirProfil(rafraichir) {
  let donnees;
  try { donnees = await api("/api/profil"); } catch (e) { toast(e.message, "erreur"); return; }
  const { profil, criteres } = donnees;
  const defilement = document.querySelector("#profil .tiroir-panneau")?.scrollTop || 0;
  const zone = document.getElementById("profil-contenu");
  zone.innerHTML = `
    <div class="detail-tete">
      <div class="haut">
        <div><h2 id="profil-titre">Ton profil</h2><p class="ou">Ce que tu cherches, et ce que Tamis retient de ton CV. Le CV reste la seule source des preuves.</p></div>
        <button class="bouton rond fermer" type="button" data-fermer aria-label="Fermer">${icone("croix")}</button>
      </div>
    </div>
    <div class="detail-corps">
      <section class="section-profil">
        <h3>Ce que tu cherches</h3>
        <p>Oriente les prochaines collectes. Tu peux changer d'avis à chaque collecte.</p>
        ${blocMode(criteres.mode || "emploi")}
      </section>
      <section class="section-profil">
        <h3>Fiche tirée de ton CV</h3>
        ${blocFiche(donnees)}
      </section>
      <section class="section-profil">
        <h3>CV ${profil ? `de ${h(profil.nom)}` : ""}</h3>
        <p>Colle ton CV (texte ou markdown) ou choisis un fichier .md / .txt. Un nouvel import refait la fiche ; tes corrections sont gardées.</p>
        <div class="champ"><textarea id="p-cv" class="grand" placeholder="# Prénom Nom&#10;Développeuse Python…">${h(profil?.texte || "")}</textarea></div>
        <div class="actions-detail" style="margin-top:0">
          <label class="bouton fichier">${icone("fichier")}Choisir un fichier<input id="p-fichier" type="file" accept=".md,.txt,text/plain,text/markdown"></label>
          <button class="bouton principal" type="button" id="p-importer">Importer le CV</button>
        </div>
      </section>
      <section class="section-profil">
        <h3>Pré-filtre (sans IA)</h3>
        <p>Écarte vite ce qui est hors cible. Mots séparés par des virgules ; tu peux toujours repêcher une carte.</p>
        <div class="champ"><label for="p-titre">L'intitulé contient un de ces mots</label><input id="p-titre" value="${h(criteres.mots_titre.join(", "))}"></div>
        <div class="champ"><label for="p-exclus">Mots exclus de l'intitulé</label><input id="p-exclus" value="${h(criteres.mots_exclus.join(", "))}"></div>
        <div class="champ"><label for="p-lieux">Lieux acceptés (vide = partout)</label><input id="p-lieux" value="${h(criteres.lieux.join(", "))}"></div>
        <button class="bouton" type="button" id="p-criteres">Enregistrer les critères</button>
      </section>
    </div>`;
  zone.querySelector("[data-fermer]").addEventListener("click", fermerProfil);
  const redessiner = async () => { await rafraichir(); await ouvrirProfil(rafraichir); };
  brancherMode(zone, redessiner);
  brancherFiche(zone, donnees, redessiner);
  zone.querySelector("#p-fichier").addEventListener("change", async (e) => {
    const f = e.target.files[0];
    if (f) zone.querySelector("#p-cv").value = await f.text();
  });
  zone.querySelector("#p-importer").addEventListener("click", async () => {
    try {
      const r = await api("/api/profil", { methode: "PUT", corps: { texte: zone.querySelector("#p-cv").value } });
      toast(`CV de ${r.profil.nom} importé : les offres ont été triées à nouveau.`, "succes");
      await rafraichir();
      ouvrirProfil(rafraichir);
    } catch (e) { toast(e.message, "erreur"); }
  });
  zone.querySelector("#p-criteres").addEventListener("click", async () => {
    try {
      await api("/api/criteres", {
        methode: "PUT",
        corps: {
          mots_titre: liste(zone.querySelector("#p-titre").value),
          mots_exclus: liste(zone.querySelector("#p-exclus").value),
          lieux: liste(zone.querySelector("#p-lieux").value),
        },
      });
      toast("Critères enregistrés : les offres ont été triées à nouveau.", "succes");
      await rafraichir();
    } catch (e) { toast(e.message, "erreur"); }
  });
  tiroir().setAttribute("aria-hidden", "false");
  const panneau = document.querySelector("#profil .tiroir-panneau");
  if (panneau) panneau.scrollTop = defilement;
}

export function fermerProfil() {
  tiroir().setAttribute("aria-hidden", "true");
}
