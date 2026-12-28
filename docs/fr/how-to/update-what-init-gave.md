# Mettre à jour ce que donna `init` à un projet

Au terme de ce guide, un projet fonctionne avec une nouvelle version de four-loops et rien de ce que vous avez écrit n’est perdu. Quelques fichiers de votre projet furent écrits par four-loops lui-même et une nouvelle version peut apporter pour eux de nouveaux textes. Ce guide vous sert donc après chaque nouvelle version, dans chaque projet : où `four-loops check` échoue bien que personne n’ait rien changé, puisqu’il compare la page des mots avec ce que la nouvelle version écrirait, mais aussi où il réussit.

Voici ce que `four-loops init` fait de chacun quand vous la relancez :

| Quoi | `init` | Vous |
|---|---|---|
| la page des mots dans `AGENTS.md`, le `CLAUDE.md` du dossier de chaque concept, la configuration des cloisons | les récrit | n’avez rien à faire |
| `.claude/settings.json` | ajoute ce qui y manque | regardez ce qui fut ajouté |
| les compétences et leurs agents, dans `.claude/` | laisse ceux qui sont là | les supprimez d’abord |
| vos notices, vos assertions, votre code | n’y touche pas | n’avez rien à faire |

L’exemple est `groceries`, un projet en Python que `four-loops init python` prépara il y a quelques mois.

## Installer le nouveau four-loops

Relancez [la commande par laquelle vous l’avez obtenu](install-four-loops.md#le-mettre-à-jour-ou-le-retirer). Dans un clone :

```console
$ git pull
$ make natives
$ make install
```

Omettez `make natives` si vous n’avez jamais construit [le solveur optimisé](speed-up-alloy.md#construire-le-solveur-natif-optimisé). Cette commande ne le reconstruit que lorsque ses sources ont changé et, sans elle, `make install` reviendrait alors à celui du jar.

## Supprimer les compétences et relancer `init`

Assurez-vous d’abord que git contient tous les changements que vous avez apportés aux compétences et à leurs agents. Ce qui ne fut jamais validé est perdu quand on les supprime :

```console
$ git status --short --ignored .claude
```

Si cette commande affiche quelque chose, validez-le. Une ligne qui commence par `!!` est un fichier que git ignore : gardez-en vous-même une copie.

Supprimez-les ensuite et lancez `init` avec le langage que vous aviez donné la première fois. De ce que votre projet n’a jamais eu, comme peut-être `open-questions` ou `careful-reader.md`, `rm` dit qu’il n’y a pas de tel fichier ; il supprime les autres :

```console
$ rm -r .claude/skills/concept-design .claude/skills/cold-reader .claude/skills/open-questions .claude/skills/reader-of-meaning .claude/agents/careful-reader.md .claude/agents/cold-reader.md .claude/agents/question-reader.md
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
completed: .claude/settings.json
created: .claude/skills/cold-reader/SKILL.md
created: .claude/skills/concept-design/SKILL.md
...
created: .claude/skills/open-questions/SKILL.md
created: .claude/skills/reader-of-meaning/SKILL.md
completed: AGENTS.md
left as it is: CLAUDE.md
...
This line stages what is new here, for you to commit:

git add ...
```

<details><summary><code>init</code> s’arrête avant la page, parce qu’une notice est devenue illisible</summary>

Une nouvelle version peut refuser ce qu’une plus ancienne perdait sans un mot, tels deux mots dans une même puce, `- rack, stand: say shelf`. `check` nomme la ligne et la réparation est un changement comme un autre, qu’un agent propose et que vous [acceptez](change-what-a-concept-means.md). Relancez ensuite `init`.

</details>

## Regarder ce qui a changé

Lisez `git diff` :

- **Dans une compétence que vous aviez changée**, vos mots apparaissent comme retirés. Remettez ceux que vous voulez garder.
- **Dans `AGENTS.md`**, ce que la page dit de vos concepts<sup>[📚](../lexicon.md#concept "concept")</sup> est ce qu’il était. Ce qu’elle dit à tout agent d’en faire peut avoir changé.
- **Dans `.claude/settings.json`**, `init` a ajouté, après ce que vous aviez, ce dont la nouvelle version a besoin et qui manquait à votre fichier. Elle ne peut distinguer une règle nouvelle d’une règle que vous aviez ôtée à dessein et ramène donc aussi celle-ci. Ôtez-la de nouveau si vous n’en voulez pas, mais prenez garde à celles qui se trouvent sous `deny` : ce sont elles qui empêchent un agent de changer [vos notices](../why/why-only-you-accept.md#ce-qui-arrête-un-agent-et-ce-qui-ne-larrête-pas).
- **Où elle a ajouté une entrée pour `AskUserQuestion`**, une question<sup>[📚](../lexicon.md#question "question")</sup> vous parvient désormais dans la boîte de dialogue de Claude, par la compétence `open-questions` ; jusque-là, vous [répondiez](answer-a-question.md) dans un terminal ou dans la conversation.

<details><summary>La première 0.2.0 a préparé votre projet</summary>

`init` ne fait qu’ajouter ; elle laisse donc aussi ce qu’une version antérieure a écrit et dont la nouvelle se passe. Ôtez ceci à la main :

- Sous `deny`, les deux règles qui ont `/**/` avant le fichier, ici `Edit(**/src/groceries/**/CONCEPT.md)` et `Edit(**/src/groceries/**/CONCEPT.als)`. Elles refusent la copie, `cp CONCEPT.md CONCEPT.proposed.md`, par laquelle un agent commence une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup>. Les deux qu’`init` a ajoutées, avec `/*/`, restent ;
- Sous `PreToolUse`, l’entrée dont le `matcher` est `Edit|Write|MultiEdit|NotebookEdit|Bash`. Celle qu’`init` a ajoutée nomme tous les outils auxquels répond le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*) et celle-ci ne sert plus.

À partir de cette mise à jour, un agent apprend ce que veulent dire ses noms une fois qu’il a fait une modification.

</details>

## Valider

Lancez la ligne destinée à git qu’`init` a affichée, contrôlez une fois encore et validez :

```console
$ four-loops check
...
passed; nothing awaits the owner
$ git commit -m "Bring the project up to date with four-loops"
```

Commencez ensuite une nouvelle session de Claude Code, pour que le guichet prenne effet.

## Voir aussi

- [Le gabarit](../reference/template.md) : tous les fichiers que donne `init` et ce qu’elle fait d’un fichier déjà là.

<!-- translates 7a69d28d312608a25b38d49ac510cf1d2be9412d -->
