# Commandes

`four-loops <command> [options]`. Une commande s’applique au projet du dossier courant ([où est le projet](settings.md#où-est-le-projet)) ; `init` fait du dossier courant un projet. `four-loops --help` énumère les commandes, `four-loops <command> --help` donne les options de l’une d’elles et `four-loops --version` la version.

| Commande | Effet | Décrite dans |
|---|---|---|
| `init <rust\|python\|clojure>` | Donne au dossier courant, projet neuf ou projet qui a du code, tout ce dont four-loops a besoin. | [le gabarit](template.md) |
| `check [--fresh]` | Dit ce qui ne va pas dans les concepts du projet et ce qui attend le propriétaire. `--fresh` demande de nouveau à Alloy ce que le cache sait déjà. | [ci-dessous](#check) |
| `ask [<word or phrase>]` | Dit ce qu’un mot veut dire ici et quels noms du code le contiennent ; sans mot, énumère tous les noms. | [conseils sur les noms](advice.md#demander) |
| `keep <name> '<why>'` | Dit pourquoi l’on garde un nom qui a fait l’objet d’une remarque. | [conseils sur les noms](advice.md#dire-pourquoi-un-nom-reste) |
| `page` | Récrit ce qui est tiré des notices : la page des mots, le fichier du dossier de chaque concept, la configuration des cloisons. | [ci-dessous](#page) |
| `accept [<concept>]` | Montre au propriétaire ce qui l’attend, ou un seul concept, et reçoit pour réponse `yes` ou `no`. | [acceptation](acceptance.md#accept) |
| `decline <concept>` | Retire, pour le propriétaire, la proposition d’un concept. | [acceptation](acceptance.md#decline) |
| `question ask <id> [--claim <concept>.<claim>]` | Pose au propriétaire une question, lue sur l’entrée standard ou portant sur une assertion mise en défaut. | [questions](questions.md#poser-une-question) |
| `question show [<id>]` | Montre une question, ou chacune de celles qui attendent le propriétaire, sans sa recommandation tant qu’elle n’a pas reçu de réponse. | [questions](questions.md#show) |
| `question answer <id> [--choice <choice> [--words <words>]]` | Recueille la réponse du propriétaire ou, avec `--choice`, enregistre ce qu’il a dit dans la conversation. | [questions](questions.md#answer) |
| `question withdraw <id>` | Retire une question qui n’a plus d’objet. | [questions](questions.md#withdraw) |
| `journal` | Montre au propriétaire ce qu’a fait chaque partie de four-loops et ce qui en est advenu. | [le journal](journal.md#ce-que-lit-le-propriétaire) |
| `journal mark <number> <right\|wrong> [<words>]` | Marque un événement comme juste ou erroné, pour le propriétaire. | [le journal](journal.md#une-marque) |
| `hook claude` | Répond aux guichets (*hooks*) de Claude Code, après avoir lu un seul événement, en JSON, sur l’entrée standard. | [le guichet](hook.md) |

Quatre d’entre elles n’appartiennent qu’au propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>, exigent un terminal et refusent de s’exécuter sans lui : `accept`, `decline`, `journal mark` et `question answer` sans `--choice`. Il en va de même de `question withdraw`, pour une question qui contient une réponse ou dont le fichier est illisible.

## Les fichiers que chacune écrit

Les chemins partent de la racine du projet. Une commande qui ne figure pas ici n’écrit rien dans le projet.

| Commande | Écrit | Retire |
|---|---|---|
| `init` | [les fichiers du gabarit](template.md#les-fichiers), aucun à la place d’un autre | |
| `page` | `AGENTS.md` ou [le fichier que nomment les réglages](page.md#dans-un-autre-fichier), le `CLAUDE.md` du dossier de chaque concept, `.four-loops/walls/` | |
| `accept` | `CONCEPT.md` et `CONCEPT.als` d’après leurs propositions, `.four-loops/accepted/`, le jour où une réponse a été suivie et tout ce qu’écrit `page` | les propositions acceptées ou déclinées ; l’enregistrement d’un concept qui a disparu, l’ancien d’un concept qu’une proposition renomme et la copie d’un enregistrement |
| `decline` | pour un concept qui n’était que proposé, tout ce qu’écrit `page` | les propositions du concept |
| `question ask`, `question answer` | `.four-loops/questions/<id>.toml` | |
| `question withdraw` | | ce fichier |
| `hook claude` | ce fichier aussi, quand le propriétaire répond dans [la boîte de dialogue de Claude](questions.md#dans-la-boîte-de-dialogue-de-claude), `AskUserQuestion` | |

`ask`, `keep`, `check`, `accept`, `decline`, `journal mark`, `hook` et les commandes de `question`, hormis `show`, consignent aussi [ce qui s’est passé](journal.md#ce-qui-est-consigné) dans le journal<sup>[📚](../lexicon.md#journal "journal")</sup>, lequel se trouve dans le dossier propre à git et non dans l’arborescence du projet.

`check`, `accept` et `question ask --claim` peuvent interroger Alloy, dont les verdicts sont conservés hors du projet, dans [le cache de l’utilisateur](environment.md).

## Codes de sortie

| Code | Sens |
|---|---|
| 0 | Le contrôle a réussi, ou la commande a fait son office, même si quelque chose attend le propriétaire. |
| 1 | Le contrôle a trouvé une erreur, ou une commande a refusé ce qu’on lui demandait. |
| 2 | La commande ne peut s’exécuter : pas de `four-loops.toml`, des réglages illisibles, un nom que rien ne porte ou des arguments illisibles. La raison paraît sur l’erreur standard et la sortie standard reste vide, hormis ce qu’`accept`, `decline` ou `question answer` ont montré au propriétaire avant l’erreur. |
| 3 | Indécis : `check` n’a trouvé aucune erreur, mais certaines assertions n’ont [pas de verdict](claims.md#pas-de-verdict). |

Une erreur l’emporte : quand il y a des erreurs et des assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> sans verdict, le code est 1. Seule `hook` ne sort jamais avec le code 2 ([la réponse](hook.md#la-réponse)).

Qui lit la sortie peut s’arrêter avant la fin, comme dans `four-loops ask | head -2` : le reste est perdu sans un mot, la commande achève son travail et son code n’en change pas. Toute autre erreur d’écriture, telle celle d’un disque plein, l’arrête.

## check

`four-loops check` lit la [notice](entry.md) de chaque concept<sup>[📚](../lexicon.md#concept "concept")</sup>, trouve les concepts qui ont un même nom, compare chaque concept avec ce que le propriétaire en a [accepté](acceptance.md), compare [la page](page.md) et les fichiers qui l’accompagnent avec les notices<sup>[📚](../lexicon.md#notice "entry")</sup>, trouve les importations qui franchissent [une cloison](walls.md) et celles qui en [franchiront](walls.md#ce-qui-franchira-une-cloison) une, contrôle les [assertions](claims.md) de chaque concept qui en a et celles qui portent [sur plusieurs concepts](claims.md#les-assertions-entre-concepts), et cherche les [questions](questions.md) dont il reste quelque chose. Elle n’écrit rien dans l’arborescence ; dans le dossier propre à git, [le journal](journal.md#ce-qui-est-consigné) reçoit une ligne pour chaque assertion ou importation qui a changé depuis. Quand une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> attend, la commande lit la notice et les assertions telles qu’elles sont proposées, la page et les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup> telles qu’elles sont sans la proposition.

```mermaid
flowchart LR
  subgraph order["trouvé et dit, dans cet ordre"]
    direction LR
    entry --> acceptance --> page --> wall --> claim --> question
  end
  order -->|"une erreur"| failed["failed, échec : code 1"]
  order -->|"aucune erreur et une<br/>assertion sans verdict"| undecided["undecided, indécis : code 3"]
  order -->|"ni l’une ni l’autre,<br/>même si quelque chose<br/>attend le propriétaire"| passed["passed, réussi : code 0"]
```

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
awaiting the owner: acceptance: Delivery was never accepted
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
error: claim: src/pantry/CONCEPT.als:7: not vacuous: put: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run put expect 0` says so
claims: 16 of 17 checks passed in 469 ms
walls: 7 files and 5 imports read, 1 file in no concept's folder: src/main.rs
failed: 3 errors; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

Elle affiche, dans cet ordre :

1. Une ligne par constat, `<level>: <area>: <message>`. Le niveau est `error`, qui fait échouer le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>, `awaiting the owner` (en attente du propriétaire) ou `note` ; aucun de ces deux derniers ne le fait échouer. Le domaine est `entry`, `acceptance`, `page`, `wall`, `claim` ou `question`. Un message qui porte sur un fichier le nomme par son chemin depuis la racine du projet, avec sa ligne quand il en a une. Le cas d’[une assertion mise en défaut](claims.md#une-assertion-mise-en-défaut) suit sa ligne, sur des lignes qui commencent par deux espaces. Un caractère qui pourrait cacher un texte est [affiché sous sa forme échappée](acceptance.md#accept).
2. Une ligne sur l’ensemble des assertions : le nombre de [vérifications](claims.md#les-vérifications) qui ont réussi et les millisecondes qu’Alloy y a consacrées, celles d’un [contrôle antérieur](claims.md#le-cache) comprises. Quand Alloy n’a rien eu à revérifier, la ligne ne donne aucun temps. Avec `--fresh` suivent le solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> et la version d’Alloy, dont ce temps dépend : `minisat with optimised natives, Alloy 6.2.0.202501090817`. Elle dit `claims: none` quand il n’y en a aucune et `claims: not checked: whether the sentences of each text hold together is not known` quand Alloy n’a donné aucun verdict.
3. Une ligne sur les cloisons, [les comptes](walls.md#les-comptes) de ce qui a été lu, ou `walls: none, since four-loops.toml names no folder for them` dans un projet [sans cloisons](settings.md#des-mots-sans-cloisons).
4. La dernière ligne : `passed`, `failed:` avec le nombre d’erreurs, ou `undecided:` avec le nombre de concepts dont quelque assertion n’a pas de verdict, où `TIES.als` compte pour un concept de plus. Quand rien n’attend le propriétaire, un contrôle qui réussit le dit : `passed; nothing awaits the owner`. Quand quelque chose l’attend, la ligne dit ensuite combien, puis donne les commandes qui y répondent, dans l’ordre où il faut les lancer : `accept`, quand un concept attend, et `question answer` avec la première question, quand une question attend. La première commande est entière et se lance depuis n’importe quel dossier. `accept` vient d’abord, à moins qu’une question ne soit ouverte sur un concept qui attend : la première question de cette sorte la précède alors, puisque la réponse peut changer le texte à accepter<sup>[📚](../lexicon.md#accepter "accept")</sup>. Une question porte sur un concept quand son sujet le nomme [comme le fait `accept`](acceptance.md#accept). Une assertion mise en défaut n’entre pas dans ce compte : c’est sa question qui y entre.

Quand un concept attend et qu’une question est ouverte à son sujet, la dernière ligne est :

```console
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer one-pantry`, then `four-loops accept`
```

## page

`four-loops page` écrit [la page](page.md), le `CLAUDE.md` du dossier de chaque concept et [la configuration des cloisons](walls.md#les-cloisons-sur-un-serveur-sans-four-loops), puis affiche une ligne pour chaque fichier qu’elle a changé et, à la suite, ce qu’il faut faire de ces fichiers. Dans un projet [sans cloisons](settings.md#des-mots-sans-cloisons), elle n’écrit que la page.

```console
$ four-loops page
written: AGENTS.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
```

Quand git ignore tous les fichiers qu’elle a écrits, elle ne parle pas de commit. Elle ne touche pas à un fichier qui est à jour ; quand tous le sont, elle le dit. `four-loops accept` agit de la sorte après chaque acceptation. Il en va de même quand le propriétaire décline un concept qui n’était que proposé.

Elle n’écrit rien du tout, dit pourquoi et sort avec le code 1 quand un `CONCEPT.md` est illisible, quand les repères<sup>[📚](../lexicon.md#repère "marker")</sup> de la page [ne forment pas une seule paire](page.md#où-se-trouve-la-page) ou quand un fichier qu’elle écrirait est un lien ou se trouve dans un dossier qui en est un : ce à quoi mène un lien peut servir à d’autres projets. Un `AGENTS.md` qui mène à un autre fichier du projet [n’est pas dans ce cas](page.md#où-se-trouve-la-page).

<!-- translates d4f6b49906b107296c2e3b5dc90112af7a805bf1 -->
