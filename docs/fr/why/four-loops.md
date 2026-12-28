# Quatre boucles, et l’effort va dans les deux sens

**Entre ce que vous voulez dire et ce que fait votre programme, le sens change quatre fois de mains et peut chaque fois se perdre, à l’aller comme au retour.** Les agents vous comprennent mal, chacun l’a vu. Mais vous perdez aussi prise sur ce qu’ils écrivent et vos propres mots changent de sens sous vos yeux mêmes. four-loops place une petite boucle<sup>[📚](../lexicon.md#boucle "loop")</sup> à chacun de ces quatre passages, afin que vos agents et vous finissiez par vous accorder sur le même sens.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/four-loops-dark.svg">
  <img alt="Quatre éléments en anneau : vous, vos mots, les agents, le code. Entre deux voisins court une boucle, dans un sens à partir de vous et dans l’autre vers vous. Décider : vous dites ce qu’une idée veut dire et un petit cas l’éprouve. Dire : les agents la lisent d’abord et une proposition revient quand une demande y ajoute. Contrôler : ils écrivent avec vos mots et l’on nomme ce qui s’en écarte. Comprendre : vous cherchez une idée dans le code et vous y retrouvez vos propres mots." src="../diagrams/four-loops-light.svg">
</picture>

## La dilution, ou ce qui se perd

Un bon programme repose sur quelques concepts<sup>[📚](../lexicon.md#concept "concept")</sup> puissants, dont chacun porte un sens profond et précis. Un sens est *profond* quand il tranche des cas que nul n’avait énumérés : de *une commande ne se paie qu’une fois*, il s’ensuit que du lait ajouté à une commande déjà payée constitue une seconde commande. Un concept est *puissant* quand il permet d’énoncer une grande part du programme.

C’est par dilution<sup>[📚](../lexicon.md#dilution "dilution")</sup> qu’un tel programme se change en un gros programme que nul ne peut plus sonder. Elle est de deux sortes :

- **La dilution conceptuelle : une seule idée, plusieurs noms.** `Basket`, `Cart`, `Trolley`, `BasketV2` et `ShoppingBagService` contiennent tous ce que quelqu’un est sur le point d’acheter, chacun un peu autrement, aucun en entier.
- **La dilution sémantique : un seul nom, plusieurs idées.** Un *article* est une ligne de votre liste, un produit en rayon et une ligne du ticket. Le mot se lit toujours partout, mais il en dit moins chaque fois.

Elles s’entretiennent l’une l’autre. Qui rencontre trois noms faibles en ajoute un quatrième ; qui rencontre un mot vague lui fait dire une chose de plus.

## Vos agents diluent ce que vous voulez dire

Un agent devine souvent là où il devrait demander. En 2024, des chercheurs rendirent ambigus, incomplets ou contradictoires des énoncés de programmation : plus de 60 % des réponses des modèles de langage furent du code, non une question ([Wu et Fard](https://arxiv.org/abs/2406.00215)). En outre, un agent copie le projet qu’il trouve, de sorte qu’un seul nom égaré a bientôt de la compagnie : [Une idée, un nom](one-idea-one-name.md#comment-le-mal-se-propage) en suit un à travers un petit programme.

## Et vous aussi

Voici une semaine où chaque décision est sensée :

| Jour | Ce qui arrive | Ce que *livrée* veut dire |
|---|---|---|
| Lundi | Vous demandez à un agent que l’écran signale quand une commande est livrée : une fois que tout est à votre porte. | tout est là |
| Mercredi | Le magasin n’a plus de coriandre et la commande passe pour échouée. C’est sévère, dites-vous : qu’on la tienne pour livrée. | presque tout est là |
| Vendredi | La moitié des commissions manquent. L’écran dit « livrée » : c’est ce que l’agent a compris mercredi. | la camionnette est passée |
| Samedi | Vous n’avez pas regardé dans le réfrigérateur, puisque la commande était livrée. Vos invités sont à table. | tout est là, dans votre souvenir |

À voir les effets d’un mot sur votre programme, vous en avez changé le sens, comme fait tout le monde, sans vous en apercevoir. Il n’y a pas de dîner.

La recherche éclaire une partie de tout cela :

- **Vos demandes changent à mesure que vous en voyez le résultat.** Dans une petite étude, des personnes qui jugeaient ce qu’un modèle de langage avait produit eurent besoin de critères, que l’exercice même du jugement modifia. Les auteurs nomment cela *dérive<sup>[📚](../lexicon.md#dérive "drift")</sup> des critères* et concluent que l’on ne saurait fixer tout à fait des critères avant d’avoir vu le résultat ([Shankar et autres](https://arxiv.org/abs/2404.12272)). Il faut donc que vos notices<sup>[📚](../lexicon.md#notice "entry")</sup> soient aisées à changer et qu’un changement se voie.

- **Vos mots sont moins partagés que vous ne le croyez.** On a constaté que les noms communs eux-mêmes ont, d’une personne à l’autre, au moins dix à trente sens dont la différence se mesure ([Martí et autres](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10320827/)). Employer le même mot n’est pas encore vouloir dire la même chose.

- **Vous ne possédez pas ce que vous n’avez pas pensé jusqu’au bout.** Peter Naur soutint en 1985 qu’un programme est avant tout [une théorie dans l’esprit de ceux qui l’ont fait](https://pages.cs.wisc.edu/~remzi/Naur.pdf), qu’aucun document ne contient en entier. Cinquante-deux ingénieurs apprirent une bibliothèque nouvelle, certains avec un assistant capable d’écrire le code ; à l’épreuve qui suivit, ceux-ci obtinrent 50 % et les autres 67 % ([Shen et Tamkin](https://www.anthropic.com/research/AI-assistance-coding-skills)). Margaret-Anne Storey nomme *[dette cognitive](https://arxiv.org/abs/2603.22106)* la compréhension qui s’érode dans une équipe. Aucun test ne la signale.

Donner aux agents de meilleures instructions ne remédie qu’à la première moitié du mal. Pour l’autre, il faut que quelque chose vous revienne.

## Les quatre boucles

### 1. Décider, entre vous et vos mots

**Aller :** vous dites ce qu’une idée veut dire, dans une [notice](../reference/entry.md) d’une page environ, que votre `yes` fait vôtre.

**Retour :** quand une phrase laisse un doute, un agent peut vous soumettre [un petit cas à deux issues](../reference/questions.md), entre lesquelles vous choisissez.

Supposez que la notice de *Delivery*, la livraison, dise : *une commande n’est livrée que s’il n’y manque rien.* Le mercredi, votre demande contredit cette phrase ; un agent qui l’a lue peut vous le dire. Peut-être déciderez-vous qu’une commande peut aussi arriver *en partie*, avec la mention de ce qui manque. Le vendredi, l’écran affiche alors *en partie* et la liste ; vous passez chez l’épicier du coin.

### 2. Dire, entre vos mots et les agents

**Aller :** avant d’écrire, les agents lisent dans `AGENTS.md` [une ligne pour chaque concept](../reference/page.md).

**Retour :** quand une demande ajoute à un sens, il revient à l’agent de [proposer la phrase](../reference/acceptance.md), qui attend alors votre `yes`. Lors de [notre essai](../../../evals/RESULTS.md), 12 agents sur 53 le firent, pour 5 des 21 demandes.

### 3. Contrôler, entre les agents et le code

**Aller :** l’agent écrit, avec vos mots.

**Retour :** l’on nomme ce qui s’en écarte. Lancez le [contrôle](../reference/commands.md#check) avant chaque commit : il relève le texte qui a changé sans vous et, si vous en avez, les [cloisons](../reference/walls.md) franchies et les [assertions](what-a-claim-is-worth.md) mises en défaut. Avec des cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>, Claude Code reçoit en outre une [remarque](../reference/advice.md) dès la modification qui nomme un type d’un mot que vous évitez, pourvu qu’il la fasse avec ses propres outils et non depuis le shell.

C’est la boucle la plus courte, celle aussi qui tourne le plus souvent.

### 4. Comprendre, entre le code et vous

**Aller :** vous cherchez une idée, par son nom.

**Retour :** vous retrouvez vos propres mots. `four-loops ask basket` dit ce que le mot veut dire ici et, en Rust, en Python ou en Clojure, quels types et quelles fonctions le contiennent. Si le code est [rangé selon ses concepts](../how-to/bring-existing-code-under-its-concepts.md), un seul dossier contient l’idée et sa notice dit à quoi elle sert. Quand vous ne reconnaissez plus vos idées dans du code en Rust, en Python ou en Clojure, [notre compétence pour Claude Code](../how-to/look-for-ideas-that-drifted.md) le lit au regard de vos notices, répare ce qu’elles tranchent déjà et vous interroge sur le reste.

## Demandez aussi des explications et des schémas

Ce qui vous revient ne vaut que ce que vous en comprenez. Aussi four-loops s’en tient-il, pour sa part, à peu de chose : une ligne par concept, un cas à la fois et une notice qui se lit sans aucun code. Il n’écrit aucune explication de votre programme et n’en dessine aucun schéma.

Demandez les unes et les autres à vos agents, comme vous leur demandez des tests : une page qui dise comment une chose fonctionne et pourquoi, un schéma de tout ce qu’un nouveau venu doit se figurer, avec les mots de vos notices. C’est ainsi que furent faites ces pages. La plupart ont leur schéma et [Quarto](https://quarto.org) en fait un livre. Quand vous ne parvenez pas à suivre une explication, ne vous en prenez pas à vous-même : la faute en est à la page ou au programme.

## Ce que l’on sait et ce que l’on ignore

- **Les études ci-dessus portent sur des personnes et des modèles, non sur four-loops.** Plusieurs sont petites et quelques-unes sont des prépublications ou des articles de réflexion.
- **Ce que nous avons mesuré concerne surtout la première moitié**, à savoir si les agents s’en tiennent à vos mots : [Ce qu’il apporte](what-it-brings.md).
- **Nul n’a mesuré si four-loops vous conserve la maîtrise de votre propre programme.** Nous n’en connaissons aucune mesure reconnue. Ce qui s’en approche le plus est [le récit](written-again-from-seven-ideas.md) de ce qu’il advint d’un autre programme du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> de four-loops, à qui l’on demanda à quoi ce programme servait et qui le fit récrire d’après sept idées.

[La conception par concepts](concept-design.md) dit d’où vient l’idée de concept ; [Comment les parties œuvrent ensemble](how-the-parts-work-together.md) montre ce qui fait tourner chaque boucle.

<!-- translates 72f95d5a0616970a391d8806fb517489935887e6 -->
