// Mesure de l'éditeur pleine page (mots, pages A4). Lancer : node --test tests-web/
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  CARACTERES_PAR_LIGNE, LIGNES_PAR_PAGE, compterMots, compterPages, libelleMesure, lignesVisuelles, mesurer,
} from "../web/js/editeur-mesure.js";

test("les marques markdown ne comptent pas comme des mots", () => {
  assert.equal(compterMots("# Inès Garnier\n- Python, C++ et Node.js\n**Lyon**"), 7);
  assert.equal(compterMots("l'équipe d’exploitation"), 2);
  assert.equal(compterMots("   \n  "), 0);
});

test("un texte vide fait zéro page, une ligne fait une page", () => {
  assert.equal(compterPages(""), 0);
  assert.equal(compterPages("\n \n"), 0);
  assert.equal(compterPages("Bonjour"), 1);
});

test("les longues lignes se replient à la largeur de la page", () => {
  assert.equal(lignesVisuelles("a".repeat(CARACTERES_PAR_LIGNE + 1)), 2);
  assert.equal(lignesVisuelles("x\n\ny"), 3);
  const deuxPages = Array.from({ length: LIGNES_PAR_PAGE + 1 }, () => "ligne").join("\n");
  assert.equal(compterPages(deuxPages), 2);
});

test("le libellé accorde et signale une lettre trop longue", () => {
  assert.deepEqual(libelleMesure({ mots: 1, caracteres: 1, pages: 1 }, 1),
    { texte: "1 mot · 1 caractère · environ 1 page", depasse: false });
  const long = libelleMesure({ mots: 1200, caracteres: 7400, pages: 2 }, 1);
  assert.equal(long.depasse, true);
  assert.match(long.texte, /environ 2 pages \(1 conseillée\)$/);
  assert.equal(libelleMesure(mesurer(""), 1).texte, "0 mot · 0 caractère");
});
