# Trouver les concepts d’un projet

Au terme d’une seule séance avec un agent, votre projet a quelques [notices](../reference/entry.md), une pour chacune de ses idées, qui attendent votre oui. La séance dure une heure environ. Ce guide vous sert quand le projet n’a encore aucune notice<sup>[📚](../lexicon.md#notice "entry")</sup>, qu’il soit neuf ou plein de code.

Trois cas ont leur propre guide :

- **Le projet a des notices et il lui en manque une** : [ajoutez un concept](add-a-concept.md) ;
- **Il a déjà un glossaire**, tel `docs/concepts.md` : lisez la séance ci-dessous, puis [Changer un glossaire en notices](turn-a-glossary-into-entries.md), qui dit ce qui diffère pour vous ;
- **Vous ne pouvez pas ranger son code par concepts**<sup>[📚](../lexicon.md#concept "concept")</sup>, comme dans un projet que vous partagez au travail : [prenez les mots seuls](take-the-words-alone.md).

Qui fait quoi :

```mermaid
sequenceDiagram
  actor You as Vous
  participant Agent
  participant Readers as Quatre autres agents
  participant T as Votre terminal
  You->>Agent: cinq à dix mots, de mémoire
  Agent->>Agent: lit la documentation et le code
  Agent->>You: un petit tableau de concepts
  loop sept cas au plus
    Agent->>You: un cas, deux issues
    You->>Agent: ce qui devrait arriver
  end
  Agent->>Readers: chaque notice et rien d’autre
  Readers->>Agent: ce qu’ils ont compris
  You->>T: four-loops accept
  T->>You: chaque notice, pour votre oui ou votre non
```

L’exemple est un petit programme en Python, `groceries`, qui fait les commissions d’une maisonnée. Des agents en ont écrit la plus grande part et personne n’a encore dit quelles en sont les idées.

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## Avant de commencer

Donnez au projet ce dont four-loops a besoin, depuis sa racine. S’il a un `four-loops.toml`, c’est chose faite : passez à la séance. La commande ne remplace aucun de vos fichiers :

```console
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
completed: AGENTS.md
...
created: four-loops.toml
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

Pour un projet en Rust, c’est `four-loops init rust` ; en Clojure, `four-loops init clojure`. Parmi [ce qu’elle donne](../reference/template.md) se trouvent les réglages, qui disent où les concepts doivent loger, et les deux compétences de cette séance : `concept-design`, qui la conduit, et `cold-reader`, qui en lit le résultat. Ajoutez-les à git avec la ligne qu’affiche `init`, puis validez.

Dans un projet qui a du code, `init` dit aussi quels dossiers elle a choisis pour les concepts. Si votre projet a ses propres règles sur la place du code, réglez d’abord ce point : [Dans un projet découpé en strates](in-a-project-cut-into-layers.md) montre comment.

## Commencer la séance

Lancez Claude Code à la racine du projet et tapez `/concept-design`. L’agent regarde d’abord si le projet énonce ses idées quelque part. S’il ne le fait pas, l’agent ne lit pas plus avant et demande :

> Avant que je ne regarde plus loin : quels sont les cinq à dix mots qui nomment ce que ce projet fait pour quelqu’un ? Une ligne pour chacun, le mot et ce à quoi il sert. Si vous préférez voir d’abord les miens, dites-le.

## Répondre de mémoire

Écrivez ce qui vous vient à l’esprit, sans ouvrir le code. Ce que vous omettez et ce sur quoi vous hésitez sert l’agent autant que le reste :

> - basket, le panier : ce que je suis sur le point d’acheter
> - pantry, le garde-manger : ce qu’il y a à la maison, pour ne pas l’acheter deux fois
> - checkout, la caisse : où je paie et où les choses se gâtent
> - shopping, les commissions : tout cela

L’agent interroge avant de lire afin que vous entendiez d’abord vos propres mots et non ceux vers lesquels le code a dérivé<sup>[📚](../lexicon.md#dérive "drift")</sup>.

## Regarder le tableau

L’agent revient avec un tableau, une fois qu’il a lu la documentation et les noms du code. Posez une seule question à chaque ligne : si le programme cessait de le faire, cela vous manquerait-il ?

| Concept | But | Dossier | Ce qu’il rassemble |
|---|---|---|---|
| Basket | contenir ce que quelqu’un est sur le point d’acheter, afin qu’il paie ce qu’il voit | `src/groceries/basket/` | `Cart` et `CartManager` de `cart.py`, `TrolleyV2` d’`offers.py`, `ShoppingBagDTO` d’`api.py` |
| Order | fixer une seule fois ce que quelqu’un achète et ce qu’il en a payé | `src/groceries/order/` | `Checkout` de `checkout.py`, `PurchaseStatus` d’`api.py` |
| Pantry | savoir ce qu’il y a à la maison, afin que rien ne soit acheté deux fois ni oublié | `src/groceries/pantry/` | `stock.py`, `InventoryService` d’`api.py` |

- **Si cela ne devait pas vous manquer, ce n’est pas un concept.** Dites-le ;
- **Si vous ne pouvez pas dire dans vos propres mots ce que signifie une ligne, dites-le aussi** : c’est à l’agent d’en trouver de meilleurs.

Sous le tableau, l’agent dit où il s’est écarté de vous :

> Vous avez dit *checkout*. Le code s’en sert pour une page de l’écran ; je propose donc *order*, la commande, pour ce qui est passé et payé. *Shopping* n’a pas de notice à lui : on n’en fait rien d’autre que remplir un panier et le payer, et les deux notices en parlent.

<details><summary>Un de vos tests énumère ou mesure les sources</summary>

L’agent écrit ses propositions<sup>[📚](../lexicon.md#proposition "proposal")</sup> dans les dossiers du tableau, parmi vos sources, puis lance les contrôles propres du projet. Un tel test peut refuser des fichiers qui ne sont pas du code. L’agent lui fait alors ignorer ces fichiers-là, par leur nom, et rien d’autre, puis il vous le dit.

</details>

## Juger un cas à la fois

Choisissez l’issue<sup>[📚](../lexicon.md#issue "ending")</sup> que vous avez en tête. L’agent ne vous demande pas ce que vous pensez des notices. Il vous interroge sur les cas qu’elles laissent ouverts, un à la fois, sept au plus, dans la boîte de dialogue de Claude :

```text
Ada puts a carton of milk in her basket. Last week she bought two cartons of milk and a loaf. She presses the button that buys last week's shopping again, then looks at her basket. You choose what becomes of what was there.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Three cartons and the loaf: last week's items join those that are there.
    Nothing that she chose is lost, but she may have to take a carton out.
  Two cartons and the loaf: last week's items take the place of those that are there.
    She has last week's shopping and no more, but the carton that she had chosen is gone.
```

Ici, vous voulez dire que rien de ce que quelqu’un a choisi ne doit disparaître. Votre réponse est conservée et c’est alors seulement que vous lisez ce que l’agent aurait recommandé :

```text
four-loops: Your answer is kept: Three cartons and the loaf: last week's items join those that are there.
The recommendation was: Three cartons and the loaf: last week's items join those that are there.
Its reason: One carton too many is seen and taken out; one that vanished is noticed at breakfast.
To change your answer, say so.
```

L’agent inscrit ensuite la phrase dans la proposition et soumet le cas suivant. D’autres réponses conviennent aussi bien :

- **Dans vos propres mots**, comme à un collègue : « Ajoutez-les, je peux en retirer une. » L’agent l’enregistre pour vous, avec vos mots ([répondre à une question](answer-a-question.md)) ;
- **« Ni l’une ni l’autre », avec ce qui devrait arriver à la place.** Cette réponse montre souvent l’idée qui manquait ;
- **« Je ne comprends pas. »** L’agent revient avec un cas plus petit ;
- **« Assez pour aujourd’hui. »** Ce qui est tranché se trouve dans les propositions et un autre `/concept-design` reprend de là.

## Finir dans un terminal

Lisez le dernier message de l’agent : il dit ce que vos réponses ont changé, ce que vous seul pouvez faire et quelles phrases sont de lui et non de vous. Auparavant, l’agent a fait lire chaque notice par quatre autres, qui ne voient rien d’autre : c’est la compétence `cold-reader`. Deux disent ce qu’ils en ont compris et deux cherchent des phrases qui ne sauraient être toutes vraies. Il a réparé ce que tranchent le code ou vos propres mots et vous a demandé le reste.

Ce que vous seul pouvez faire tient dans la commande ou les commandes de la dernière ligne du contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>, dans leur ordre :

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
awaiting the owner: acceptance: Order has a proposal: src/groceries/order/CONCEPT.proposed.als, src/groceries/order/CONCEPT.proposed.md
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 3 await the owner: `cd '/home/me/groceries' && four-loops accept`
```

Tant qu’une question sur l’une de ces notices est ouverte, la ligne donne avant celle-ci la commande qui y répond : votre [réponse](answer-a-question.md) peut encore changer le texte.

Lancez-la vous-même. Elle vous montre un concept après l’autre et demande `yes` ou `no` après chacun :

- **Jugez la notice**, qui vient en dernier, entière, en mots ordinaires. Votre `yes` dit que ses phrases sont ce que vous voulez dire. Lisez avec le plus grand soin celles que l’agent a dites siennes : personne ne vous a interrogé à leur sujet ;
- **Rien ne vous oblige à lire les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> qui peuvent se trouver au-dessus.** Elles sont en Alloy, langage fait pour un programme, et chacune est placée sous la phrase de la notice qu’elle redit. Une ligne, au-dessus d’elles, dit si elles tiennent. Si elle dit que l’une ne tient pas, ne tapez rien et demandez le cas à l’agent.

Lancez ensuite la ligne `git` que la commande affiche à la fin, afin que votre oui soit conservé.

## Ensuite

- **Dans un projet qui a du code**, le code vient à présent se ranger sous ses concepts, [un à la fois](bring-existing-code-under-its-concepts.md) ;
- **Dans un projet neuf**, demandez le premier travail : l’agent trouve vos mots dans `AGENTS.md` ;
- **Quand une idée change plus tard**, [changez le sens du concept](change-what-a-concept-means.md) ou relancez `/concept-design` pour ce seul concept.

<!-- translates bb49f38fca578f17e17bb1c1032fdafa53caf0b5 -->
