# Le guichet

Le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*) est la commande `four-loops hook claude`, par laquelle four-loops répond à Claude Code pendant qu’un agent travaille. À chaque événement, il lit un objet JSON sur l’entrée standard et [en rend un sur la sortie standard](#la-réponse), ou ne rend rien.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/the-hook-dark.svg">
  <img alt="Claude Code annonce au guichet : une modification ou une commande de shell, refusée si elle revient au propriétaire ; une modification faite, après quoi l’agent apprend ce que les mots d’un nouveau nom veulent dire ici ; une boîte de dialogue sur une question, où le guichet montre au propriétaire le cas et ses deux issues ; le choix du propriétaire, dont la réponse est conservée ; le début des sous-agents Explore et Plan, qui reçoivent la page des mots ; et la fin d’un tour, où l’agent est interrogé une fois sur chaque nom qui demeure." src="../diagrams/the-hook-light.svg">
</picture>

## Les événements

| `hook_event_name` | Champs lus | Réponse |
|---|---|---|
| `PreToolUse` | `tool_name`, `tool_input`, `cwd` | un refus, [d’une modification](#ce-que-le-guichet-refuse-à-un-outil-de-modification), [d’une commande de shell](#ce-que-le-guichet-refuse-à-une-commande-de-shell) ou [de l’appel par lequel un agent répond](#la-fin-dun-tour) ; [une question](#une-question-que-pose-un-agent) ; ou le silence |
| `PostToolUse` | `tool_name`, `tool_input.file_path`, `tool_response.originalFile`, `cwd` | un contexte ([ci-dessous](#ce-que-le-guichet-dit-à-un-outil-de-modification)), ou le silence |
| `PostToolUse` d’`AskUserQuestion` | `tool_input.questions`, `tool_response.answers`, `session_id`, `cwd` | un avis ou un contexte ([ci-dessous](#une-question-que-pose-un-agent)), ou le silence |
| `SubagentStart` | `agent_type`, `cwd` | la page des mots, pour `Explore` et `Plan` ([ci-dessous](#la-page-donnée-à-un-sous-agent)) |
| `Stop` | `session_id`, `cwd` | une demande, qui retient l’agent au travail ([ci-dessous](#la-fin-dun-tour)), ou le silence |
| `SubagentStop` | `session_id`, `agent_id`, `cwd` | la même, pour le sous-agent |
| tout autre, dont `SessionStart` | aucun | le silence |

Le projet est celui du fichier modifié ou, pour une commande de shell, une boîte de dialogue et un sous-agent, celui de `cwd` ou, quand ce champ est absent, du dossier même du processus ([où est le projet](settings.md#où-est-le-projet)). `PostToolUse` lit aussi `session_id` et `agent_id`, pour [le journal](journal.md) : il conserve chaque remarque<sup>[📚](../lexicon.md#remarque "remark")</sup> faite à un agent. Dans un dossier qui n’appartient à aucun projet de four-loops, le guichet garde toujours le silence.

| Pour | Le guichet lit, outre l’événement |
|---|---|
| refuser une modification ou une commande de shell | `four-loops.toml` seul |
| dire ce qu’un nom veut dire | le même, le fichier modifié et, seulement quand la modification a ajouté un nom, les notices |
| poser une question dans une boîte de dialogue et en conserver la réponse | les réglages, les notices et les questions |
| donner la page à un sous-agent | les réglages et le fichier qui contient la page |
| interroger l’agent à la fin d’un tour | [le journal](journal.md) et les fichiers qu’il nomme |

Il ne lance jamais ni Java ni git.

## Ce que le guichet refuse à un outil de modification

Le fichier est le `tool_input.file_path` d’un `Edit` ou d’un `Write`. `NotebookEdit` ne modifie que des carnets, qui ne sont jamais l’un des fichiers ci-dessous ; le guichet n’en dit rien.

| Fichier | Décision |
|---|---|
| un `CONCEPT.md` ou un `CONCEPT.als` dans n’importe quel dossier sous le dossier `concepts` des [réglages](settings.md#quels-dossiers-sont-des-concepts), mais non dans ce dossier même | refusé : la raison nomme la proposition à écrire à la place, telle que `src/order/CONCEPT.proposed.md`, et la commande par laquelle le propriétaire l’accepte |
| tout ce que contient un dossier `.four-loops/` | refusé : seul four-loops y écrit ; la raison nomme `four-loops question`, qui sert à poser une question et à en retirer une pour la poser de nouveau |
| tout le reste : une proposition, un `CONCEPT.md` situé ailleurs, le code | non refusé |

C’est le nom du fichier et sa place qui en décident, qu’il existe ou non. Le guichet ne suit pas les liens ; il refuse cependant celui qui porte l’un ou l’autre de ces noms dans le dossier `concepts` même, puisqu’un tel lien peut mener à une notice<sup>[📚](../lexicon.md#notice "entry")</sup>.

### À côté des règles d’interdiction

Les réglages qu’écrit [`four-loops init`](template.md#claudesettingsjson) nomment les mêmes fichiers dans les règles d’interdiction propres à Claude Code :

| | Les règles d’interdiction | Le guichet |
|---|---|---|
| Là où `four-loops` n’est pas installé | s’appliquent | ne s’exécute pas |
| Une notice ou des assertions dans un dossier placé juste sous `concepts`, comme `src/basket/CONCEPT.md` | protégées | protégées |
| Celles d’un dossier plus profond, comme `src/groceries/basket/CONCEPT.md` | non protégées | protégées |
| Les commandes de shell | celles où Claude Code voit écrire un fichier : redirections, `tee`, `rm`, `mv`, `cp`, `touch` et `sed` | [celles ci-dessous](#ce-que-le-guichet-refuse-à-une-commande-de-shell) |

Pour `Edit` et `Write`, Claude Code applique ces règles avant d’interroger le moindre guichet. Dans un projet ainsi réglé, l’agent lit donc le message de Claude Code lui-même et non la raison ci-dessus :

```text
File is in a directory that is denied by your permission settings.
```

[La page](page.md) lui dit alors que faire : écrire le nouveau texte tout entier dans `CONCEPT.proposed.md`, ou `CONCEPT.proposed.als`, dans le même dossier, et demander au propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> de lancer `four-loops accept <concept>`. La raison que donne le guichet parvient à l’agent quand il s’agit d’une commande de shell, ou d’un projet dont les réglages n’ont pas ces règles.

Claude Code ne lit le `.claude/settings.json` d’un projet que dans une session ouverte dans le dossier qui contient ce fichier. Dans une session ouverte au-dessus ou au-dessous de ce dossier, ni les règles ni le guichet ne refusent rien ; c’est `four-loops check` qui trouve la modification.

## Ce que le guichet dit à un outil de modification

Un `Edit` ou un `Write` peut ajouter un nom à une source. Une fois la modification faite, la réponse est [le conseil sur ce nom](advice.md#une-remarque-sur-un-nom) : trois remarques au plus sur les mots qu’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> possède ou évite, ainsi que les notices les plus proches d’un nouveau type. C’est un contexte, qui ne décide de rien et que l’agent lit avec le résultat de sa modification. Le guichet ne dit rien d’une modification refusée, que ce soit par lui, par Claude Code ou par le propriétaire : Claude Code n’envoie alors aucun `PostToolUse`.

Les noms ajoutés sont ceux que le fichier contient à présent et ne contenait pas auparavant. Le texte d’avant est `tool_response.originalFile`. Quand ce champ est `null` ou vide, le fichier ne contenait rien et son propre nom est, lui aussi, tenu pour ajouté. Claude Code donne également `null` pour un fichier de plus de 10 mégaoctets environ, dont tous les noms sont alors tenus pour ajoutés.

Le guichet garde le silence en l’absence de `tool_response.originalFile`, devant un fichier qui [n’est pas une source du projet](advice.md#quels-noms-sont-lus), devant un test, devant un fichier qu’il ne peut lire et quand il n’y a rien à dire.

## Ce que le guichet refuse à une commande de shell

Le guichet décompose la `command` de l’outil `Bash` en commandes simples, que séparent `&&`, `||`, `;`, `|`, `&`, les parenthèses et les sauts de ligne. Il tient compte des guillemets simples et doubles, ainsi que des barres obliques inverses ; il laisse de côté les commentaires et le corps des heredocs. Il refuse une commande quand elle écrit l’un des fichiers du propriétaire :

| Commande | Refusée quand l’un des fichiers du propriétaire est |
|---|---|
| n’importe laquelle, avec `>`, `>>`, <code>>&#124;</code>, `&>`, `&>>` ou `>&` | ce qu’écrit la redirection |
| `tee`, `rm`, `mv`, `touch`, `truncate` | un argument |
| `cp`, `install`, `ln` | le dernier argument qui n’est pas une option |
| `mv`, `cp`, `install`, `ln`, avec `-t` ou `--target-directory` | un argument, dont seule compte la dernière partie |
| `sed` et `perl`, avec `-i` ou `--in-place` | un argument |
| `git checkout`, `git restore`, `git mv`, `git rm` | un argument, ou le dossier que nomme `-C` ou `--work-tree` ; hormis `git restore --staged` sans `--worktree`, qui laisse le fichier tel qu’il est |

Voici les mots qui désignent l’un des fichiers du propriétaire :

- **Un chemin entier, depuis `/`**, se juge comme [celui d’un fichier modifié](#ce-que-le-guichet-refuse-à-un-outil-de-modification), d’après sa place dans son propre projet, à moins qu’il ne contienne l’un des signes `*` `?` `[` `{` `$`, que le shell remplace. Il désigne aussi l’un de ces fichiers quand il mène à un `CONCEPT.md` ou à un `CONCEPT.als` placé dans le dossier `concepts` même, que seul un outil de modification peut écrire : de là, `mv` l’emporterait dans le dossier d’un concept.
- **Tout autre mot** désigne un fichier à partir d’un dossier que le guichet ne connaît pas, comme dans `cd src/order && echo x > CONCEPT.md`. Sa place ne compte donc pas : il s’agit de l’un des fichiers du propriétaire quand sa dernière partie est `CONCEPT.md` ou `CONCEPT.als`, ou quand l’une de ses parties est `.four-loops`.

La raison dit ce qu’il faut faire à la place. Pour une notice ou ses assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, elle nomme les propositions<sup>[📚](../lexicon.md#proposition "proposal")</sup> à écrire à côté d’elles et `four-loops accept`, que lance le propriétaire. Pour ce qui se trouve dans `.four-loops/`, elle nomme `four-loops question`, comme ci-dessus, et dit comment obtenir une copie du projet où faire un essai : valider, puis `git clone`, qui apporte tout ce que git conserve de ce dossier.

`four-loops accept`, `four-loops decline` et `four-loops journal mark` sont refusées aussi : elles n’appartiennent qu’au propriétaire. Devant toute commande qui ne fait que lire, le guichet garde le silence.

Les mots d’une commande donnent un indice, ils n’empêchent rien. Le guichet ne voit pas :

- Une commande contenue dans une autre, telle que l’argument de `bash -c` ou ce qui se trouve entre accents graves ;
- Un dossier qui contient une notice, comme dans `rm -r src/order` ;
- Un fichier copié dans un tel dossier, comme dans `cp draft/CONCEPT.md src/order`, ou que l’on y déplace par son chemin entier, comme dans `mv /tmp/CONCEPT.md src/order` ;
- Un script.

`four-loops check` trouve ce qui lui échappe : une notice modifiée, de quelque façon que ce soit, attend le propriétaire.

## Une question que pose un agent

`AskUserQuestion` ouvre la boîte de dialogue où Claude propose des choix. Dans un appel de cet outil, une question<sup>[📚](../lexicon.md#question "question")</sup> dont le texte pourrait être [l’identifiant d’une question](questions.md#poser-une-question), tel que `order-paid-once`, désigne une question de four-loops. Avant que la boîte de dialogue ne s’ouvre (`PreToolUse`), l’appel se réduit à cette seule question, [dans les termes de son fichier](questions.md#dans-la-boîte-de-dialogue-de-claude) : rien d’autre ne subsiste de ce que l’agent a envoyé. Ou bien le guichet le refuse et la raison dit lequel de ces cas se présente :

- D’autres questions l’accompagnent : il faut à chacune sa propre boîte de dialogue ;
- Le projet, dont la raison nomme le dossier, n’a aucune question de ce nom ; `four-loops question show` énumère celles qui attendent le propriétaire ;
- Le fichier de la question est illisible, ou le projet l’est.

Dans les deux derniers cas, la raison dit aussi qu’un mot seul désigne une question de four-loops, afin que l’agent donne à ses propres questions la forme d’une phrase.

Une fois que le propriétaire a répondu (`PostToolUse`), [sa réponse est conservée](questions.md#dans-la-boîte-de-dialogue-de-claude). Quand il écarte la boîte de dialogue, Claude Code n’envoie aucun `PostToolUse`.

Un appel dont aucun texte ne pourrait être un identifiant ne regarde que l’agent ; le guichet n’en dit rien, ni avant ni après.

## La page donnée à un sous-agent

Claude Code lance `Explore` et `Plan` sans les instructions du projet. À ces deux-là, le guichet donne tel quel le texte d’`AGENTS.md`, à la racine du projet, ou du [fichier que nomment les réglages](page.md#dans-un-autre-fichier), compris entre la ligne qui commence par `<!-- four-loops:page` et la ligne `<!-- /four-loops:page -->`. Claude Code tronque un contexte de plus de 10 000 caractères : quand la page en compte plus de 9 900, la réponse dit dans quel fichier la lire. Quand le fichier n’existe pas, ou qu’il n’a pas les deux repères<sup>[📚](../lexicon.md#repère "marker")</sup>, le guichet garde le silence.

## La fin d’un tour

Quand l’agent termine son tour (`Stop`), ou un sous-agent le sien (`SubagentStop`), le guichet l’[interroge](advice.md#à-la-fin-dun-tour) une fois sur chaque remarque qu’il a reçue et qui demeure : qu’il corrige le nom, ou dise pourquoi ce nom reste. Claude Code laisse alors l’agent poursuivre, muni de cette demande. Pour un sous-agent, elle se termine par `Then give your whole report again, in the form that you were asked for.` (redonnez ensuite votre rapport tout entier, sous la forme que l’on vous a demandée), puisque seul son dernier message parvient à qui l’a lancé.

**Un agent qui donne sa réponse par un appel** est interrogé avant cet appel (`PreToolUse`, avec son `session_id` et son `agent_id`), puisque tout ce qui le retient à la fin n’intervient qu’une fois sa réponse donnée. Le guichet refuse l’appel, avec la même demande pour raison, et laisse passer le suivant. Deux outils servent à de tels appels :

- `StructuredOutput`, pour un agent qui doit répondre sous une forme imposée, tel que celui d’un workflow doté d’un schéma, ou d’une session lancée par `claude -p --json-schema` ;
- `SubagentHandback`, par lequel un sous-agent remet son rapport en mode automatique.

Le guichet ne lit pas `stop_hook_active` : ce champ est vrai dès qu’un guichet quelconque a retenu l’agent au travail, ce qui n’apprend rien sur celui-ci. C’est le journal<sup>[📚](../lexicon.md#journal "journal")</sup> qui dit ce qui a été demandé : quand on ne peut y écrire, ou que le projet n’en a pas, le guichet garde le silence et le tour se termine.

## La réponse

Quelle que soit la réponse, le code de sortie est 0.

| Réponse | Sortie standard |
|---|---|
| refus | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| contexte | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`, qui ne décide de rien : les permissions propres à Claude Code s’appliquent |
| question | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","updatedInput":{"questions":[<the question>]}}}` |
| avis | `{"systemMessage":"four-loops: <text for the owner>","hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"four-loops: <text for the agent>"}}` |
| demande | `{"decision":"block","reason":"four-loops: <text>"}` |
| silence | rien |

- **Quand `four-loops.toml` est illisible**, le guichet ne refuse ni modification ni commande de shell, afin que l’on puisse corriger ce fichier : chacune passe, avec une ligne de contexte qui nomme le problème. Un tour se termine alors en silence.
- **Devant une entrée qui n’est pas du JSON, ou un argument que la commande ne connaît pas**, celle-ci sort avec le code 1, écrit la raison sur l’erreur standard et rien sur la sortie standard : Claude Code continue.
- **Le guichet ne sort jamais avec le code 2**, que Claude Code prend pour un refus.

<!-- translates f3d14c217969baee7e3321398f92d83a88237e37 -->
