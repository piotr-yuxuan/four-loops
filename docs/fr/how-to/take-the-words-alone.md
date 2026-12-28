# Prendre les mots seuls

Votre projet a du code que four-loops ne range pas, comme il arrive quand on le partage au travail. Vous voulez que les agents y emploient les mots du projet, sans rien prendre d’autre à four-loops : ni règle sur la place du code, ni assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> à énoncer, ni guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*), ni compétence. Ce guide vous y conduit, pour vous seul ou pour tout le monde, et dit comment tout retirer ensuite.

C’est la première des [trois voies](../../../README.fr.md#choisir-votre-voie) pour employer four-loops. Pour l’apprendre d’abord sur un exemple, suivez [Votre premier mot](../tutorials/your-first-word.md), en dix minutes.

```mermaid
flowchart LR
  entry["<b>Vous écrivez</b><br/>docs/words/basket/CONCEPT.md"] -->|four-loops accept| page["<b>Il écrit la page des mots</b><br/>CLAUDE.local.md ou AGENTS.md"]
  page --> agent["<b>Les agents la lisent</b><br/>quand une session commence"]
  agent -->|four-loops ask cart| code["Le code,<br/>où il se trouve aujourd’hui"]
```

L’exemple est `groceries`, un programme en Python. Ses agents appellent une même chose *basket*, panier, dans un fichier, *cart* dans le suivant et *trolley* là où les deux étaient pris.

## Savoir ce qu’il vous faut

- `four-loops` dans votre propre `PATH` : [installez-le](install-four-loops.md). Java et Alloy ne sont pas nécessaires. Vos collègues n’ont besoin de rien ;
- Le droit de le faire. Au travail, demandez si vous pouvez lancer sur cette machine un programme personnel et écrire les mots du projet dans un fichier que lisent les agents.

## Choisir qui les voit

| | Pour vous-même | Pour le projet |
|---|---|---|
| La page des mots se trouve dans | `CLAUDE.local.md` | `AGENTS.md` |
| Git | ignore le tout | conserve le tout |
| Qui doit être d’accord | personne | vos collègues |
| À qui sont les agents qui connaissent les mots | à vous, avec Claude Code, dans ce dossier | à tout le monde |
| À quoi prendre garde | il n’y a pas d’historique, aucun autre arbre de travail ni aucun clone ne les a et `git clean -x` les supprime | une personne qui a four-loops lance `four-loops page` après chaque changement d’une notice |

Dans le doute, commencez pour vous-même. [Les donner au projet](#les-donner-au-projet) demandera plus tard quelques minutes.

## Les mettre en place pour vous-même

Depuis la racine du projet, demandez à git d’ignorer quatre emplacements. Le fichier qu’écrivent les commandes que voici est à vous et personne d’autre ne le voit. Ses lignes partent de la racine du dépôt, qui peut se trouver au-dessus de votre projet, et la ligne vide les sépare de votre dernière ligne, au cas où celle-ci n’aurait pas de saut de ligne à la fin :

```bash
here="/$(git rev-parse --show-prefix | sed 's/[][*?\\]/\\&/g')"
cat >> "$(git rev-parse --git-path info/exclude)" <<END

${here}four-loops.toml
${here}CLAUDE.local.md
${here}docs/words/
${here}.four-loops/
END
```

Si vous écrivez ces lignes à la main, mettez `docs/words/` et non `docs/words/*`. four-loops cherche les notices<sup>[📚](../lexicon.md#notice "entry")</sup> dans l’arborescence telle que git la voit et, avec la seconde forme, il n’en trouverait aucune.

Écrivez ensuite `four-loops.toml` :

```toml
concepts = "docs/words"
page = "CLAUDE.local.md"
```

Il ne nomme ni `syncs` ni `shared` ; le projet a donc [des mots et pas de cloisons](../reference/settings.md#des-mots-sans-cloisons).

Écrivez enfin `docs/words/README.md`, auquel la page des mots renvoie les agents :

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

### Quand l’équipe a un `AGENTS.md`

Claude Code ne lit de lui-même un `AGENTS.md` que si nul `CLAUDE.md`, `.claude/CLAUDE.md` ou `CLAUDE.local.md` ne se trouve dans le dossier où il est lancé ou au-dessus ([sa documentation](https://code.claude.com/docs/en/memory.md), lue le 27 décembre 2026). Si donc votre équipe a un `AGENTS.md` et pas de `CLAUDE.md`, votre `CLAUDE.local.md` le réduirait au silence, à moins que vos propres réglages ne fassent charger les deux à Claude Code. Rendez-lui la parole par une ligne de votre fichier, sans rien perdre de ce que vous pouvez déjà y avoir :

```bash
printf '\n@AGENTS.md\n' >> CLAUDE.local.md
```

four-loops écrit la page au-dessous de cette ligne, qu’il conserve. Si votre équipe écrit un `AGENTS.md` plus tard, ajoutez la ligne à ce moment-là.

Une fois que vous avez suivi le reste de ce guide, `git status` ne montre rien de nouveau. Vérifiez-le avant votre prochain commit.

## Écrire le premier mot

Prenez un mot sur lequel vos agents se trompent, un seul. Copiez ce qui suit dans `docs/words/basket/CONCEPT.md`, puis récrivez-le pour qu’il dise ce que le mot signifie dans votre projet. Toutes les sections sont [obligatoires](../reference/entry.md#le-nom-et-les-sections), hormis les deux qui portent sur les mots :

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for.

## State

- For each item in the basket: how many of it.

## Actions

- put (item): one more of this item is in the basket.
- take out (item): one fewer is.
- empty: nothing is left in it.

## Words to use

- basket

## Words to avoid

- cart: say basket
- trolley: say basket
- bag: say basket

## What it is not

A record of what was bought.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

Un agent peut écrire ce texte pour vous, sous le nom de `CONCEPT.proposed.md`, dans le même dossier. Dans un cas comme dans l’autre, lisez-le, puis acceptez-le, ce qui écrit aussi la page :

```console
$ four-loops accept
...
> yes
Accepted: Basket.

Git ignores .four-loops/accepted/basket.toml, CLAUDE.local.md, docs/words/basket/CONCEPT.md: no other worktree and no clone will have it.
```

## Voir ce que reçoit un agent

Ouvrez une nouvelle session, puisqu’un agent lit la page au début de la sienne. `CLAUDE.local.md` contient maintenant [la page](../reference/page.md#la-page-dun-projet-sans-cloisons), dont la dernière ligne est celle de votre mot :

```markdown
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket). Done by it alone: deciding what somebody is about to pay for.
```

Un agent, comme vous-même, peut demander où l’autre mot figure dans le code :

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/__init__.py:2: Cart (class)
src/groceries/__init__.py:6: CartManager (class)
src/groceries/api.py:1: CartItemDTO (class)
```

Après avoir changé une notice à la main, lancez `four-loops check` : il dit que la notice vous attend et `accept` récrit la page.

## Savoir ce qui manque

- **Rien n’empêche un agent de changer une notice**, hormis la phrase de la page qui dit qui en répond. Le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> dit après coup qu’une notice a changé depuis que vous l’avez acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup>. C’est `four-loops init` qui donne le guichet, lequel refuse une telle modification et, ici, ne surveillerait que `docs/words/`.
- **On ne dit rien à un agent du nom qu’il ajoute.** Même avec le guichet, il en va ainsi dans un projet sans cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>.
- **Rien ne dit si cela est utile.** Au bout de deux semaines, cherchez le mot à éviter dans ce que vos agents ont écrit. S’il est aussi fréquent qu’avant, retirez les mots.

## Les donner au projet

Une fois que vos collègues sont d’accord et que les notices disent qui en répond :

1. Ôtez la page de `CLAUDE.local.md`, d’un repère<sup>[📚](../lexicon.md#repère "marker")</sup> à l’autre. Le contrôle ne vous avertirait pas d’une page laissée là. Si ce fichier ne contient rien d’autre qui soit à vous, supprimez-le.
2. Ôtez les quatre lignes de l’`info/exclude` de git, hormis celle de `CLAUDE.local.md` si vous gardez ce fichier. Ôtez la ligne `page` de `four-loops.toml`.
3. Lancez `four-loops page`, qui l’écrit dans `AGENTS.md`.
4. Si le projet a un `CLAUDE.md`, ajoutez-y la ligne `@AGENTS.md`, à moins qu’elle n’y soit déjà.
5. Validez `four-loops.toml`, `AGENTS.md`, `docs/words/` et `.four-loops/`.

## Le retirer

```bash
rm -r four-loops.toml docs/words .four-loops
rm -rf "$(git rev-parse --git-common-dir)/four-loops"
```

La seconde ligne supprime [le journal](../reference/journal.md), qui se trouve dans le dossier propre de git et sert tout le dépôt : omettez-la si un autre projet de ce dépôt, ou un autre arbre de travail, emploie four-loops. Ôtez ensuite la page de `CLAUDE.local.md` ou d’`AGENTS.md`, d’un repère à l’autre, avec la ligne `@AGENTS.md` si vous l’aviez ajoutée, ainsi que vos quatre lignes d’`info/exclude`. Rien d’autre n’a été écrit.

## Passer aux cloisons

Si le projet devient de ceux que vous rangez selon leurs concepts<sup>[📚](../lexicon.md#concept "concept")</sup>, nommez `syncs` et `shared` dans `four-loops.toml`, déplacez chaque notice dans le dossier de son code et lancez `four-loops init` suivi de son langage, `rust`, `python` ou `clojure`, qui donne le guichet et les compétences. [Ranger du code existant sous ses concepts](bring-existing-code-under-its-concepts.md) dit le reste.

<!-- translates 9e881bd0c05b968c4412e0bc925e5c3f46d23e77 -->
