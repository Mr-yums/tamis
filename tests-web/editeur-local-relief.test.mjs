// Sauvegarde locale et relief Markdown de l'éditeur. Lancer : node --test tests-web/
import { test } from "node:test";
import assert from "node:assert/strict";
import { ecrireLocal, effacerLocal, lireLocal, proposition } from "../web/js/editeur-local.js";
import { relief } from "../web/js/editeur-relief.js";

const fauxStockage = () => {
  const m = new Map();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
};

test("une frappe gardée est proposée à la réouverture, puis effacée", () => {
  const s = fauxStockage();
  ecrireLocal(s, "doc:1", "Bonjour modifié", "Bonjour", new Date(2026, 11, 14, 9, 5));
  const p = proposition(lireLocal(s, "doc:1"), "Bonjour");
  assert.deepEqual(p, { texte: "Bonjour modifié", heure: "09:05", change: false });
  effacerLocal(s, "doc:1");
  assert.equal(lireLocal(s, "doc:1"), null);
});

test("rien à proposer si identique, signal si le document a changé ailleurs", () => {
  const s = fauxStockage();
  ecrireLocal(s, "k", "même", "ancien");
  assert.equal(proposition(lireLocal(s, "k"), "même"), null);
  assert.equal(proposition(lireLocal(s, "k"), "autre").change, true);
});

test("une sauvegarde illisible est ignorée, un stockage plein ne casse rien", () => {
  const s = fauxStockage();
  s.setItem("tamis-editeur:x", "{pas du json");
  assert.equal(lireLocal(s, "x"), null);
  const plein = { ...s, setItem: () => { throw new Error("QuotaExceededError"); } };
  assert.doesNotThrow(() => ecrireLocal(plein, "x", "a", "b"));
});

test("le relief garde chaque caractère et échappe le HTML", () => {
  const texte = "# Titre\n- **Python** <b>\n\nTexte";
  const html = relief(texte);
  const visible = html.replace(/<[^>]+>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">");
  assert.equal(visible, `${texte} `);
  assert.match(html, /r-titre r-t1/);
  assert.match(html, /<span class="r-puce">-<\/span>/);
  assert.match(html, /<span class="r-gras">Python<\/span>/);
  assert.ok(!html.includes("<b>"));
});
