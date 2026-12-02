---
name: markdown-lint
description: >-
  Conventions Markdown de HeelonVault (cœur et Premium) et vérification avec
  markdownlint. Utiliser pour toute création ou modification de fichier
  Markdown : docs, changelogs, README, guides, skills, modèles GitHub.
user-invocable: true
---

# Markdown — HeelonVault

Objectif : **zéro erreur et zéro avertissement** markdownlint dans les deux
dépôts du workspace (`heelonvault-core` et `../heelonvault-premium`), sans
changer le sens ni le rendu des documents.

Ce skill existe en trois copies **identiques**, une par agent :
`.claude/skills/` (Claude Code), `.vibe/skills/` (Mistral Vibe) et
`.github/skills/` (GitHub Copilot), chacune sous `markdown-lint/SKILL.md`.
Modifier les trois ensemble, puis vérifier depuis la racine du cœur :

```bash
for agent in .vibe .github; do
  cmp .claude/skills/markdown-lint/SKILL.md "$agent/skills/markdown-lint/SKILL.md"
done
```

## Configuration

L'extension VS Code `davidanson.vscode-markdownlint` vérifie les fichiers
ouverts. Chaque dépôt fournit un `.markdownlint.json` minimal, lu à la fois par
l'extension et par `markdownlint-cli2` :

```json
{
  "MD024": { "siblings_only": true }
}
```

Cette seule dérogation suit Keep a Changelog : chaque version répète
`### Correctifs`, `### Sécurité`… Ne pas rendre ces titres uniques avec des
suffixes artificiels (`Validation-`, `Version1`). Les autres règles gardent leurs
valeurs par défaut : ne pas ajouter de dérogation globale (par exemple
`MD013: false` ou `tables: false`) pour masquer des problèmes. Garder les deux
fichiers identiques.

Les réglages utilisateur de l'extension peuvent différer : en cas d'écart, la
configuration du dépôt et la commande ci-dessous font foi.

## Vérification

Lancer depuis la racine de **chaque** dépôt. `git ls-files` inclut les dossiers
cachés suivis (`.github/`, `.claude/`, `.vibe/`) et les nouveaux fichiers non
suivis, et exclut ce que Git ignore (`target/`, dépendances) :

```bash
npx --yes markdownlint-cli2@0.24.2 \
  $(git ls-files --cached --others --exclude-standard '*.md')
```

Cette version embarque markdownlint 0.42.2, comme l'extension 0.63.1. Vérifier
la version de l'extension avec
`code --list-extensions --show-versions | grep markdownlint` et adapter la
version de `markdownlint-cli2` si elle change. `npx` peut nécessiter un accès
réseau ; il ne crée aucune dépendance dans les dépôts.

`--fix` corrige les règles simples (lignes vides, espaces, URL nues), mais
relire `git diff` ensuite : il peut renuméroter une liste ordonnée cassée par du
contenu non indenté (MD029) au lieu de corriger son indentation.

## Règles de rédaction

- Titres hiérarchisés, descriptifs, un seul titre de niveau 1 par fichier.
  Vérifier les liens vers les ancres avant et après un renommage ; les
  sélecteurs de variation des émojis peuvent faire partie des ancres générées.
- Séparer titres, listes, blocs de code et tableaux par des lignes vides.
- Décrire les liens plutôt que d'utiliser « ici » ou « here » ; écrire les URL
  nues sous la forme `<https://…>`.
- Conserver le sens, les exemples exécutables, les traductions et les
  modifications préexistantes. Reporter une correction dans la version FR et EN
  d'un document bilingue.

## Longueur des lignes (MD013, 80 colonnes)

MD013 s'applique à la prose, aux titres, aux tableaux **et aux blocs de code**.
Une ligne peut dépasser 80 colonnes seulement si la partie en trop ne contient
aucun espace (URL ou lien long en fin de ligne).

- **Prose** : couper aux espaces, sans couper un span de code. Ne jamais
  commencer une ligne de continuation par `#`, `-`, `+`, `*`, `>`, `|`, `<` ou
  `1.` : le texte deviendrait un titre, une liste ou une citation. Indenter les
  continuations d'un élément de liste sous son contenu.
- **Commandes** : toujours dans un bloc de code délimité, jamais dans un
  paragraphe. Une commande trop longue pour un span de code en ligne passe dans
  un bloc `bash`. Dans un bloc, couper avec `\` (shell) ou `` ` ``
  (PowerShell), ou introduire une variable ; placer les commentaires sur leur
  propre ligne au-dessus de la commande plutôt qu'en fin de ligne.
- **Arborescences** : continuer le commentaire sur la ligne suivante, aligné
  sous le précédent.
- **Tableaux** : garder chaque tableau continu (notes avant ou après, jamais
  entre les lignes) et espacer cellules et séparateurs selon MD060
  (`| --- | --- |`). Si une ligne ne tient pas en 80 colonnes, limiter
  l'exception au seul tableau :

  ```markdown
  <!-- markdownlint-disable MD013 -->

  | Colonne | Description longue |
  | --- | --- |

  <!-- markdownlint-enable MD013 -->
  ```

## Blocs de code

- Toujours indiquer le langage : `bash`, `powershell`, `json`, `toml`,
  `yaml`, `rust`, `markdown`, ou `text` pour une sortie ou une arborescence.
- Dans une liste ordonnée, indenter le bloc et les paragraphes de l'étape sous
  le texte de l'élément (3 espaces pour `1.`) pour conserver la numérotation.

## Cas particuliers

- **Fichiers générés** : `docs/THIRD_PARTY_LICENSES.md` sort de
  `scripts/gen-third-party-licenses.py`. Corriger le générateur, pas seulement
  le fichier, sinon la prochaine régénération réintroduit les erreurs.
- **Modèle de PR** : `.github/pull_request_template.md` commence par un
  commentaire puis `## Summary` (pas de titre de niveau 1 dans une description
  de PR) ; l'exception MD041 y est locale
  (`<!-- markdownlint-disable-next-line MD041 -->`). GitHub affiche les retours
  à la ligne des descriptions de PR : garder les cases à cocher courtes.
- **Exceptions** : toute autre désactivation reste locale
  (`disable`/`enable` ou `disable-next-line`), limitée à une règle nommée et
  justifiée par une contrainte de rendu, jamais par commodité.
