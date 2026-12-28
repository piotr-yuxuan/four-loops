# Le journal

Le journal<sup>[📚](../lexicon.md#journal "journal")</sup> est le registre de ce qu’a fait chaque partie de four-loops et de ce qui en est advenu. Le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> le lit avec `four-loops journal` et marque un événement comme juste ou erroné, afin de [savoir si four-loops est utile](../how-to/find-out-whether-it-helps.md).

| Pour savoir | Lire |
|---|---|
| dans quel fichier il est et qui le partage | [Où il se trouve](#où-il-se-trouve) |
| ce que contiennent les clés d’une ligne | [Une ligne](#une-ligne) et [les clés d’une réponse et d’une marque](#les-clés-dune-réponse-et-dune-marque) |
| quels événements sont consignés, et quand | [Ce qui est consigné](#ce-qui-est-consigné) |
| ce qu’affiche `four-loops journal` et ce que contient chaque compte | [Ce que lit le propriétaire](#ce-que-lit-le-propriétaire) |
| comment un événement est marqué | [Une marque](#une-marque), par [son numéro](#le-numéro-dun-événement) |
| comment le fichier est écrit et ce qui en est ignoré | [Comment une ligne est écrite](#comment-une-ligne-est-écrite), [une ligne illisible](#une-ligne-illisible) |

## Où il se trouve

Le journal est le fichier `four-loops/journal.jsonl` du dossier commun du dépôt git, celui qu’affiche `git rev-parse --git-common-dir` : `.git/four-loops/journal.jsonl` dans un clone ordinaire. Il n’est donc jamais validé, les arbres de travail d’un clone le partagent et il demeure quand l’un d’eux est retiré. Un sous-module a le sien. Rien n’est envoyé nulle part.

Hors de git il n’y a pas de journal et rien n’est consigné.

## Une ligne

Chaque événement est une ligne, un objet JSON :

```json
{"at":"2026-12-22T14:03:11Z","what":"remark given","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here."}
{"at":"2026-12-22T14:09:40Z","what":"remark asked","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order"}
{"at":"2026-12-22T14:10:02Z","what":"remark kept","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"The bank calls it so."}
{"at":"2026-12-22T15:20:00Z","what":"claim broken","root":"/home/me/groceries","name":"PaidOnce","concept":"Order","said":"An order is paid at noon, and again at one."}
{"at":"2026-12-22T15:24:30Z","what":"question asked","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"claim PaidOnce"}
{"at":"2026-12-23T08:02:19Z","what":"question answered","choice":"1","recommended":true,"claim":"PaidOnce","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"I would have ordered again by then."}
{"at":"2026-12-23T08:31:07Z","what":"entry accepted","root":"/home/me/groceries","concept":"Order"}
{"at":"2026-12-23T08:31:44Z","what":"claim holds","root":"/home/me/groceries","name":"PaidOnce","concept":"Order"}
{"at":"2026-12-23T18:00:05Z","what":"mark","event":1,"mark":"wrong","said":"The word is the bank's."}
```

Les clés viennent dans cet ordre et une clé sans valeur est omise :

| Clé | Contient |
|---|---|
| `at` | quand, en temps universel, à la seconde |
| `what` | ce qui s’est passé : l’une des valeurs [ci-dessous](#ce-qui-est-consigné) |
| celles d’une seule valeur de `what` | elles la suivent et sont données [ci-dessous](#les-clés-dune-réponse-et-dune-marque) |
| `session` | la session de l’agent, là où elle est connue : celle que [le guichet (*hook*)](hook.md) apprend ou, pour une commande, celle de la variable `CLAUDE_CODE_SESSION_ID`, que Claude Code fixe dans son shell |
| `agent` | le sous-agent, quand c’en est un qui a agi |
| `root` | le chemin absolu du projet, dans son arbre de travail |
| `file` | le fichier, à partir de `root`, avec `/` |
| `line` | la ligne dans ce fichier, à partir de 1 |
| `name` | le nom dont il s’agit : celui du code, de l’assertion ou de la question |
| `word` | le mot que contient le nom, ou le mot demandé |
| `concept` | le concept, par son titre ; clé omise pour une assertion [sur plusieurs concepts](claims.md#les-assertions-entre-concepts) |
| `said` | la remarque, la raison, le contre-exemple ou les mots du propriétaire |

## Ce qui est consigné

Le premier mot de `what` est la partie de l’outil selon laquelle le journal compte.

| `what` | Quand |
|---|---|
| `remark given` | Un agent reçoit [une remarque sur un nom](advice.md#une-remarque-sur-un-nom) qu’il ajoute ; `said` est la remarque. La même remarque, donnée de nouveau au même agent avant d’avoir pris fin, comme lorsque le nom est ôté puis récrit, laisse une autre ligne et n’en reste pas moins une seule remarque : elle [compte](#ce-que-lit-le-propriétaire) une fois. |
| `remark asked` | À la fin de son tour, il est demandé à l’agent de corriger le nom ou de dire pourquoi il reste. |
| `remark mended` | À la fin du tour de l’agent, le nom ne figure plus dans son fichier. |
| `remark kept` | L’agent [a dit pourquoi](advice.md#dire-pourquoi-un-nom-reste) le nom reste ; `said` est la raison. |
| `remark unanswered` | L’agent a été interrogé et a de nouveau terminé son tour : le nom est toujours là et aucune raison n’a été donnée. |
| `word asked` | Quelqu’un [a demandé](advice.md#demander) ce qu’un mot veut dire ; `word` est le mot ou la locution. [Énumérer tous les noms](advice.md#sans-mot) ne demande aucun mot et n’est pas consigné. |
| `claim broken` | [Une assertion](claims.md) est mise en défaut qui ne l’était pas auparavant ; `name` est l’assertion, `said` le contre-exemple. |
| `claim holds` | Une assertion qui avait été mise en défaut tient de nouveau. |
| `question asked` | [Une question](questions.md) est posée au propriétaire, ou une réponse est reprise par `not yet` ; `name` est son identifiant, `concept` son sujet, `said` son origine. |
| `question answered` | Le propriétaire a répondu ; `said` contient ses mots. Une autre réponse à la même question est une autre ligne. |
| `question withdrawn` | La question a été retirée. |
| `entry accepted` | Le propriétaire a accepté le texte d’un concept ; `said` contient ses mots. |
| `entry declined` | Le propriétaire l’a décliné ; `said` contient ses mots. |
| `wall crossed` | Une importation franchit [une cloison](walls.md) qu’elle ne franchissait pas auparavant ; `name` est ce qui est importé et `concept` celui dont le dossier contient le fichier ou, pour un fichier du dossier partagé, celui qui est importé. |
| `wall mended` | Un franchissement a disparu. |
| `mark` | Le propriétaire a marqué un événement ; `said` contient ses mots. |

`remark mended`, `remark kept` et `remark unanswered` mettent fin à une remarque<sup>[📚](../lexicon.md#remarque "remark")</sup>. Chaque remarque qui prend fin a une ligne à elle, même quand une seule raison met fin à plusieurs. Tout ce qui suit une remarque répète les clés qui la désignent, `agent`, `root`, `file`, `line`, `name`, `word` et `concept` ; sa `session` est celle de la remarque, hormis pour `remark kept`, qui donne celle de qui a dit pourquoi.

`four-loops check` consigne une assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> et une importation quand elles changent et non chaque fois qu’elle s’exécute : une assertion qui reste en défaut trois jours durant, tandis que le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> s’exécute cinquante fois, est un seul événement. Ce qui a changé se déduit de la dernière ligne sur cette assertion, ou sur cette importation dans ce fichier, dans le même arbre de travail. Une assertion mise en défaut dans deux arbres de travail fait donc deux événements, que [les comptes](#ce-que-lit-le-propriétaire) prennent pour une seule mise en défaut.

Quand le journal ne peut être écrit, quiconque fait ce qui est consigné poursuit sans un mot : le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup>, `ask`, `check`, `question`, `accept` et `decline`.

### Les clés d’une réponse et d’une marque

| `what` | Clé | Contient |
|---|---|---|
| `question answered` | `choice` | `"1"`, `"2"` ou `"neither"` |
| | `recommended` | si le choix est l’issue qui était recommandée ; omise quand aucune ne l’était |
| | `replaced` | `true` quand le choix en a remplacé un autre une fois la recommandation montrée, sinon omise |
| | `relayed` | `true` quand un agent a enregistré ce que le propriétaire a dit dans la conversation, sinon omise |
| | `claim` | l’assertion dont la mise en défaut a soulevé la question, là où il y en a une |
| `mark` | `event` | le [numéro](#le-numéro-dun-événement) de l’événement qui est marqué |
| | `mark` | `"right"` (juste) ou `"wrong"` (erroné) |

## Comment une ligne est écrite

Une ligne est ajoutée entière, en une seule écriture, afin que plusieurs sessions puissent écrire à la fois sans rien perdre. Le dossier et le fichier sont créés quand ils manquent. Le saut de ligne vient avant la ligne et non après elle : une ligne coupée court, comme par un disque plein, reste alors seule et l’événement suivant ne s’y joint pas. Le fichier commence donc par une ligne vide et ne finit pas par un saut de ligne. Le fichier n’est jamais récrit depuis son début : aucun événement n’est changé ni retiré.

## Une ligne illisible

Une ligne illisible est ignorée et reste dans le fichier : une ligne qui a été coupée court, ou une ligne qu’une autre version de four-loops a écrite avec une valeur de `what` que celle-ci ne connaît pas, telle que `remark dropped`, qu’une version antérieure écrivait d’une remarque sur une modification qui n’avait jamais été faite : cette remarque paraît alors ouverte. `four-loops journal` dit combien il y a de lignes illisibles. Une clé inconnue est ignorée aussi et sa ligne compte.

## Le numéro d’un événement

Le numéro d’un événement est le rang de sa ligne depuis le début du fichier, à partir de 1. Les lignes vides n’ont pas de rang ; toute autre ligne en a un, y compris une marque et une ligne illisible. Comme les lignes ne sont jamais ajoutées qu’à la fin, un numéro ne change jamais.

## Une marque

Une marque est une ligne comme une autre, qui nomme son événement par le numéro. C’est la dernière marque sur un événement qui compte. Une marque sur un numéro qui n’est celui d’aucun événement, tel celui d’une autre marque, ne compte pour rien.

`four-loops journal mark <number> <right|wrong> [<words>]` marque un événement et le montre avec sa marque. Cette commande est au propriétaire : elle exige un terminal et [le guichet](hook.md#ce-qui-est-refusé-à-une-commande-de-shell) la refuse à un agent. Elle sort avec le code 1, la raison sur l’erreur standard, pour un numéro qui n’est celui d’aucun événement, hors de git et quand le journal ne peut être lu ou écrit.

## Ce que lit le propriétaire

`four-loops journal` affiche les comptes, puis les vingt derniers événements, du dépôt git où se trouve le dossier courant. Celui-ci n’est pas nécessairement un projet de four-loops. Pour les lignes ci-dessus, elle affiche :

```text
since 2026-12-22: 8 events
remarks: 1 given, 0 mended, 1 kept, 0 unanswered, 0 open; you marked 1: 0 right, 1 wrong
words: 0 asked
claims: 1 broken, 1 holding again; since they broke, 1 had the question answered, 1 the entry accepted
questions: 1 asked, 1 answered, 0 withdrawn, 0 open; 1 of 1 took the recommendation, 0 after seeing it
entries: 1 accepted, 0 declined
walls: 0 crossed, 0 mended
1  2026-12-22T14:03:11Z  remark given  TransactionManager (transaction, Order)  src/basket/checkout.py  wrong: The word is the bank's.
3  2026-12-22T14:10:02Z  remark kept  TransactionManager (transaction, Order)  src/basket/checkout.py
4  2026-12-22T15:20:00Z  claim broken  PaidOnce  -
5  2026-12-22T15:24:30Z  question asked  order-paid-once  -
6  2026-12-23T08:02:19Z  question answered  order-paid-once  -
7  2026-12-23T08:31:07Z  entry accepted  Order  -
8  2026-12-23T08:31:44Z  claim holds  PaidOnce  -
```

- **La première ligne** donne le jour du premier événement et le nombre d’événements, marques non comprises. Quand des lignes sont illisibles, elle finit par leur nombre : `since 2026-12-22: 8 events; not read: 2 lines`. Sans aucun événement, elle est `no event yet` et rien ne la suit, hormis les lignes illisibles, comme dans `no event yet; not read: 2 lines`.
- **Une ligne pour chaque partie**, y compris celles qui n’ont jamais parlé. Quand le propriétaire a marqué des événements de cette partie, la ligne finit par combien il en a marqué, et comment. Un événement marqué deux fois compte une fois.
- **Les vingt derniers événements**, le plus ancien en premier : le numéro, `at`, `what`, le nom ou, à défaut, le mot ou sinon le concept<sup>[📚](../lexicon.md#concept "concept")</sup>, le fichier, et la marque avec les mots du propriétaire. Après le nom sur lequel porte une remarque viennent, entre parenthèses, le mot qu’il contient et le concept qui évite ou possède ce mot. Un `-` tient lieu d’un sujet ou d’un fichier absent. Un `remark asked` est omis, puisqu’il ne dit rien qui soit à juger, et son numéro est sauté. Ce qui a été dit n’est pas montré : la ligne du fichier le contient, sous `said`.

| Partie | Ce que disent ses comptes |
|---|---|
| `remarks` | Les remarques données et comment chacune a pris fin. *Open* (ouvertes) sont celles qui n’ont pas pris fin : le tour continue, ou il a été interrompu, ou l’arbre de travail a disparu. Le fichier dit qu’un agent a été interrogé sur une remarque ; cela ne figure ni dans les comptes ni dans la liste. |
| `words` | Les mots demandés. |
| `claims` | Combien de fois une assertion a été mise en défaut et combien de fois l’une d’elles a tenu de nouveau. Puis, de ces mises en défaut, après combien la question que l’assertion a soulevée a reçu une réponse et après combien une notice du même concept a été acceptée. Cette seconde moitié est omise quand aucune assertion n’a été mise en défaut. |
| `questions` | Chaque question une fois, selon son identifiant et la dernière chose qui lui est arrivée : *open* (ouverte) quand elle a été posée et rien de plus. Puis, des réponses à une question qui avait une recommandation, combien l’ont choisie et combien de celles-ci en ont remplacé une autre une fois la recommandation vue du propriétaire. Cette seconde moitié est omise quand il n’y a pas de telle réponse. |
| `entries` | Les notices acceptées et les propositions déclinées. |
| `walls` | Les franchissements qui sont apparus et ceux qui ont disparu. |

La mise en défaut d’une assertion, ou le franchissement d’une cloison<sup>[📚](../lexicon.md#cloison "wall")</sup> par une importation dans un fichier, compte une fois, quel que soit le nombre d’arbres de travail où un contrôle la trouve : depuis le premier événement qui le dit jusqu’à ce qu’un contrôle trouve, dans l’un quelconque de ces arbres, que l’assertion tient de nouveau ou que le franchissement a disparu. Celle qui est réparée dans un arbre de travail compte donc de nouveau quand un nouvel arbre, créé avant que le changement n’ait atteint sa branche, la trouve encore une fois. Un contrôle dans un arbre de travail où aucun n’avait trouvé la mise en défaut ne consigne rien et n’y met pas fin.

Il est deux choses que les comptes ne savent pas distinguer :

- **Deux projets d’un même dépôt**, chacun avec son propre `four-loops.toml`, sont comptés ensemble. Une assertion, une importation ou une question qui a les mêmes noms dans l’un et dans l’autre compte pour une seule : une mise en défaut de `PaidOnce`, d’un concept *Order*, la commande, dans l’un puis dans l’autre est une seule mise en défaut.
- **Une mise en défaut laissée dans un arbre de travail que l’on jette** n’y est jamais réparée. Quand la même assertion est de nouveau mise en défaut, des semaines plus tard et pour une autre raison, la seconde est prise pour la première et n’ajoute rien au compte. Il en va ainsi jusqu’à ce que l’assertion soit réparée dans un arbre de travail où un contrôle l’a trouvée en défaut. Il en est de même d’un franchissement.

Hors de git, elle affiche `no journal: this folder is in no git repository`, avec le code 0.

<!-- translates b4e98725305a1505bd9ebfae727c480fe429b300 -->
