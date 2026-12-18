// Tuile des crédits du mois et bandeau d'invitation. Lancer : node --test tests-web/
import { test } from "node:test";
import assert from "node:assert/strict";
import { texteBandeau, tuileCredits } from "../web/js/entete-textes.js";

const credits = (utilises, restants = null) => ({
  utilises_ce_mois: utilises, plafond_mensuel: 1000, offre_gratuite_par_mois: 5000, gratuits_restants_compte: restants,
});

test("la tuile montre les crédits d'abord, sans dollars quand rien n'est payant", () => {
  const t = tuileCredits({ credits: credits(16, 4984), collecte_reelle: true, cout_estime_usd: 0 });
  assert.equal(t.valeur, "16");
  assert.equal(t.sur, " / 1 000");
  assert.match(t.pied, /5 000 crédits gratuits par mois/);
  assert.match(t.pied, /4 984 restants sur ton compte/);
  assert.doesNotMatch(t.pied, /\$/);
  assert.equal(t.estimation, false);
});

test("la démo dit qu'aucun crédit n'est utilisé", () => {
  const t = tuileCredits({ credits: credits(0), collecte_reelle: false, cout_estime_usd: 0 });
  assert.equal(t.valeur, "0");
  assert.match(t.pied, /^Démo : aucun crédit utilisé/);
});

test("une collecte payante ajoute les dollars, étiquetés estimation", () => {
  const t = tuileCredits({ credits: credits(3), collecte_reelle: true, cout_estime_usd: 0.42 });
  assert.match(t.pied, /0,42 \$ payés \(estimation\)/);
  assert.equal(t.estimation, true);
});

test("le bandeau « démo » disparaît dès qu'une clé est là ou que les offres sont réelles", () => {
  assert.match(texteBandeau({}, false).titre, /démo/);
  assert.doesNotMatch(texteBandeau({}, true).titre, /explores la démo/);
  assert.equal(texteBandeau({ brightdata: true }, false), null, "Gmail (IMAP) n'est plus réclamé");
  assert.equal(texteBandeau({ brightdata: true, gmail: true }, true), null);
});

test("la carte « Ton IA » donne la commande pour l'adresse ouverte", async () => {
  const { commandeClaude } = await import("../web/js/reglages-ia.js");
  assert.equal(commandeClaude("http://127.0.0.1:8901"), "claude mcp add --transport http tamis http://127.0.0.1:8901/mcp");
});
