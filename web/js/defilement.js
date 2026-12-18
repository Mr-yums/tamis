// Verrou du défilement de la page tant qu'un tiroir (détail, collecte, profil) ou une fenêtre de
// confirmation est ouvert : la molette sur le fond assombri, ou sur un panneau en butée, ne fait plus
// défiler la page derrière. Un seul observateur pour tous les tiroirs : rien à oublier à l'ouverture.
function ouvert() {
  return Boolean(document.querySelector('.tiroir[aria-hidden="false"], dialog[open]'));
}

function appliquer() {
  const racine = document.documentElement;
  const verrouiller = ouvert();
  // Largeur de la gouttière mesurée avant de verrouiller : elle devient une marge (rien ne bouge).
  if (verrouiller && !racine.classList.contains("verrou-defilement")) {
    racine.style.setProperty("--largeur-barre", `${Math.max(0, window.innerWidth - racine.clientWidth)}px`);
  }
  racine.classList.toggle("verrou-defilement", verrouiller);
}

export function initialiserVerrouDefilement() {
  const observateur = new MutationObserver(appliquer);
  document.querySelectorAll(".tiroir, dialog").forEach((el) => {
    observateur.observe(el, { attributes: true, attributeFilter: ["aria-hidden", "open"] });
  });
  appliquer();
}
