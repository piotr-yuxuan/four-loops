# La page des mots

La page des mots donne à chaque agent les mots du projet avant qu’il n’écrive. Elle se trouve à la racine du projet, dans `AGENTS.md`, que les agents lisent au début de chaque session, ou dans [un autre fichier](#dans-un-autre-fichier). `four-loops page` l’écrit d’après les [notices](entry.md), en même temps que deux autres choses :

```mermaid
flowchart LR
  entry["CONCEPT.md<br/>de chaque concept"]
  entry -->|"en une ligne"| page["la page,<br/>dans AGENTS.md"]
  entry -->|"importé en entier"| folder["CLAUDE.md,<br/>à côté de la notice"]
  entry -->|"par son dossier"| walls["les cloisons, pour<br/>import-linter"]
  page --> every["chaque agent,<br/>dès qu’il commence"]
  folder --> there["un agent qui<br/>y ouvre un fichier"]
  walls --> server["un serveur sans<br/>four-loops"]
```

Les [cloisons pour import-linter](walls.md#les-cloisons-sur-un-serveur-sans-four-loops) sont destinées à un projet en Python.

`four-loops check` compare chacune de ces choses à ce que `four-loops page` écrirait. La page ne se modifie pas à la main. Un projet [sans cloisons](#la-page-dun-projet-sans-cloisons) ne reçoit que la page.

| Pour savoir | Lire |
|---|---|
| dans quel fichier et entre quels repères se trouve la page | [Où se trouve la page](#où-se-trouve-la-page) |
| ce qu’elle dit à un agent de faire | [L’ouverture](#louverture) et [la page d’un projet sans cloisons](#la-page-dun-projet-sans-cloisons) |
| ce qu’elle dit d’un concept | [La ligne d’un concept](#la-ligne-dun-concept) et [celle d’un concept qui n’est que proposé](#la-ligne-dun-concept-qui-nest-que-proposé) |
| ce que contient le `CLAUDE.md` du dossier d’un concept | [Le fichier d’un dossier](#le-fichier-dun-dossier) |
| quand `check` trouve que ces choses ne sont plus à jour | [Ce qui n’est plus à jour](#ce-qui-nest-plus-à-jour) |

## Où se trouve la page

La page se trouve entre deux repères<sup>[📚](../lexicon.md#repère "marker")</sup>, chacun seul sur sa ligne :

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
...
<!-- /four-loops:page -->
```

Le repère ouvrant est une ligne qui commence par `<!-- four-loops:page`, quelle qu’en soit la suite. Le repère fermant est la ligne `<!-- /four-loops:page -->`.

| `AGENTS.md` | Ce que fait `four-loops page` |
|---|---|
| contient une seule paire de repères | écrit la page à sa place, repères compris ; tout autre octet demeure tel qu’il était |
| ne contient aucun repère | ajoute la page à la fin, après une ligne vide |
| n’existe pas | le crée, avec la page seule |
| est un lien vers un autre fichier du projet | fait de même dans ce fichier ; le lien demeure |
| est un lien qui mène hors du projet, ou nulle part | n’écrit rien, puisque d’autres projets peuvent lire ce à quoi il mène ; `check` signale une erreur, jusqu’à ce qu’un fichier ait pris sa place |
| contient un repère sans l’autre, ou plus d’une paire | n’écrit rien et indique la ligne du repère mal placé ; `check` signale une erreur |

### Dans un autre fichier

[Les réglages](settings.md) peuvent nommer un autre fichier pour la page, par exemple `page = "CLAUDE.local.md"`, que Claude Code lit et que l’on ne confie pas à git. Tout ce que le tableau dit d’`AGENTS.md` vaut alors pour ce fichier. four-loops y écrit la page et n’écrit rien dans `AGENTS.md` ; [`init`](template.md) n’ajoute à `CLAUDE.md` aucune importation de ce fichier : à celui qui le nomme de veiller à ce que les agents le lisent.

Les lignes qu’une page antérieure a laissées dans `AGENTS.md` sont une erreur aux yeux du contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>, puisque les agents continuent de les lire et que rien ne les récrit plus :

```text
error: page: AGENTS.md still holds a page, while four-loops.toml names CLAUDE.local.md for it: take out all that stands from one marker to the other, which agents go on reading
```

Le contrôle ne les cherche que dans `AGENTS.md`. Une page laissée dans un fichier que les réglages nommaient auparavant, c’est à vous de l’ôter.

### Quand rien n’est écrit

Quand un `CONCEPT.md` est illisible, `four-loops page` n’écrit rien du tout et dit ce qui n’y va pas. `check` compare alors toutes les lignes, hormis celle de ce concept, et le fichier de chaque dossier, hormis le sien.

## L’ouverture

La page s’ouvre sur l’usage qu’un agent fait des mots :

- Employer chacun d’eux dans le sens qu’il a ici ;
- Avant d’ajouter du code, chercher le concept<sup>[📚](../lexicon.md#concept "concept")</sup> qui porte déjà l’idée ;
- [Demander ce qu’un mot veut dire](advice.md#demander) avant de l’employer dans le nom d’un type ou d’une fonction ;
- Respecter [les cloisons](walls.md) ;
- Proposer le changement d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> au lieu de le faire et, quand une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> s’y trouve déjà, partir d’elle ;
- Lancer `four-loops check` avant chaque commit.

Les dossiers qu’elle nomme, celui des synchronisations<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup> et celui des valeurs partagées, viennent des [réglages](settings.md). Sa dernière phrase, `The concepts, each with its folder:` (« Les concepts, chacun avec son dossier : »), n’y figure que si une ligne la suit.

## La page d’un projet sans cloisons

Quand [les réglages](settings.md) ne nomment aucun dossier pour les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>, nul code ne se trouve à côté d’une notice. La page ne dit alors pas où placer le code ; ce qu’un concept est seul à faire y suit `Done by it alone:` (« Ne revient qu’à lui : »). La voici tout entière, pour un projet dont les notices sont sous `docs/words/` :

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
## The words of this project

Each word below names one idea of this project. Its entry, the `CONCEPT.md` in the folder named beside it, says
what it means.

- Use each word for what it means here, in names, comments and conversation. For a word to avoid, say what
  stands beside it.
- Before you name a type or a function after one of them, or change what it does, read its entry.
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
- Where `four-loops` is installed, `four-loops ask <word>` says what a word means here and which names hold it.
- Only whoever answers for the words, whom `docs/words/README.md` names, changes an entry. To propose a change, write
  the whole new text to `CONCEPT.proposed.md` in the same folder, and tell them. Where such a file is there
  already, go on from it.

The words, each with the folder of its entry:

- **Pantry** (`docs/words/pantry/`): know what is at home, so that nothing is bought twice. Avoid: stock (say pantry). Done by it alone: deciding what is at home.
<!-- /four-loops:page -->
```

four-loops n’écrit pas ce `README.md`, qui appartient au projet : [le guide](../how-to/take-the-words-alone.md) en donne un à copier et `check` note son absence. four-loops n’écrit pas non plus de `CLAUDE.md` à côté d’une notice, puisque nul agent ne travaille dans ce dossier.

## La ligne d’un concept

Après l’ouverture vient une ligne pour chaque concept qui a un `CONCEPT.md`, dans l’ordre des dossiers :

```markdown
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: transaction (say payment), purchase (say order), status (say payment, once the order is paid). Done only there: deciding whether an order is paid.
```

| Partie | Vient de |
|---|---|
| Le nom | le titre de la notice |
| Le dossier | l’endroit où se trouve la notice, à partir de la racine du projet |
| Ce à quoi il sert | la première phrase de *Purpose* (le but), qui s’achève au premier point, point d’interrogation ou point d’exclamation que suit une espace ou la fin, hormis celui de `e.g.` ou de `i.e.` |
| `Avoid:` | *Words to avoid* (les mots à éviter), dans leur ordre ; omis quand il n’y en a aucun |
| `Done only there:` | *Done here and nowhere else* (ce qui se fait ici et nulle part ailleurs), en entier |

Chaque texte est ramené à une seule ligne et sa première lettre, à la minuscule, sauf quand le premier mot contient une autre capitale, comme `SQL`.

Un mot à éviter est suivi, entre parenthèses, de ce qu’il faut dire à sa place et de la note, quand la notice en donne : `purchase (say order)`, `status (say payment, once the order is paid)`, `rule (a claim is to be broken, not obeyed)`, ou `layer` seul.

## La ligne d’un concept qui n’est que proposé

Un concept dont le dossier contient un `CONCEPT.proposed.md` et point de `CONCEPT.md` vient après tous les autres, dans l’ordre des dossiers lui aussi. Sa ligne donne son nom et son dossier, afin que personne ne donne à l’idée un second nom ou une seconde place pendant que la proposition attend :

```markdown
- **Refund** (`src/refund/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.
```

Elle ne dit rien du contenu de ce texte, qui n’est pas encore celui du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>. La ligne ne dure qu’autant que la proposition : mettez dans un même commit la page et les propositions qu’elle nomme, comme le fait [la ligne que donne `accept`](acceptance.md#accept), et lancez `four-loops page` après en avoir supprimé une. Dans un clone qui a la page sans la proposition, `check` signale une erreur. Une proposition qui change une notice ne change rien à la page avant d’être acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup>.

## Le fichier d’un dossier

Le `CLAUDE.md` du dossier de chaque concept importe la notice, de sorte qu’un agent l’a tout entière sous les yeux quand il y ouvre un fichier ; un concept qui n’est que proposé n’en a pas encore. Là où ce fichier manque, `four-loops page` en écrit un de deux lignes, un commentaire qui en nomme l’auteur et l’importation :

```markdown
<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in CONCEPT.md. -->
@CONCEPT.md
```

Un `CLAUDE.md` que quelqu’un a écrit conserve son texte. Il est à jour quand l’une de ses lignes est `@CONCEPT.md` et rien d’autre ; quand cette ligne manque, `four-loops page` l’ajoute à la fin.

four-loops ne remplace jamais un `CLAUDE.md` qui est un lien, ou qui se trouve sous un dossier qui en est un ; il n’écrit jamais non plus dans ce à quoi mène le lien. Quand la ligne y manque, `four-loops page` n’écrit rien et `check` signale une erreur qui nomme le lien, jusqu’à ce qu’un fichier ou un dossier ait pris sa place :

```text
error: page: src/order/CLAUDE.md is a link, and it lacks what four-loops needs there. Put a file or a folder in its place
```

## Ce qui n’est plus à jour

`four-loops check` compare la page ligne à ligne :

- L’ouverture, les repères et l’ordre des lignes doivent être ceux que `four-loops page` écrirait ;
- Il en va de même de la ligne de chaque concept : elle n’est plus à jour quand elle diffère, quand elle manque et quand elle survit à un concept disparu.

```text
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
```

Quand git ignore le fichier, ni l’une ni l’autre de ces lignes ne parle de commit.

Quand la notice d’un concept attend le propriétaire, parce qu’elle est nouvelle, seulement proposée, modifiée sur place ou disparue, il se peut que la ligne de ce concept et le fichier de son dossier ne soient plus à jour. Une seule note vaut pour tous ces fichiers et ne fait rien échouer ; mais un concept dont la proposition est illisible [n’attend encore personne](acceptance.md#où-en-est-un-concept). Tout le reste, s’il n’est plus à jour, est une erreur, que `four-loops page` répare. Pour un concept qui attend, une ligne modifiée à la main ne se distingue pas d’une ligne en attente, puisque four-loops ne conserve que les empreintes<sup>[📚](../lexicon.md#empreinte "digest")</sup> du texte accepté.

Tant qu’une ligne de `check` nomme un lien, `four-loops page` n’écrit aucun de ces fichiers, quoi que disent les autres lignes, jusqu’à ce qu’un fichier ou un dossier ait pris la place du lien.

<!-- translates 68d73d39d2d1a3d027b6dde0632c7d080192d654 -->
