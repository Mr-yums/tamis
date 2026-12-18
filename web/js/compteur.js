// Tuiles du compteur et état de la boîte mail.
import { animerNombre, dateHeure, h, quantite } from "./format.js";
import { tuileCredits } from "./entete-textes.js";

export function rendreCompteur(c, etat) {
  animerNombre(document.getElementById("c-trouvees"), c.offres_trouvees);
  animerNombre(document.getElementById("c-nouvelles"), c.nouvelles_du_jour);
  animerNombre(document.getElementById("c-appreciees"), c.appreciees);
  document.getElementById("c-sur").textContent = ` / ${c.offres_trouvees}`;
  const t = tuileCredits(c);
  document.getElementById("c-cout").textContent = t.valeur;
  document.getElementById("c-cout-sur").textContent = t.sur;
  document.getElementById("c-tarif").textContent = t.pied;
  document.getElementById("c-tarif").title = t.pied;
  document.getElementById("c-estimation").hidden = !t.estimation;
  document.getElementById("c-source").textContent = c.derniere_source || "Aucune collecte pour l'instant";
  document.getElementById("c-derniere").textContent = c.derniere_collecte
    ? `Dernière collecte : ${dateHeure(c.derniere_collecte)}${c.sans_texte_derniere ? ` · ${quantite(c.sans_texte_derniere, "offre sans texte", "offres sans texte")}` : ""}`
    : "Aucune collecte";
  const part = c.offres_trouvees ? (100 * c.appreciees) / c.offres_trouvees : 0;
  document.getElementById("c-jauge").style.width = `${part}%`;
  // Personne n'a encore trié : dire comment brancher son IA (rien à l'écran ne le disait).
  document.getElementById("c-agent-pied").innerHTML = c.appreciees
    ? ""
    : `<a href="#reglages" data-aller="carte-ia">Branche ton IA</a> pour le tri exigence par exigence`;

  const pastille = document.getElementById("etat-boite");
  pastille.className = `pastille ${etat.boite_reelle ? "branchee" : /démonstration|Faux/.test(etat.boite) ? "demo" : "eteinte"}`;
  pastille.innerHTML = `<span class="pastille-texte">${h(etat.boite)}</span>`;
  pastille.title = etat.boite;
  document.getElementById("nom-profil").textContent = etat.profil || "Importer un CV";
  document.getElementById("bouton-profil").title = etat.profil ? `Profil de ${etat.profil}` : "Importer un CV";
}
