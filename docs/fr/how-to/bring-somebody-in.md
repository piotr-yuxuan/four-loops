# Faire entrer quelqu’un dans un projet

Au terme de ce guide, une personne qui n’a jamais vu le projet saura dire à quoi sert chacune de ses idées et où doit aller un changement, sans avoir encore lu beaucoup de code. Comptez une matinée. Ce guide s’adresse à quiconque répond d’un projet qui a des [notices](../reference/entry.md) et veut qu’une autre personne y travaille ou le reprenne. [Un agent](#un-agent) n’a besoin de rien de tout cela : il lit de lui-même la page des mots.

```mermaid
sequenceDiagram
  actor You as Vous
  actor Them as Le nouveau venu
  participant Entries as Les notices
  You->>Entries: les mettre en ordre : four-loops check
  Them->>Entries: lire chacune, une demi-heure
  Them->>You: redire le but de chacune, avec ses mots
  You->>Them: deux cas à la frontière de chaque idée
  Them->>You: quelle idée répond et ce qui s’ensuit
  Them->>Entries: proposer ce sur quoi il a buté
```

## 1. Mettre les notices en ordre

Un texte qui ne compte plus induirait en erreur le nouveau venu :

```console
$ four-loops check
...
passed; nothing awaits the owner
```

Si quelque chose vous attend, acceptez-le ou déclinez-le d’abord. Il se peut aussi qu’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> ne réponde plus au code sans que personne s’en soit aperçu : demandez-vous, pour chacune, si le programme fait encore ce qu’elle dit et, sinon, [changez-en le sens](change-what-a-concept-means.md).

## 2. Le laisser lire, dans cet ordre

1. **La page des mots**, dans `AGENTS.md` : une ligne pour chaque idée, soit tout le projet en une minute.
2. **Chaque notice**, `CONCEPT.md`, à commencer par celles dont parlent les autres. Huit notices font quelque 1 400 mots.
3. **Les synchronisations**<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>, par les seuls noms de leurs fichiers, si le projet a des cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>. Dans `src/groceries/syncs/`, un fichier nommé `paying_empties_it.py` dit que le panier se vide quand on en paie la commande.

Demandez-lui de noter chaque mot qu’il lui a fallu deviner et, pour l’heure, de n’ouvrir rien d’autre du code.

## 3. Les lui faire redire

Pour chaque idée, il dit de mémoire ce que le programme ne ferait plus pour personne si elle disparaissait. Écoutez sa réponse :

| Ce que vous entendez | Ce qu’il faut en conclure |
|---|---|
| le but, en d’autres termes | il a saisi l’idée |
| ce que le programme conserve : « une commande est une ligne avec une date » | il a lu *State* et passé *Purpose* : montrez-lui l’idée à l’œuvre, par l’*Operational principle* |
| une chose vraie qu’aucune notice ne dit | elle manque à la notice : notez-la pour l’étape 5 |

## 4. Lui soumettre des cas

Lire donne le sentiment de comprendre ; un cas fait voir ce qu’il en est. Prenez-en deux pour chaque idée, l’un qui en relève et l’autre qui lui échappe de peu, tirés de ce que la notice dit sous *What it is not*. Pour le programme qui fait les commissions :

> Le réseau est coupé pendant qu’Ada paie et elle appuie de nouveau sur le bouton. Le soir, elle demande ce qu’elle a payé. Que lit-elle, et quelle idée lui répond ?

> Ada a une brique de lait dans son panier et rachète les commissions de la semaine passée, lait compris. Combien de briques voit-elle, et quelle idée en décide ?

<details><summary>À quoi s’attendre</summary>

- *Order*, la commande, répond au premier : un seul paiement, puisqu’une commande ne se paie qu’une fois. « C’est *Basket* » est l’erreur courante, celle-là même d’où naît une `CartTransaction` ;
- *Basket*, le panier, répond au second : deux, puisque les articles de la semaine passée rejoignent ceux qui sont là.

</details>

Si une réponse est fausse alors que la notice donne la bonne, lisez la phrase ensemble. Si deux réponses sont l’une et l’autre défendables, vous avez trouvé un point dont le projet n’a jamais décidé : faites-en [une question](answer-a-question.md).

## 5. Consigner ce sur quoi il a buté

Un jour ou deux seulement, le nouveau venu voit ce que vous ne pouvez plus voir. Faites-lui tirer de chaque achoppement une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup>, placée à côté de la notice, sous le nom de `CONCEPT.proposed.md`. Vous l’acceptez<sup>[📚](../lexicon.md#accepter "accept")</sup> ensuite, ou non :

```console
$ four-loops accept
```

La compétence `/cold-reader` demande la même chose, à toute heure, à des inconnus qui sont des agents.

## 6. Lui donner un premier changement

Choisissez-en un qui touche à deux idées et demandez-lui, avant qu’il n’ouvre un éditeur, à quel dossier revient chaque partie et ce qui s’écrit entre les deux. Deux commandes lui permettent de se contrôler lui-même :

```console
$ four-loops ask result
$ four-loops check
```

La première dit ce qu’un mot veut dire ici et quels noms le portent. La seconde dit si une importation mène d’une idée à une autre.

## Transmettre le projet

- **La personne qui répond des mots change et nul fichier ne dit de lui-même qui elle est.** L’enregistrement d’une acceptation contient la date et vos mots ; le nom est dans le commit qui l’apporta. Dites de qui il s’agit désormais, dans `AGENTS.md` ou, avec [les mots seuls](take-the-words-alone.md), dans le `README.md` placé à côté des notices.
- **Faites parcourir au nouveau propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> les étapes 2 à 4, puis faites-lui changer une phrase de sa main**, si brève soit-elle, et l’accepter. Qui n’a jamais tapé `yes` tiendra toujours les textes pour les vôtres.
- **Laissez ouvertes les questions<sup>[📚](../lexicon.md#question "question")</sup> ouvertes.** Ce sont les décisions que vous n’avez pas prises : `four-loops question show` en donne la liste, sans la recommandation.

## Un agent

- **Il lit la page des mots au début de sa session**, pourvu qu’il lise `AGENTS.md` ou un `CLAUDE.md` qui l’importe.
- **Dans Claude Code, il reçoit la notice entière** quand il ouvre un fichier du dossier d’une idée par les outils mêmes de l’éditeur et non par le shell ; ses sous-agents `Explore` et `Plan`, qui ne lisent pas les instructions du projet, reçoivent la page par [le guichet (*hook*)](../reference/hook.md). Avec les mots seuls, il n’a ni l’un ni l’autre de ces secours.
- **À un agent d’une autre sorte**, une ligne suffit : *lisez `AGENTS.md` et lancez `four-loops ask <word>` avant de nommer quoi que ce soit.*

<!-- translates b9b64e8aaaef7f207e02904eaf579aa150308b87 -->
