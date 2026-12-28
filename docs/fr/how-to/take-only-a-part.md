# N’en prendre qu’une partie et garder vos dossiers

Il n’est besoin ni de déplacer un seul fichier pour employer four-loops, ni de le prendre tout entier. Commencez par un mot, ajoutez une partie quand elle vous manque et arrêtez-vous là où vous trouvez votre compte. Au terme de ce guide, vous saurez quelle partie prendre d’abord, où placer ses fichiers dans *votre* arborescence et comment vous défaire d’une partie.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/your-folders-dark.svg">
  <img alt="Le même projet trois fois. Dans le premier, les mots se trouvent dans docs/words et le code n’a pas bougé. Dans le deuxième, les idées ont leurs dossiers à l’intérieur d’une strate que le projet avait déjà. Dans le troisième, chaque idée a son dossier, avec son texte et son code." src="../diagrams/your-folders-light.svg">
</picture>

## Choisir la partie qui vous manque

Aucune de ces parties n’a besoin d’une autre, si ce n’est des mots, et aucune ne vous demande de déplacer du code qu’elle ne concerne pas.

| Vous remarquez que | Prenez | Ce qu’il vous en coûte | Rien d’autre ne change |
|---|---|---|---|
| des agents donnent plusieurs noms à une seule idée | **les mots** : un court texte pour chaque idée | dix minutes pour le premier mot | aucun code ne se déplace ; tout langage ; ni Java ni guichet (*hook*) |
| les règles d’une idée se contredisent | **des assertions** pour cette seule idée | quelques lignes d’Alloy, qu’un agent écrit, chacune à côté de la phrase qu’elle s’efforce de mettre en défaut ; Java | les autres idées n’en ont pas besoin et nulle cloison n’est nécessaire |
| deux idées dépendent chacune des rouages de l’autre | **des cloisons**, en Rust, en Python ou en Clojure | déplacer le code de chacune à côté de son texte | le code qui n’a pas de texte à côté de lui reste où il est et n’est pas jugé |
| un agent modifie un sens sans vous, ou vous voulez de l’aide pour trouver vos idées | **le guichet et les compétences**, pour Claude Code | `four-loops init` | les autres agents lisent la même page des mots qu’avant |

On peut donc fort bien s’en tenir *aux mots et aux assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, sans cloisons*<sup>[📚](../lexicon.md#cloison "wall")</sup>, ou encore dresser *des cloisons autour des deux idées qui importent le plus et laisser le reste du code tel qu’il est*.

## Lui dire où se trouvent vos idées

Quelques lignes de `four-loops.toml` adaptent four-loops à votre arborescence. `concepts` est l’endroit où se trouvent les textes. `syncs` est le dossier de ce qui relie deux idées et `shared`, celui des valeurs simples, telles qu’une date ou un chemin : un projet nomme l’un et l’autre dès qu’il veut des cloisons. Le nom des dossiers est à votre choix.

### Rien ne bouge

Les mots ont leur propre dossier et votre code reste où il est. Il n’y a pas de cloisons :

```toml
concepts = "docs/words"
```

[Prendre les mots seuls](take-the-words-alone.md) met cela en place en quelques minutes, pour vous-même ou pour toute l’équipe.

### À l’intérieur des strates que vous avez

Votre projet range ses idées dans une strate et ses cas d’utilisation dans une autre. C’est à l’intérieur de la première que les idées reçoivent leurs dossiers :

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

Vos strates demeurent ce qu’elles étaient, de même que le test par lequel vous les surveillez : [Dans un projet découpé en strates](in-a-project-cut-into-layers.md).

### Un dossier pour chaque idée

Un nouveau projet, ou un projet que vous réordonnez volontiers :

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
```

## Avancer d’une idée à la fois

Une cloison entoure une idée dont vous avez accepté<sup>[📚](../lexicon.md#accepter "accept")</sup> le texte et dont le code se trouve à côté de lui. Le code qui se trouve hors du dossier de toute idée, le dossier partagé mis à part, ne fait rien échouer, si bien qu’un projet passe derrière ses cloisons une idée à la fois :

```mermaid
flowchart LR
  W["Un mot,<br/>aucun code déplacé"] --> S["Son texte est accepté"]
  S --> M["Son code passe<br/>dans son dossier"]
  M --> N["L’idée suivante,<br/>la semaine prochaine ou jamais"]
  N --> W
```

La ligne `walls:` du contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> compte ce qui se trouve encore au-dehors, afin que vous voyiez où vous en êtes :

```text
walls: 40 files and 212 imports read, 31 files in no concept's folder
```

[Ranger du code existant sous ses concepts](bring-existing-code-under-its-concepts.md) vous guide dans les deux premiers déplacements.

## Deux projets qui prirent des chemins opposés

- **Pas à pas** : [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage) eut d’abord ses mots. Son code passa ensuite dans les dossiers de ses cinq idées en 35 commits et pas une de ses réponses ne changea en chemin ;
- **D’un seul coup** : pour [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp), [sept idées furent tranchées](../why/written-again-from-seven-ideas.md), puis le programme fut récrit d’après elles en deux jours.

[Ce qu’il apporte](../why/what-it-brings.md) dit ce que chacun y a gagné.

## Se défaire d’une partie

| Pour abandonner | Faites ceci | Ce qui reste |
|---|---|---|
| les cloisons | ôtez `syncs` et `shared` de `four-loops.toml`, puis lancez `four-loops page` | les mots, leurs assertions, vos dossiers |
| les assertions d’une idée | supprimez son `CONCEPT.als`, puis lancez `four-loops accept` pour cette idée : l’un et l’autre vous reviennent | son texte et sa cloison |
| le guichet | ôtez ses entrées de `.claude/settings.json` | la page des mots, que tout agent lit encore |
| le tout | [Le retirer](take-the-words-alone.md#le-retirer) | votre code, tel qu’il est |

## Voir aussi

- [Votre premier mot](../tutorials/your-first-word.md), pour essayer la plus petite partie sur un exemple ;
- [Comment les parties œuvrent ensemble](../why/how-the-parts-work-together.md), pour voir ce que chacune décèle.

<!-- translates 56519ac2441ff7ced75a2378543bc5f4acbf55fc -->
