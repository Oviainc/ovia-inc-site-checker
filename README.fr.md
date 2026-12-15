# ovia-inc-site-checker

Un binaire Rust unique qui contrôle un site avant publication : balises
favicon et fichiers visés, jeu de cinq favicons, icônes présentes sans
balise, liens locaux brisés, tirets cadratins et textes provisoires.
L'option `--ovia` ajoute les chaînes du bloc maître OVIA. L'option
`--json` imprime les résultats pour les scripts et les registres.

Aucune dépendance, aucun réseau, aucun compte. Compilation :
`cargo build --release`, puis
`ovia-inc-site-check [--ovia] [--json] <dossier-du-site-ou-fichier-html>`.
Code de sortie 0 : rien à signaler. 1 : résultats trouvés.
2 : contrôle impossible.

Créé par Ovia Inc.
