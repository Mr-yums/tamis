// Textes du haut du tableau, en fonctions pures (testées hors navigateur : node --test tests-web/) :
// la tuile des crédits du mois et le bandeau d'invitation aux réglages.

const nombre = (n) => Number(n || 0).toLocaleString("fr-FR");
const accord = (n, un, plusieurs) => `${nombre(n)} ${Number(n) === 1 ? un : plusieurs}`;
const dollars = (v) => `${Number(v || 0).toLocaleString("fr-FR", { minimumFractionDigits: 2, maximumFractionDigits: 3 })} $`;

/**
 * Tuile « Crédits du mois » : les crédits d'abord (utilisés sur le plafond de Tamis), l'offre gratuite
 * ensuite, des dollars seulement si une collecte PAYANTE a eu lieu.
 * @returns {{ valeur: string, sur: string, pied: string, estimation: boolean }}
 */
export function tuileCredits(c) {
  const cr = c?.credits || {};
  const utilises = Number(cr.utilises_ce_mois ?? c?.credits_du_mois ?? 0);
  const plafond = Number(cr.plafond_mensuel || 0);
  const gratuits = Number(cr.offre_gratuite_par_mois || 5000);
  const payant = Number(c?.cout_estime_usd || 0) > 0;
  const morceaux = [];
  if (!utilises && !c?.collecte_reelle) {
    morceaux.push("Démo : aucun crédit utilisé");
  } else {
    morceaux.push(`${accord(gratuits, "crédit gratuit", "crédits gratuits")} par mois chez Bright Data`);
  }
  if (cr.gratuits_restants_compte != null) {
    morceaux.push(`${accord(cr.gratuits_restants_compte, "restant", "restants")} sur ton compte`);
  }
  if (payant) morceaux.push(`${dollars(c.cout_estime_usd)} payés (estimation)`);
  return {
    valeur: nombre(utilises),
    sur: plafond ? ` / ${nombre(plafond)}` : "",
    pied: morceaux.join(" · "),
    estimation: payant,
  };
}

/**
 * Bandeau d'invitation : « démo » seulement si les offres sont celles de la démo ; sinon il dit ce qui
 * manque pour la suite. `null` = pas de bandeau (tout est configuré).
 * @returns {{ titre: string, texte: string } | null}
 */
export function texteBandeau(configuration, collecteReelle) {
  // Gmail ne se règle plus ici : ton IA (ou « Ouvrir dans Gmail ») y met les brouillons ; l'IMAP est
  // une option avancée, jamais réclamée par le bandeau.
  if (configuration?.brightdata) return null;
  if (!collecteReelle) {
    return {
      titre: "Tu explores la démo : tout fonctionne sans clé.",
      texte: "Ajoute ta clé Bright Data dans Réglages pour collecter tes propres offres. Les brouillons vont dans Gmail par ton IA ou par « Ouvrir dans Gmail » : rien à régler.",
    };
  }
  return {
    titre: "Clé Bright Data absente : seule la démo peut collecter.",
    texte: "Tes offres restent là. Ajoute (ou ressaisis) ta clé Bright Data dans Réglages pour en collecter de nouvelles.",
  };
}
