# Les mots de ces pages

Quand ces pages parlent de four-loops et de ce qu’il fait, chacun de ces mots n’a qu’un sens. Ils viennent des notices<sup>[📚](../lexicon.md#notice "entry")</sup> de ses huit concepts<sup>[📚](../lexicon.md#concept "concept")</sup>, `src/<concept>/CONCEPT.md` dans son dépôt. *Le propriétaire*<sup>[📚](../lexicon.md#propriétaire "owner")</sup> (*the owner*) est la personne à qui appartient le projet et qui seule dit ce que ses mots veulent dire. Les mots propres à un projet se trouvent dans ses notices, sous [*Words to use* (mots à employer) et *Words to avoid* (mots à éviter)](entry.md#les-mots), ainsi que sur sa [page](page.md).

## Mots à employer

| Mot | Veut dire ici | Concept |
|---|---|---|
| accepter (*accept*) | dire, en propriétaire et dans un terminal, *oui, c’est bien ce que nous voulons dire*, d’un texte que l’outil montre | [Acceptance (acceptation)](acceptance.md) |
| assertion (*claim*) | une phrase d’une notice, énoncée en Alloy afin qu’un solveur puisse s’efforcer de la mettre en défaut | [Claim (assertion)](claims.md) |
| cas (*case*) | le petit récit d’une question, fait de ce que l’on voit ou de ce que l’on tape | [Question](questions.md) |
| cloison (*wall*) | ce qui se dresse entre les dossiers de deux concepts : aucun des deux ne peut importer l’autre | [Wall (cloison)](walls.md) |
| concept (*concept*) | une idée d’un projet et ce à quoi elle sert | [Concept](entry.md) |
| conseil (*advice*) | ce qu’on dit d’un mot à un agent au moment où il l’emploie dans un nom | [Advice (conseil)](advice.md) |
| contre-exemple (*counterexample*) | le cas, trouvé par un solveur, où une assertion est fausse | [Claim (assertion)](claims.md) |
| dossier (*folder*) | le seul endroit d’un concept dans le code, où se trouve sa notice | [Wall (cloison)](walls.md) |
| en attente (*awaiting*) | se dit de ce que le propriétaire n’a pas encore accepté ou à quoi il n’a pas encore répondu, et qui ne fait rien échouer | [Acceptance (acceptation)](acceptance.md) |
| étendue (*scope*) | le nombre de choses de chaque sorte qu’Alloy peut mettre dans les mondes qu’il parcourt | [Claim (assertion)](claims.md) |
| événement (*event*) | un fait advenu, une ligne du journal | [Journal](journal.md) |
| issue (*ending*) | l’une des deux façons dont le cas d’une question peut finir | [Question](questions.md) |
| journal (*journal*) | le registre de ce que l’outil a fait et de ce qui en est résulté | [Journal](journal.md) |
| marque (*mark*) | ce que le propriétaire note sur une ligne du journal | [Journal](journal.md) |
| notice (*entry*) | le fichier `CONCEPT.md` d’un concept : ce qu’il veut dire, dans les termes du propriétaire | [Concept](entry.md) |
| page (*page*) | la partie d’`AGENTS.md`, ou du fichier que les réglages nomment à sa place, qui donne à chaque agent, entre deux repères, les mots du projet | [Page](page.md) |
| partagé (*shared*) | se dit de ce qui n’a pas de sens propre, un nom ou un chemin, et que tout concept peut prendre dans le dossier partagé | [Wall (cloison)](walls.md) |
| proposition (*proposal*) | le nouveau texte complet d’une notice ou de ses assertions, dans un fichier placé à côté d’elle, jusqu’à ce que le propriétaire l’accepte ou le décline | [Acceptance (acceptation)](acceptance.md) |
| question (*question*) | une décision soumise au propriétaire, sous la forme d’un cas à deux issues | [Question](questions.md) |
| remarque (*remark*) | un conseil donné, qui demeure jusqu’à ce que le nom soit corrigé ou que l’agent dise pourquoi il reste | [Advice (conseil)](advice.md) |
| réponse (*answer*) | ce que le propriétaire a choisi, `1`, `2`, `neither` (ni l’une ni l’autre) ou `not yet` (pas encore), avec les mots qu’il y a joints | [Question](questions.md) |
| synchronisation (*synchronization*) | une réaction entre concepts, *quand ceci arrive ici, cela arrive là*, dans le dossier qui seul les importe | [Wall (cloison)](walls.md) |

## Mots à éviter

Les mots de la première colonne restent en anglais.

| Au lieu de | Dire | Parce que |
|---|---|---|
| *approve* | accepter (*accept*) | |
| *definition file* | notice (*entry*) | |
| *difference*, entre le code et une notice | question (*question*) | on demande au propriétaire lequel des deux a raison |
| *freeze*, *lock*, *open*, d’un sens | rien | un sens est accepté ou attend le propriétaire ; une question, elle, peut être ouverte (*open*) |
| *home* | dossier (*folder*) | |
| *index*, *summary*, des concepts | page (*page*) | |
| *layer* | rien | le code se divise par concepts |
| *lint*, *violation* | conseil (*advice*), remarque (*remark*) | un conseil aide et ne juge personne |
| *log*, *metric* | journal (*journal*) | il consigne ce qui est advenu et ne mesure rien |
| *model* | concept (*concept*) | |
| *refusal*, d’un nom | conseil (*advice*) | un conseil ne refuse jamais ; le guichet (*hook*) refuse une modification, `accept` refuse un texte illisible |
| *rule*, d’une phrase en Alloy | assertion (*claim*) | une assertion est faite pour être mise en défaut, non pour être obéie |
| *ruling* | acceptation (*acceptance*) | |
| *spec*, *specification* | assertion (*claim*) | |
| *ticket* | question (*question*) | |

## Où un mot garde son sens ordinaire

- Sur la page du [guichet](hook.md), les *événements* sont ceux de Claude Code et la *réponse*, celle qu’il attend ;
- Une *marque* peut être un signe dans un texte et une question peut être *marquée* comme suivie ;
- *Layer* (strate), mot à éviter, est le nom qu’un [projet découpé en strates](../how-to/in-a-project-cut-into-layers.md) donne à ses propres dossiers.

<!-- translates 8f4a1a911d81ec4d82407779e593fd65efb32ed1 -->
