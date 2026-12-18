// Appels à l'API de Tamis. Toute action porte l'en-tête X-Tamis.
export async function api(chemin, { methode = "GET", corps } = {}) {
  const reponse = await joindre(chemin, {
    method: methode,
    headers: { "Content-Type": "application/json", "X-Tamis": "1" },
    body: corps === undefined ? undefined : JSON.stringify(corps),
  });
  const donnees = await reponse.json().catch(() => ({}));
  if (!reponse.ok) throw erreurHttp(reponse.status, donnees);
  return donnees;
}

/** fetch, avec un message en français si le serveur ne répond pas (arrêté, redémarrage). */
async function joindre(chemin, options) {
  try {
    return await fetch(chemin, options);
  } catch {
    const e = new Error("Tamis ne répond pas : le serveur est arrêté ou redémarre. Réessaie dans un instant.");
    e.statut = 0;
    throw e;
  }
}

/** Erreur lisible portant le statut HTTP (409 = confirmation demandée). */
function erreurHttp(statut, donnees) {
  const defaut = statut === 413 ? "Contenu trop volumineux : 2 Mo au plus (un CV en texte fait rarement plus de 50 Ko)." : `Erreur ${statut}`;
  const e = new Error(donnees.erreur || defaut);
  e.statut = statut;
  return e;
}

/** Routes de l'écran Réglages : POST seulement, avec leur en-tête dédié. */
export async function apiReglages(chemin, corps = {}) {
  const reponse = await joindre(chemin, {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-Tamis": "1", "X-Tamis-Reglages": "1" },
    body: JSON.stringify(corps),
  });
  const donnees = await reponse.json().catch(() => ({}));
  if (!reponse.ok) throw erreurHttp(reponse.status, donnees);
  return donnees;
}
