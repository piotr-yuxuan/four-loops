# Faire entrer quelqu’un dans un projet

Au terme de ce guide, une personne qui n’a jamais vu le projet sait dire à quoi sert chacune de ses idées et où un changement a sa place, avant d’avoir lu beaucoup de code. Comptez une matinée. Ce guide s’adresse à quiconque répond d’un projet qui a des [notices](../reference/entry.md) et veut qu’une autre personne y travaille ou le reprenne. [Un agent](#un-agent) n’a besoin de rien de tout cela : il lit de lui-même la page des mots.

```mermaid
sequenceDiagram
  actor You as Vous
  actor Them as Le nouveau venu
  participant Entries as Les notices
  You->>Entries: les mettre en ordre : four-loops check
  Them->>Entries: lire chacune, une demi-heure
  Them->>You: redire le but de chacune, dans ses propres mots
  You->>Them: deux cas à la frontière de chaque idée
  Them->>You: quelle idée répond et ce qui s’ensuit
  Them->>Entries: proposer ce sur quoi il a buté
```

## 1. Mettre les notices en ordre

Un texte qui ne compte plus enseignerait au nouveau venu une chose fausse :

```console
$ four-loops check
...
passed; nothing awaits the owner
```

Si quelque chose vous attend, acceptez-le ou déclinez-le d’abord. Il se peut aussi qu’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> ait cessé d’être vraie du code sans que personne s’en aperçoive : demandez-vous de chacune si le programme fait encore cela et [changez-en le sens](change-what-a-concept-means.md) où il ne le fait plus.

## 2. Le laisser lire, dans cet ordre

1. **La page des mots**, dans `AGENTS.md` : une ligne pour chaque idée, soit tout le projet en une minute.
2. **Chaque notice**, `CONCEPT.md`, à commencer par celles dont parlent les autres. Huit d’entre elles font quelque 1 400 mots.
3. **Les synchronisations**<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>, par les seuls noms de leurs fichiers, si le projet a des cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>. Dans `src/groceries/syncs/`, un fichier nommé `paying_empties_it.py` dit que le panier est vidé quand sa commande est payée.

Demandez-lui de noter chaque mot qu’il lui a fallu deviner et de n’ouvrir encore aucun autre code.

## 3. Les lui faire redire

Pour chaque idée, il dit, sans regarder, ce que le programme ne ferait plus pour personne si l’idée disparaissait. Écoutez ce qui vient :

| Ce que vous entendez | Ce que cela dit |
|---|---|
| le but, en d’autres mots | il l’a saisie |
| ce que le programme conserve : « une commande est une ligne avec une date » | il a lu *State* et manqué *Purpose* : contez-lui son histoire, l’*Operational principle* |
| une chose vraie qu’aucune notice ne dit | elle manque à la notice : notez-la pour l’étape 5 |

## 4. Lui soumettre des cas

Lire donne le sentiment de comprendre ; un cas montre la différence. Prenez-en deux pour chaque idée, l’un au-dedans et l’autre juste au-dehors, tirés de ce que la notice dit sous *What it is not*. Pour le programme qui fait les commissions :

> Le réseau tombe pendant qu’Ada paie et elle appuie de nouveau sur le bouton. Le soir, elle demande ce qu’elle a payé. Que lit-elle, et quelle idée lui répond ?

> Ada a une brique de lait dans son panier et rachète les commissions de la semaine passée, lait compris. Combien de briques voit-elle, et quelle idée en décide ?

<details><summary>À quoi s’attendre</summary>

- *Order*, la commande, répond au premier : un seul paiement, puisqu’une commande ne se paie qu’une fois. « C’est *Basket* » est l’erreur courante, celle-là même qui écrit une `CartTransaction` ;
- *Basket*, le panier, répond au second : deux, puisque les articles de la semaine passée rejoignent ceux qui sont là.

</details>

Si une réponse est fausse et que la notice le dise bel et bien, lisez la phrase ensemble. Si deux réponses sont l’une et l’autre défendables, vous avez trouvé une chose que le projet n’a jamais décidée : faites-en [une question](answer-a-question.md).

## 5. Garder ce sur quoi il a buté

Un nouveau venu voit, pour un jour ou deux seulement, ce que vous ne pouvez plus voir. Faites-lui écrire chaque achoppement en une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup>, à côté de la notice, sous le nom de `CONCEPT.proposed.md`. Vous l’acceptez<sup>[📚](../lexicon.md#accepter "accept")</sup> ensuite, ou non :

```console
$ four-loops accept
```

La compétence `/cold-reader` demande la même chose à des inconnus qui sont des agents, à toute heure.

## 6. Lui donner un premier changement

Choisissez-en un qui touche à deux idées et demandez-lui, avant qu’il n’ouvre un éditeur, à quel dossier revient chaque partie et ce qui s’écrit entre les deux. Il se contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> lui-même par deux commandes :

```console
$ four-loops ask result
$ four-loops check
```

La première dit ce qu’un mot veut dire ici et quels noms le portent. La seconde dit si une importation est passée d’une idée dans une autre.

## Transmettre le projet

- **La personne qui répond des mots change et nul fichier ne dit de lui-même qui elle est.** L’enregistrement d’une acceptation contient un jour et vos mots ; le nom est dans le commit qui l’apporta. Dites qui c’est désormais, dans `AGENTS.md` ou, avec [les mots seuls](take-the-words-alone.md), dans le `README.md` placé à côté des notices.
- **Faites parcourir au nouveau propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> les étapes 2 à 4, puis faites-lui changer une phrase de sa main**, si brève soit-elle, et l’accepter. Qui n’a jamais tapé `yes` prendra les textes pour les vôtres.
- **Laissez ouvertes les questions<sup>[📚](../lexicon.md#question "question")</sup> ouvertes.** Ce sont les décisions que vous n’avez pas prises : `four-loops question show` en donne la liste, sans la recommandation.

## Un agent

- **Il lit la page des mots quand sa session commence**, là où il lit `AGENTS.md` ou un `CLAUDE.md` qui l’importe.
- **Dans Claude Code, il reçoit la notice entière** quand il ouvre un fichier du dossier d’une idée par les outils propres de l’éditeur et non par le shell ; ses sous-agents `Explore` et `Plan`, qui ne lisent pas les instructions du projet, reçoivent la page par [le guichet (*hook*)](../reference/hook.md). Avec les mots seuls, il n’a aucun de ces deux secours.
- **À un agent d’une autre sorte**, une ligne suffit : *lisez `AGENTS.md` et lancez `four-loops ask <word>` avant de nommer quoi que ce soit.*

<!-- translates 9fd8281f0f9a1738de0342ab1d4af2be405b7513 -->
