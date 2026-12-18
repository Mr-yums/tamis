// Bascule clair / sombre, mémorisée dans le navigateur.
export function initialiserTheme() {
  document.getElementById("bouton-theme").addEventListener("click", () => {
    const suivant = document.documentElement.dataset.theme === "sombre" ? "clair" : "sombre";
    document.documentElement.dataset.theme = suivant;
    localStorage.setItem("tamis-theme", suivant);
  });
}
