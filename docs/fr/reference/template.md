# Le gabarit

`four-loops init rust`, `four-loops init python` et `four-loops init clojure` donnent au dossier courant, qui devient la racine du projet, tout ce dont four-loops a besoin. Le projet peut être nouveau ou compter des années de code.

`init` ne remplace rien. Il crée les fichiers qui manquent, complète les quatre qu’il sait compléter et laisse tout autre fichier tel qu’il est. On peut le lancer de nouveau : la seconde fois, il ne change rien ; après une mise à jour de four-loops, il apporte ce qui manque ([mettre à jour un projet](../how-to/update-what-init-gave.md)). Les textes qu’il écrit sont ceux de four-loops, sous l’EUPL v1.2.

## Un projet nouveau, ou qui a du code

Un projet est nouveau quand il n’a pas de `four-loops.toml` et que git n’y voit aucune source, en Rust, en Python ou en Clojure, ni aucun des manifestes `Cargo.toml`, `pyproject.toml`, `setup.py`, `deps.edn`, `bb.edn` et `shadow-cljs.edn`. Un dossier qui ne contient qu’un README, une licence ou un `.git` est nouveau.

- Un projet nouveau reçoit de quoi se construire et réussir ses tests, avec un concept<sup>[📚](../lexicon.md#concept "concept")</sup> donné en exemple, *Order* (la commande). Sous un espace de travail de cargo, il se construit une fois que [l’espace de travail le mentionne](#ce-quil-affiche).
- Un projet qui a du code ne reçoit ni l’exemple ni les fichiers qui le construisent : *Order*, sur sa page des mots, égarerait tous les agents. C’est la compétence `concept-design` qui trouve les concepts propres à ce projet.

## Les fichiers

Les chemins partent de la racine du projet. `<concepts>` est le dossier que [les réglages](settings.md) désignent sous ce nom.

| Fichier | Donné à | S’il existe |
|---|---|---|
| `four-loops.toml` | tout projet | laissé tel quel, mais lu : ce qui suit emploie ses `concepts` |
| `.claude/settings.json` | tout projet | [complété](#claudesettingsjson) |
| `.claude/skills/concept-design/`, `.claude/skills/cold-reader/`, `.claude/skills/open-questions/`, `.claude/skills/reader-of-meaning/` | tout projet | chaque fichier est laissé tel quel |
| `.claude/agents/careful-reader.md`, `.claude/agents/cold-reader.md`, `.claude/agents/question-reader.md` | tout projet | chacun est laissé tel quel |
| `AGENTS.md` | tout projet, avec [la page des mots](page.md) ; un projet nouveau, avec quelques lignes au-dessus d’elle | complété : la page est écrite à sa place ou, quand il n’y en a pas, à la fin ; dans un projet nouveau, les lignes qui présentent *Order* comme un exemple et disent ce qu’il faut lancer avant chaque commit la précèdent |
| `CLAUDE.md` | tout projet, hormis ceux dont les réglages nomment [un autre fichier](page.md#dans-un-autre-fichier) pour la page, lequel est alors donné à la place d’`AGENTS.md` : la ligne `@AGENTS.md` | complété : cette ligne est ajoutée à la fin, sauf si elle s’y trouve |
| `<concepts>/<concept>/CLAUDE.md` et, en Python, `.four-loops/walls/` | tels que les écrit [`four-loops page`](commands.md#page) | comme le fait `four-loops page` |
| `docs/index.md`, ainsi qu’un `index.md` dans `docs/tutorials/`, `docs/how-to/`, `docs/reference/` et `docs/explanation/` | un projet sans dossier `docs/` | le dossier entier est laissé tel quel |
| `<concepts>/order/CONCEPT.md`, `<concepts>/order/CONCEPT.als` | un projet nouveau | laissés tels quels |
| `Makefile`, `.gitignore` | un projet nouveau | laissés tels quels |
| `Cargo.toml`, `src/lib.rs`, `src/order/mod.rs`, `src/syncs/mod.rs`, `src/shared/mod.rs`, `tests/order.rs` | un projet nouveau en Rust | laissés tels quels |
| `pyproject.toml`, `src/<package>/__init__.py`, le `__init__.py` d’`order/`, de `syncs/` et de `shared/` dans ce dossier, `tests/test_order.py` | un projet nouveau en Python | laissés tels quels |
| `deps.edn`, `src/<package>/order/core.clj`, `test/<package>/order_test.clj`, `test/<package>/tests.clj` | un projet nouveau en Clojure | laissés tels quels |

Les compétences restent telles quelles, même quand une version ultérieure de four-loops en apporte d’autres : pour avoir le nouveau texte de l’une d’elles, supprimez-la, puis lancez de nouveau `init`.

En Clojure, `make test` lance `clojure -M:test` : `tests.clj` charge chaque fichier de `test/` dont le nom s’achève par `_test`, `.clj` ou `.cljc`, puis lance tous les tests qu’il trouve. La commande `clojure` est celle de votre machine et `deps.edn` ne nomme aucune version de Clojure. `init` ne télécharge rien : c’est la commande `clojure` qui va chercher le langage, à son premier lancement, quand votre machine ne l’a pas encore.

### Les noms

Le nom d’un projet nouveau est celui de son dossier en minuscules, où chaque suite de caractères autres que des lettres et des chiffres ASCII devient un seul `-`, ou un seul `_` dans le nom du paquet. `project` se place en tête du nom qui commencerait par un chiffre : `2026 Groceries` donne `project-2026-groceries` et `project_2026_groceries`. Un nom qui n’a ni lettre ni chiffre de cette sorte donne `project`.

En Clojure, les dossiers portent le nom avec `_` et les espaces de noms, avec `-` : `src/project_2026_groceries/order/core.clj` contient `project-2026-groceries.order.core`.

`project` précède aussi un nom que le langage se réserve, puisque le projet nouveau ne se construirait pas, ou cacherait à son propre code une partie du langage :

- En Rust, un mot-clé, ou l’un des noms `alloc`, `core`, `proc_macro`, `std` et `test` : un dossier `test` donne `project-test` ;
- En Python, un mot-clé, ou un module de la bibliothèque standard de Python 3.14 : un dossier `calendar` donne `project-calendar` et le paquet `project_calendar` ;
- En Clojure, l’un des noms `clojure`, `cljs` et `java` : un dossier `java` donne `project-java`.

### four-loops.toml

| Projet | `concepts` |
|---|---|
| en Rust | `src` ; quand un projet qui a du code n’a pas de dossier de ce nom, `init` dit quels sont les trois chemins à régler |
| en Python, nouveau | `src/<package>` |
| en Python, avec un seul paquet dans `src/` | ce paquet, par exemple `src/groceries` |
| en Python, sans aucun paquet à cet endroit, ou avec plusieurs | `src` ; `init` dit quels sont les trois chemins à régler |
| en Clojure, nouveau | `src/<package>` |
| en Clojure, quand un seul dossier de `src/` contient du code | ce dossier ou, de proche en proche, celui qu’il contient, tant qu’un dossier n’en contient qu’un seul autre et aucune source, hormis celle qui porte le nom de ce dernier : `src/groceries`, ou `src/com/groceries` |
| en Clojure, sans aucun dossier de cette sorte, ou avec plusieurs | `src` ; `init` dit quels sont les trois chemins à régler |

`syncs` et `shared` sont les dossiers qui portent ces noms dans `concepts`.

### .claude/settings.json

| Clé | Contient |
|---|---|
| `permissions.allow` | les commandes qu’un agent lance sans rien demander et qui ne décident de rien : `four-loops check`, `page`, `ask`, `keep`, ainsi que `question ask`, `show` et `answer` |
| `permissions.deny` | ce que le propriétaire est seul à faire : `Edit(**/<concepts>/*/CONCEPT.md)`, `Edit(**/<concepts>/*/CONCEPT.als)`, `Edit(**/.four-loops/**)`, `Bash(four-loops accept*)`, `Bash(four-loops decline*)`, `Bash(four-loops journal mark*)` |
| `hooks.PreToolUse` | [le guichet (*hook*)](hook.md), `four-loops hook claude`, pour `Edit`, `Write`, `Bash`, `StructuredOutput` et `SubagentHandback` ; et, dans une entrée à part, pour `AskUserQuestion` |
| `hooks.PostToolUse` | la même commande, pour `Edit` et `Write` ; et, dans une entrée à part, pour `AskUserQuestion` |
| `hooks.SubagentStart` | la même commande, pour `Explore` et `Plan` |
| `hooks.Stop`, `hooks.SubagentStop` | la même commande, sans filtre (*matcher*) |

Ce que chaque règle coûte ou épargne :

- **Ce qui est permis** vaut une fois que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> a dit à Claude Code qu’il se fiait au dossier.
  - Sans `question ask`, Claude Code montrerait cette commande au propriétaire et, avec elle, la recommandation qu’il ne doit voir qu’après avoir répondu.
  - Sans `keep`, le propriétaire devrait autoriser chaque raison qu’un agent donne [à la fin de son tour](advice.md#à-la-fin-dun-tour).
- **Les règles d’interdiction commencent par `**/`**, afin de couvrir aussi les arbres de travail qui se trouvent dans le projet.
- **Celles qui portent sur une notice<sup>[📚](../lexicon.md#notice "entry")</sup> et ses assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> nomment un seul dossier sous `concepts`**, non une profondeur quelconque. Une notice située plus bas n’est protégée que par [le guichet](hook.md#à-côté-des-règles-dinterdiction). Une règle qui vaudrait à toute profondeur refuserait `cp src/order/CONCEPT.md src/order/CONCEPT.proposed.md`, par quoi un agent commence une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> : Claude Code demande aussi s’il est permis d’écrire `src/order/CONCEPT.proposed.md/CONCEPT.md`, pour le cas où la cible serait un dossier.
- **Un projet qui a les anciennes règles**, avec `/**/` devant le fichier, les conserve jusqu’à ce que quelqu’un les ôte.

Voici comment un fichier qui existe est complété :

- **Il conserve tout ce qu’il contient**, ses clés dans leur ordre, et reçoit à la suite ce qui lui manque.
- **Une règle est présente** quand son texte l’est.
- **Une entrée du guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> est présente** quand les entrées de son événement qui lancent `four-loops hook claude` nomment, tous filtres réunis, chacun des outils qui lui reviennent, ou quand l’une d’elles vaut pour tous, sans filtre, avec `*` ou avec `.*` ; sinon, une entrée s’ajoute et aucune ne change. `AskUserQuestion` a une entrée à part, afin qu’un projet équipé auparavant reçoive cette seule entrée et aucune qui empiète sur les siennes.
- **Le fichier est récrit** avec un retrait de deux espaces ; celui à qui rien ne manque ne l’est pas du tout.

## L’exemple

*Order* est un concept entier, à lire et à copier, puis à ôter une fois que le propriétaire a accepté<sup>[📚](../lexicon.md#accepter "accept")</sup> l’un des siens : une notice, quatre assertions, son code et le test de ce code. Les assertions tiennent, mais le propriétaire n’a pas accepté ce concept, de sorte que le premier `four-loops check` affiche :

```console
$ four-loops check
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in 209 ms
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/lib.rs
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`make check` lance les tests du projet, `cargo test` ou l’`unittest` de Python, puis `four-loops check` quand four-loops est installé. Quand il ne l’est pas, par exemple en intégration continue, `make check` le dit et réussit. `AGENTS.md` demande aux agents de lancer cette commande avant chaque commit ; dans un projet qui avait déjà un `Makefile`, lequel peut ne contenir aucune cible de ce nom, il nomme à la place les tests et `four-loops check`.

## Ce qu’il affiche

Une ligne pour chaque fichier, dans l’ordre des chemins :

```text
created: four-loops.toml
completed: AGENTS.md
left as it is: .claude/skills/cold-reader/SKILL.md
```

Puis, quand il y a lieu, chacune des indications que voici :

- Les fichiers que git ignore, chacun avec la règle qui en est cause : aucun arbre de travail ni aucun clone ne les aura ;
- La ligne qui indexe chaque fichier de cette liste que git ne contient pas tel qu’il est, y compris celui qu’un `init` antérieur a créé, afin que le propriétaire les valide dans git : `git add -A` quand rien d’autre dans le dépôt n’attend d’être ajouté et que git n’ignore aucun de ces fichiers, sinon un `git add` qui nomme chacun d’eux hormis ceux qui sont ignorés ; elle commence par `git init &&` quand il n’y a pas de dépôt ;
- La première fois, dans un projet qui a du code, ou dont le `Makefile` a été laissé tel qu’il était, la ligne à ajouter au contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> propre au projet :

  ```bash
  if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
  ```

- Dans un projet nouveau en Rust situé sous un espace de travail de cargo, le chemin à ajouter aux `members` de cet espace de travail, sauf si ses `members` ou son `exclude` le couvrent : cargo ne construit aucune crate située sous un espace de travail qui ne la connaît pas. `init` ne change aucun fichier hors de son dossier ;
- Dans un projet qui a du code, la première fois, les dossiers qu’`init` a choisis, puisque les règles propres au projet peuvent en demander d’autres, comme le fait [un projet découpé en strates](../how-to/in-a-project-cut-into-layers.md) :

  ```text
  Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
  ```

- À la place de ces dossiers, les trois chemins à régler dans `four-loops.toml`, quand on ne peut savoir quel dossier contient le code, pour un dossier tel que ce projet peut en avoir : `src/groceries` ou, quand il n’y a rien dans `src/`, `crates/groceries/src` en Rust et `groceries` en Python ; en Clojure, toujours `src/groceries` ;
- La première fois, l’étape suivante : une nouvelle session de Claude Code, puisque celle qui est déjà ouverte n’a pas de guichet, et la compétence `concept-design` ;
- Dans un dossier qui n’est pas la racine de son dépôt git, le dossier où ouvrir la session : `Claude Code reads .claude/settings.json only in a session that starts in <folder>` (« Claude Code ne lit .claude/settings.json que dans une session ouverte dans ce dossier »). Dans une autre session, [rien n’est refusé](hook.md#à-côté-des-règles-dinterdiction).

## Ce qu’il ne fait pas

`init` fait tout ce qu’il peut, puis nomme sur l’erreur standard ce qu’il n’a pu faire et sort avec le code 1 :

- **On n’écrit jamais à travers un lien**, qu’on ne remplace pas non plus, puisque ce à quoi il mène peut servir à d’autres projets. Un fichier ou un dossier qui est un lien est laissé tel qu’il est ; il est nommé quand il lui manque quelque chose. Deux cas ne demandent rien : un `CLAUDE.md` qui mène à `AGENTS.md` et un `AGENTS.md` qui mène à un autre fichier du projet, dans lequel la page est écrite ;
- Un `.claude/settings.json` qui n’est pas du JSON, ou dont les listes n’en sont pas, est laissé tel qu’il est ;
- Un projet nouveau reçoit tout ou rien. Quand un fichier que seul reçoit un projet nouveau ne peut être créé, par exemple `tests/order.rs` là où un fichier se nomme `tests`, `init` supprime chaque fichier qu’il vient de créer et n’en complète aucun : s’il en laissait la moitié, l’exécution suivante prendrait le projet pour un projet qui a du code ;
- La page n’est pas écrite tant qu’une notice est illisible, tant que ses repères<sup>[📚](../lexicon.md#repère "marker")</sup> ne forment pas une paire, ou quand `concepts` ne nomme aucun dossier.

Quand `four-loops.toml` existe et qu’il est illisible, `init` n’écrit rien et [sort avec le code 2](commands.md#codes-de-sortie).

<!-- translates 764972bad09754ab066b09be76e6148732026a78 -->
