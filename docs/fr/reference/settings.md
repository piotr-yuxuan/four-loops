# Réglages

`four-loops.toml` marque la racine d’un projet de four-loops et dit où sont ses concepts<sup>[📚](../lexicon.md#concept "concept")</sup>. Les dossiers et le fichier de la page y sont donnés par leur chemin à partir de cette racine, à l’intérieur du projet.

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
page = "AGENTS.md"

[claims]
scope = 3
confirm_scope = 5
solver = "minisat"
timeout = 60
```

| Clé | Par défaut | Sens |
|---|---|---|
| `concepts` | obligatoire | Le dossier sous lequel les concepts sont cherchés. Il doit exister. |
| `syncs` | aucun | Le dossier des synchronisations, ces réactions entre les concepts, et de leur [`TIES.als`](claims.md#les-assertions-entre-concepts), quand il y en a un. Il peut ne pas exister encore. |
| `shared` | aucun | Le dossier partagé, celui des noms, des chemins et des autres valeurs dépourvues de sens propre. Il peut ne pas exister encore. |
| `page` | `"AGENTS.md"` | Le fichier qui contient [la page des mots](page.md#où-se-trouve-la-page), quel qu’il soit hormis `four-loops.toml` lui-même. Il peut ne pas exister encore. |
| `[claims] scope` | `3` | Le nombre d’atomes de chaque signature dans les vérifications que four-loops déduit. |
| `[claims] confirm_scope` | `5` | L’étendue à laquelle une vérification déduite qui a échoué est tentée de nouveau avant d’être tenue pour un échec. |
| `[claims] solver` | `"minisat"` | Le solveur, sous l’identifiant que lui donne Alloy : `minisat` ou `sat4j`. |
| `[claims] timeout` | `60` | Le nombre de secondes que peut prendre une seule commande d’Alloy. Passé ce délai, elle n’a pas de verdict. |

Une clé absente de ce tableau est une erreur, qui la nomme.

## Des mots sans cloisons

`syncs` et `shared` vont ensemble : les réglages nomment les deux ou n’en nomment aucun. Un projet qui n’en nomme aucun a des mots et point de [cloisons](walls.md), parce que son code ne se trouve pas dans les dossiers des concepts :

```toml
concepts = "docs/words"
```

Sa [page](page.md#la-page-dun-projet-sans-cloisons) ne dit alors rien de l’endroit où va le code, `check` ne lit aucune importation ni aucun `TIES.als`, lequel se trouverait dans le dossier `syncs`, et [le guichet (*hook*)](hook.md) ne dit rien d’un nom. Rien d’autre ne change. L’un des deux sans l’autre est une erreur :

```text
error: four-loops.toml: it names `syncs` and not `shared`: name both, or neither where the project has words and no walls
```

## Où est le projet

Le projet est celui du dossier le plus proche, le dossier courant ou l’un de ceux qui le contiennent, où se trouve un `four-loops.toml`. La recherche s’arrête à la racine d’un dépôt git, de sorte qu’un arbre de travail est un projet à lui seul.

## Quels dossiers sont des concepts

Un dossier situé sous `concepts`, à quelque profondeur que ce soit, est celui d’un concept quand il contient un `CONCEPT.md` ou un `CONCEPT.proposed.md` ([la notice](entry.md)). Le dossier `concepts` lui-même n’en est pas un. Un `CONCEPT.md` situé ailleurs, dans un gabarit ou dans un exemple, est un fichier ordinaire.

Les fichiers sont cherchés dans l’arborescence telle que git la voit : ce que git ignore est laissé de côté, de même qu’un autre dépôt à l’intérieur du projet.

<!-- translates f6271d58c03bf92f0c47cabbc230ad76385b271e -->
