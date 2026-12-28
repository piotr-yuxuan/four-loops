# Lexique

Voici les principaux termes auxquels ces pages donnent un sens qui leur est propre, avec le mot anglais que vous retrouverez dans les commandes, dans les fichiers et dans ce qu’affiche l’outil. À la première apparition d’un terme dans une page, un 📚 vous mène ici. [Les mots de ces pages](reference/words.md) en définissent quelques autres et donnent les mots à éviter ; les mots ordinaires et la raison de certains choix sont dans [le tableau des traductions](../vocabulary.csv), en anglais.

## Accepter

*Accept.* Dire en propriétaire, dans un terminal, *oui, c’est bien ce que nous voulons dire*, d’un texte que l’outil vous montre. Nul agent ne le fait à votre place : [l’acceptation](reference/acceptance.md).

## Agent

*Agent.* Un programme qui écrit du code à l’aide d’un modèle de langage, tel Claude Code. Il devine avec beaucoup d’assurance : c’est là toute l’affaire.

## Assertion

*Claim.* Une phrase d’une notice, énoncée en Alloy afin qu’un solveur puisse s’efforcer de la mettre en défaut : [les assertions](reference/claims.md).

## Boucle

*Loop.* Le chemin par lequel un sens passe de main en main et ce qui en revient. Il y en a quatre, Décider, Dire, Contrôler et Comprendre : [quatre boucles](why/four-loops.md).

## Cloison

*Wall.* Ce qui se dresse entre les dossiers de deux concepts : aucun des deux ne peut importer l’autre. Elle a une porte, la synchronisation : [les cloisons](reference/walls.md).

## Concept

*Concept.* Une idée d’un projet et ce à quoi elle sert : [la conception par concepts](why/concept-design.md).

## Conseil

*Advice.* Ce que l’on dit d’un mot à un agent, au moment où il l’emploie dans un nom. Un conseil aide et ne juge personne : [les conseils sur les noms](reference/advice.md).

## Contre-exemple

*Counterexample.* Le cas, trouvé par un solveur, où une assertion est fausse.

## Contrôle

*Check.* L’examen de tout le projet par `four-loops check`, qui nomme ce qui s’écarte des mots et ce qui attend le propriétaire : [les commandes](reference/commands.md). L’examen qu’Alloy fait d’une assertion est une [vérification](#vérification).

## Décliner

*Decline.* Dire non, en propriétaire, à une proposition, comme l’on décline une invitation. Refuser est l’affaire du [guichet](#guichet).

## Dérive

*Drift.* Le glissement d’un mot hors de son sens, sans que personne l’ait décidé.

## Dilution

*Dilution.* Elle est conceptuelle quand une idée finit par porter plusieurs noms, sémantique quand un nom finit par porter plusieurs idées.

## Empreinte

*Digest.* La courte valeur qui change dès que change un texte : par elle, l’outil sait qu’une notice n’est plus celle que vous avez acceptée.

## Étendue

*Scope.* Le nombre de choses de chaque sorte qu’Alloy peut mettre dans les mondes qu’il parcourt.

## Frontière

*Edge.* La limite entre le sens de deux idées. Le propriétaire en décide. Elle n’est pas dans le code : ce qui y sépare deux dossiers est une [cloison](#cloison).

## Guichet

*Hook.* Le programme de four-loops auquel Claude Code se présente quand un agent s’apprête à agir, ou vient de le faire. Il laisse passer, refuse, avertit ou se tait : [le guichet](reference/hook.md). Les réglages de Claude Code le nomment `hooks`.

## Issue

*Ending.* L’une des deux façons dont le cas d’une question peut finir.

## Journal

*Journal.* Le registre de ce que l’outil a fait et de ce qui en est résulté : [le journal](reference/journal.md).

## Notice

*Entry.* Le fichier `CONCEPT.md` d’un concept, où est écrit, dans les termes du propriétaire, ce que ce concept veut dire : [la notice](reference/entry.md).

## Page

*Page.* La partie d’`AGENTS.md`, ou du fichier que les réglages nomment à sa place, qui donne à chaque agent, entre deux repères, les mots du projet avant qu’il n’écrive : [la page](reference/page.md).

## Propriétaire

*Owner.* La personne à qui appartient le projet et qui seule dit ce que ses mots veulent dire. Une personne, jamais un agent.

## Proposition

*Proposal.* Le nouveau texte complet d’une notice ou de ses assertions, qui attend à côté d’elle que le propriétaire l’accepte ou le décline.

## Prose verbeuse

*Slop.* Ce qu’un agent écrit plus abondamment et plus mal, quand il devine au lieu de demander.

## Question

*Question.* Une décision soumise au propriétaire, sous la forme d’un cas à deux issues : [les questions](reference/questions.md).

## Remarque

*Remark.* Un conseil donné, qui demeure jusqu’à ce que le nom soit corrigé ou que l’agent dise pourquoi il reste.

## Repère

*Marker.* L’une des deux lignes entre lesquelles four-loops écrit la page ; il ne touche pas au reste du fichier.

## Solveur

*Solver.* Le programme qui cherche, pour Alloy, un cas où une assertion est fausse.

## Synchronisation

*Synchronization.* Une réaction entre concepts, *quand ceci arrive ici, cela arrive là*, dans le dossier qui seul les importe.

## Vérification

*Check.* L’un des examens qu’Alloy fait des assertions d’un concept. L’examen de tout le projet est un [contrôle](#contrôle).
