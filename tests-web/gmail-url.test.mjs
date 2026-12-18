// Adresse « Ouvrir dans Gmail » : champs encodés, corps jamais coupé en silence.
import { test } from "node:test";
import assert from "node:assert/strict";
import { redactionGmail } from "../web/js/gmail-url.js";

test("destinataire, objet et corps encodés", () => {
  const { url, corpsInclus } = redactionGmail({ destinataire: "rh@exemple.fr", objet: "Candidature — Data & IA", corps: "Bonjour,\nMerci" });
  assert.ok(corpsInclus);
  assert.ok(url.startsWith("https://mail.google.com/mail/?view=cm&fs=1&to=rh%40exemple.fr"));
  assert.ok(url.includes("&su=Candidature%20%E2%80%94%20Data%20%26%20IA"));
  assert.ok(url.endsWith("&body=Bonjour%2C%0AMerci"));
});

test("sans destinataire : pas de champ vide", () => {
  const { url } = redactionGmail({ objet: "x", corps: "y" });
  assert.ok(!url.includes("to="));
});

test("lettre trop longue : corps retiré, jamais tronqué", () => {
  const { url, corpsInclus } = redactionGmail({ objet: "o", corps: "é".repeat(3000) });
  assert.equal(corpsInclus, false);
  assert.ok(!url.includes("body="));
});
