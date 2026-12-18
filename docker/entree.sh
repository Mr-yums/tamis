#!/bin/sh
# Point d'entrée du conteneur Tamis.
# Le dossier des exports (/exports) est monté depuis la machine hôte : si Docker vient de le créer, il
# appartient à root et Tamis ne peut pas y écrire le CV que ton IA joint au brouillon. Démarré en root,
# ce script le rend inscriptible, puis lance Tamis sous son compte « tamis » (jamais en root).
set -eu
if [ "$(id -u)" = "0" ]; then
  if [ -d /exports ] && ! setpriv --reuid=tamis --regid=tamis --init-groups test -w /exports; then
    chmod 0777 /exports || echo "Tamis : /exports non inscriptible (CV en pièce jointe indisponible)" >&2
  fi
  exec setpriv --reuid=tamis --regid=tamis --init-groups "$@"
fi
exec "$@"
