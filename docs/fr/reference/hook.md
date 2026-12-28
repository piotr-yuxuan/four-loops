# Le guichet

Le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*) est la commande `four-loops hook claude`, par laquelle four-loops répond à Claude Code pendant qu’un agent travaille. Pour chaque événement, il lit un objet JSON sur l’entrée standard et en donne [un sur la sortie standard](#la-réponse), ou rien.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/the-hook-dark.svg">
  <img alt="Claude Code annonce au guichet une modification ou une commande de shell, qui est refusée si elle revient au propriétaire ; une modification faite, et il apprend ce que les mots d’un nouveau nom veulent dire ici ; une boîte de dialogue sur une question, où le guichet montre au propriétaire le cas et ses deux issues ; ce que choisit le propriétaire, et la réponse est gardée ; le début des sous-agents Explore et Plan, qui reçoivent la page des mots ; et la fin d’un tour, où l’agent est interrogé une fois sur chaque nom qui demeure." src="../diagrams/the-hook-light.svg">
</picture>

## Les événements

| `hook_event_name` | Champs lus | Réponse |
|---|---|---|
| `PreToolUse` | `tool_name`, `tool_input`, `cwd` | un refus, [d’une modification](#ce-qui-est-refusé-à-un-outil-de-modification), [d’une commande de shell](#ce-qui-est-refusé-à-une-commande-de-shell) ou [de l’appel par lequel un agent répond](#la-fin-dun-tour) ; [une question](#une-question-que-pose-un-agent) ; ou le silence |
| `PostToolUse` | `tool_name`, `tool_input.file_path`, `tool_response.originalFile`, `cwd` | un contexte ([ci-dessous](#ce-qui-est-dit-à-un-outil-de-modification)), ou le silence |
| `PostToolUse` d’`AskUserQuestion` | `tool_input.questions`, `tool_response.answers`, `session_id`, `cwd` | un avis ou un contexte ([ci-dessous](#une-question-que-pose-un-agent)), ou le silence |
| `SubagentStart` | `agent_type`, `cwd` | la page des mots, pour `Explore` et `Plan` ([ci-dessous](#la-page-qui-est-donnée-à-un-sous-agent)) |
| `Stop` | `session_id`, `cwd` | une demande, qui retient l’agent au travail ([ci-dessous](#la-fin-dun-tour)), ou le silence |
| `SubagentStop` | `session_id`, `agent_id`, `cwd` | la même, pour le sous-agent |
| tout autre, dont `SessionStart` | aucun | le silence |

Le projet est celui du fichier modifié ou, pour une commande de shell, une boîte de dialogue et un sous-agent, celui de `cwd`, le dossier du processus lui-même quand ce champ est absent ([où est le projet](settings.md#où-est-le-projet)). `PostToolUse` lit aussi `session_id` et `agent_id`, pour [le journal](journal.md) : il garde chaque remarque<sup>[📚](../lexicon.md#remarque "remark")</sup> qui est dite. Dans un dossier qui n’est dans aucun projet de four-loops, toute réponse est le silence.

| Pour | Le guichet lit, outre l’événement |
|---|---|
| refuser une modification ou une commande de shell | `four-loops.toml` seul |
| dire ce qu’un nom veut dire | le fichier modifié aussi et, seulement quand la modification a ajouté un nom, les notices |
| mettre une question dans une boîte de dialogue et en garder la réponse | les réglages, les notices et les questions |
| donner la page à un sous-agent | les réglages et le fichier qui contient la page |
| interroger à la fin d’un tour | [le journal](journal.md) et les fichiers que nomme celui-ci |

Il ne lance jamais ni Java ni git.

## Ce qui est refusé à un outil de modification

Le fichier est le `tool_input.file_path` d’un `Edit` ou d’un `Write`. `NotebookEdit` ne prend qu’un carnet, lequel n’est jamais l’un des fichiers ci-dessous ; le guichet n’en dit rien.

| Fichier | Décision |
|---|---|
| un `CONCEPT.md` ou un `CONCEPT.als` dans n’importe quel dossier sous le dossier `concepts` des [réglages](settings.md#quels-dossiers-sont-des-concepts), mais non dans celui-là même | refusé : la raison nomme la proposition à écrire à la place, telle que `src/order/CONCEPT.proposed.md`, et la commande par laquelle le propriétaire l’accepte |
| tout ce qui est dans un dossier `.four-loops/` | refusé : seul four-loops y écrit ; la raison nomme `four-loops question`, qui pose une question et en retire une qu’il faut poser à neuf |
| tout le reste : une proposition, un `CONCEPT.md` situé ailleurs, le code | non refusé |

Le nom du fichier et sa place décident, que le fichier existe ou non. Un lien n’est pas suivi ; mais un lien qui porte l’un ou l’autre nom dans le dossier `concepts` lui-même est refusé, puisqu’il peut mener à une notice<sup>[📚](../lexicon.md#notice "entry")</sup>.

### À côté des règles d’interdiction

Les réglages qu’écrit [`four-loops init`](template.md#claudesettingsjson) nomment les mêmes fichiers dans les règles d’interdiction propres à Claude Code :

| | Les règles d’interdiction | Le guichet |
|---|---|---|
| Là où `four-loops` n’est pas installé | valent | ne s’exécute pas |
| Une notice ou des assertions dans un dossier placé juste sous `concepts`, comme `src/basket/CONCEPT.md` | protégées | protégées |
| Celles qui sont plus profondes, comme `src/groceries/basket/CONCEPT.md` | non protégées | protégées |
| Les commandes de shell | celles où Claude Code voit qu’un fichier est écrit : redirections, `tee`, `rm`, `mv`, `cp`, `touch` et `sed` | [celles ci-dessous](#ce-qui-est-refusé-à-une-commande-de-shell) |

Sur `Edit` et `Write`, Claude Code applique une telle règle avant d’interroger aucun guichet. Dans un tel projet, un agent voit donc les mots de Claude Code lui-même et non la raison ci-dessus :

```text
File is in a directory that is denied by your permission settings.
```

[La page](page.md) lui dit que faire alors : écrire tout le nouveau texte dans `CONCEPT.proposed.md`, ou `CONCEPT.proposed.als`, dans le même dossier, et demander au propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> de lancer `four-loops accept <concept>`. La raison propre au guichet atteint un agent dans une commande de shell et dans un projet dont les réglages n’ont pas ces règles.

Claude Code ne lit le `.claude/settings.json` d’un projet que dans une session qui commence dans le dossier qui le contient. Dans une session qui commence au-dessus ou au-dessous de ce dossier, ni les règles ni le guichet ne refusent rien ; `four-loops check` trouve la modification.

## Ce qui est dit à un outil de modification

Un `Edit` ou un `Write` peut ajouter un nom à une source. Une fois la modification faite, la réponse est [le conseil sur ce nom](advice.md#une-remarque-sur-un-nom) : trois remarques au plus sur les mots qu’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> possède ou évite, ainsi que les notices les plus proches d’un nouveau type. C’est un contexte, qui ne décide rien et que l’agent lit à côté du résultat de sa modification. D’une modification qui a été refusée, par le guichet, par Claude Code ou par le propriétaire, rien n’est dit : Claude Code n’envoie alors aucun `PostToolUse`.

Les noms ajoutés sont ceux que le fichier contient à présent et ne contenait pas auparavant. Le texte d’avant est `tool_response.originalFile`. Là où ce champ est `null` ou vide, le fichier ne contenait rien et son propre nom compte aussi pour ajouté. Claude Code donne également `null` pour un fichier de plus de 10 mégaoctets environ, dont les noms comptent alors tous pour ajoutés.

La réponse est le silence sans `tool_response.originalFile`, pour un fichier qui [n’est pas une source du projet](advice.md#quels-noms-sont-lus), pour un test, pour un fichier qui ne peut être lu et là où il n’y a rien à dire.

## Ce qui est refusé à une commande de shell

Le guichet lit la `command` de l’outil `Bash` comme les commandes simples qui la composent, que séparent `&&`, `||`, `;`, `|`, `&`, les parenthèses et les sauts de ligne. Les guillemets simples et doubles et les barres obliques inverses sont respectés ; les commentaires et le corps des heredocs sont laissés de côté. Une commande est refusée quand elle écrit l’un des fichiers du propriétaire :

| Commande | Refusée quand l’un des fichiers du propriétaire est |
|---|---|
| n’importe laquelle, avec `>`, `>>`, <code>>&#124;</code>, `&>`, `&>>` ou `>&` | ce qu’écrit la redirection |
| `tee`, `rm`, `mv`, `touch`, `truncate` | un argument |
| `cp`, `install`, `ln` | le dernier argument qui n’est pas une option |
| `mv`, `cp`, `install`, `ln`, avec `-t` ou `--target-directory` | un argument, par sa dernière partie seule |
| `sed` et `perl`, avec `-i` ou `--in-place` | un argument |
| `git checkout`, `git restore`, `git mv`, `git rm` | un argument, ou le dossier que nomme `-C` ou `--work-tree` ; hormis `git restore --staged` sans `--worktree`, qui laisse le fichier tel qu’il est |

Quels mots nomment l’un des fichiers du propriétaire :

- **Un chemin entier, depuis `/`**, le fait comme [un fichier modifié](#ce-qui-est-refusé-à-un-outil-de-modification), par sa place dans son propre projet, à moins qu’il ne contienne l’un des signes `*` `?` `[` `{` `$`, que le shell remplace. De même un `CONCEPT.md` ou un `CONCEPT.als` dans le dossier `concepts` lui-même, que seul un outil de modification peut écrire : de là, `mv` l’emporte dans le dossier d’un concept.
- **Tout autre mot** nomme un fichier à partir d’un dossier que le guichet ne connaît pas, comme dans `cd src/order && echo x > CONCEPT.md`. Sa place ne compte donc pas : c’est l’un des fichiers du propriétaire quand sa dernière partie est `CONCEPT.md` ou `CONCEPT.als`, ou quand l’une de ses parties est `.four-loops`.

La raison dit que faire à la place. Pour une notice ou ses assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, elle nomme les propositions<sup>[📚](../lexicon.md#proposition "proposal")</sup> à écrire à côté d’elles et `four-loops accept`, que lance le propriétaire. Pour ce qui se trouve dans `.four-loops/`, elle nomme `four-loops question`, comme ci-dessus, et dit comment obtenir une copie du projet où faire un essai : valider, puis `git clone`, qui apporte tout ce que git contient de ce dossier.

`four-loops accept`, `four-loops decline` et `four-loops journal mark` sont refusées aussi : elles sont au propriétaire. Toute commande qui ne fait que lire laisse le guichet silencieux.

Les mots d’une commande sont un indice, non un empêchement. Le guichet ne voit pas :

- Une commande à l’intérieur d’une autre, telle que l’argument de `bash -c` ou ce qui se trouve entre accents graves ;
- Un dossier qui contient une notice, comme dans `rm -r src/order` ;
- Un fichier copié dans un tel dossier, comme dans `cp draft/CONCEPT.md src/order`, ou qui y est déplacé par son chemin entier, comme dans `mv /tmp/CONCEPT.md src/order` ;
- Un script.

`four-loops check` trouve ce qui lui échappe : une notice changée de quelque façon que ce soit attend le propriétaire.

## Une question que pose un agent

`AskUserQuestion` est la boîte de dialogue à choix de Claude. Dans un appel de cet outil, une question<sup>[📚](../lexicon.md#question "question")</sup> dont le texte pourrait être [l’identifiant d’une question](questions.md#ce-qui-est-demandé), tel que `order-paid-once`, nomme une question de four-loops. Avant que la boîte de dialogue ne s’ouvre (`PreToolUse`), l’appel devient cette seule question, [dans les mots de son fichier](questions.md#dans-la-boîte-de-dialogue-de-claude) : il ne reste rien d’autre de ce que l’agent a envoyé. Ou bien il est refusé et la raison dit lequel de ces cas se présente :

- D’autres questions se trouvent à côté d’elle : chacune est mise dans une boîte de dialogue à elle ;
- Le projet, dont le dossier est nommé, n’a aucune question de ce nom ; `four-loops question show` énumère celles qui attendent le propriétaire ;
- Le fichier de la question est illisible, ou le projet l’est.

Chacun des deux derniers dit aussi qu’un mot seul nomme une question de four-loops, afin qu’un agent écrive une question à lui sous la forme d’une phrase.

Une fois que le propriétaire a répondu (`PostToolUse`), [sa réponse est gardée](questions.md#dans-la-boîte-de-dialogue-de-claude). Quand il décline<sup>[📚](../lexicon.md#décliner "decline")</sup> la boîte de dialogue, Claude Code n’envoie aucun `PostToolUse`.

Un appel où aucun texte ne pourrait être un identifiant est l’affaire de l’agent ; le guichet n’en dit rien, ni avant ni après.

## La page qui est donnée à un sous-agent

Claude Code lance `Explore` et `Plan` sans les instructions du projet. Pour ces deux-là, la réponse est le texte d’`AGENTS.md`, à la racine du projet, ou du [fichier que nomment les réglages](page.md#dans-un-autre-fichier), entre la ligne qui commence par `<!-- four-loops:page` et la ligne `<!-- /four-loops:page -->`, tel qu’il est. Claude Code coupe un contexte de plus de 10 000 caractères : là où la page en a plus de 9 900, la réponse dit dans quel fichier la lire. Sans le fichier ou sans les deux repères<sup>[📚](../lexicon.md#repère "marker")</sup>, la réponse est le silence.

## La fin d’un tour

Quand l’agent termine son tour (`Stop`), ou un sous-agent le sien (`SubagentStop`), il est [interrogé](advice.md#à-la-fin-dun-tour) une fois sur chaque remarque qu’il a reçue et qui demeure : corriger le nom ou dire pourquoi il reste. Claude Code laisse alors l’agent continuer avec cette demande. Pour un sous-agent, elle se termine par `Then give your whole report again, in the form that you were asked for.` (donnez ensuite de nouveau votre rapport entier, dans la forme qui vous a été demandée), puisque seul son dernier message parvient à qui l’a lancé.

**Un agent qui donne sa réponse par un appel** est interrogé avant cet appel (`PreToolUse`, avec son `session_id` et son `agent_id`), puisque tout ce qui le retient à sa fin vient une fois sa réponse donnée. L’appel est refusé avec la même demande pour raison et le suivant passe. Deux outils sont de tels appels :

- `StructuredOutput`, pour un agent qui doit répondre sous une forme imposée, tel que celui d’un workflow doté d’un schéma, ou une session sous `claude -p --json-schema` ;
- `SubagentHandback`, par lequel un sous-agent remet son rapport en mode automatique.

`stop_hook_active` n’est pas lu : il est vrai quand n’importe quel guichet a retenu l’agent au travail, ce qui ne dit rien de celui-ci. Le journal<sup>[📚](../lexicon.md#journal "journal")</sup> dit ce qui a été demandé : quand il ne peut être écrit, ou quand le projet n’en a pas, la réponse est le silence et le tour se termine.

## La réponse

Toute réponse sort avec le code 0.

| Réponse | Sortie standard |
|---|---|
| refus | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| contexte | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`, qui ne décide rien : les permissions propres à Claude Code s’appliquent |
| question | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","updatedInput":{"questions":[<the question>]}}}` |
| avis | `{"systemMessage":"four-loops: <text for the owner>","hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"four-loops: <text for the agent>"}}` |
| demande | `{"decision":"block","reason":"four-loops: <text>"}` |
| silence | rien |

- **Quand `four-loops.toml` est illisible**, aucune modification et aucune commande de shell n’est refusée, afin qu’il puisse être corrigé : chacune passe, avec une ligne de contexte qui nomme le problème. Un tour se termine alors en silence.
- **Une entrée qui n’est pas du JSON, ou un argument que la commande ne connaît pas**, sort avec le code 1, la raison sur l’erreur standard et rien sur la sortie standard : Claude Code continue.
- **Le guichet ne sort jamais avec le code 2**, que Claude Code prend pour un refus.

<!-- translates f3d14c217969baee7e3321398f92d83a88237e37 -->
