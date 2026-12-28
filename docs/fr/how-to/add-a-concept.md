# Ajouter un concept à un projet qui en a déjà

Au terme de ce guide, votre projet compte une [notice](../reference/entry.md) de plus, que vous avez acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup>, et tout agent en trouve la ligne dans la page des mots, au sein d’`AGENTS.md`. Ce guide vous sert quand le projet a des concepts<sup>[📚](../lexicon.md#concept "concept")</sup> et que l’une de ses idées n’a pas de notice<sup>[📚](../lexicon.md#notice "entry")</sup>. Pour un projet qui n’en a aucun, [trouvez ses concepts](find-a-projects-concepts.md) ; si le concept est déjà là et doit changer, [changez-en le sens](change-what-a-concept-means.md).

L’exemple est `groceries`, qui a les notices de *Basket*, le panier, et d’*Order*, la commande. Vous les avez acceptées il y a quelque temps et vous voulez à présent que le programme sache ce qu’il y a déjà à la maison.

## Nommer l’idée

Lancez Claude Code à la racine du projet et nommez l’idée en tapant la commande, avec ce à quoi elle sert :

> /concept-design Pantry : ce qu’il y a à la maison, afin que rien ne soit acheté deux fois ni oublié

Il n’y a pas lieu de relancer `four-loops init` dans le projet. L’agent trouve les notices qui sont là et ne vous demande donc pas les mots de tout le projet. Il les lit, ainsi que le code qui touche à ce qu’il y a à la maison, où des agents ont pu laisser un `InventoryService` ou un `StockManager`.

## Juger les cas

Choisissez l’issue<sup>[📚](../lexicon.md#issue "ending")</sup> que vous avez en tête dans [chaque cas que l’agent vous soumet](find-a-projects-concepts.md#juger-un-cas-à-la-fois). Ils viennent un à un, à commencer par ceux qui se tiennent à la frontière<sup>[📚](../lexicon.md#frontière "edge")</sup> entre la nouvelle idée et les autres : quand une commande est livrée, le garde-manger en contient-il les articles de lui-même, ou seulement une fois que quelqu’un les a rangés ?

L’agent écrit une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> dans un nouveau dossier, `src/groceries/pantry/` : `CONCEPT.proposed.md` et, où une phrase peut être mise à l’épreuve, `CONCEPT.proposed.als`. En Clojure, un concept de deux mots, tel *Shopping list*, a pour dossier `shopping_list/`, dont l’espace de noms est `groceries.shopping-list`. L’agent en écrit une autre à côté de chaque notice que vos réponses modifient. Aucune des notices que vous avez acceptées ne change tant que vous ne l’avez pas dit.

## L’accepter dans un terminal

Lancez la commande que donne la dernière ligne du contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>, comme [au terme de la première séance](find-a-projects-concepts.md#finir-dans-un-terminal) :

```console
$ four-loops check
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

Lancez ensuite la ligne `git` qu’elle affiche. Dans la page des mots, au sein d’`AGENTS.md`, la ligne de *Pantry*, le garde-manger, qui n’en donnait que le nom, dit maintenant à quoi il sert et l’agent peut commencer son code.

## Ou écrire la notice vous-même

Écrivez un `CONCEPT.md` dans un nouveau dossier, puis lancez `four-loops page`, puis `four-loops accept`. [La notice d’un concept](../reference/entry.md) en donne une entière d’où partir, ainsi que ses sections obligatoires.

## Voir aussi

- [Ranger du code existant sous ses concepts](bring-existing-code-under-its-concepts.md), si le projet contient déjà du code de la nouvelle idée ;
- [Ce qui franchira une cloison](../reference/walls.md#ce-qui-franchira-une-cloison) : les importations à réparer avant votre oui.

<!-- translates c3ab876c580f77ab521befeab7ace7abf4a646fe -->
