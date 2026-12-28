# Quatre boucles, et l’effort va dans les deux sens

**Entre ce que vous voulez dire et ce que fait votre programme, le sens change quatre fois de mains et peut chaque fois se perdre, à l’aller comme au retour.** Les agents vous comprennent mal, chacun l’a vu. Mais vous perdez aussi prise sur ce qu’ils écrivent et vos propres mots changent de sens sous vos yeux mêmes. four-loops met une petite boucle<sup>[📚](../lexicon.md#boucle "loop")</sup> à chacun des quatre endroits, afin que vos agents et vous finissiez par tenir le même sens.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/four-loops-dark.svg">
  <img alt="Un anneau de quatre : vous, vos mots, les agents, le code. Entre deux voisins court une boucle, dans un sens à partir de vous et dans l’autre vers vous. Décider : vous dites ce qu’une idée veut dire et un petit cas l’éprouve. Dire : les agents la lisent d’abord et une proposition revient quand une demande y ajoute. Contrôler : ils écrivent dans vos mots et ce qui s’en écarte est nommé. Comprendre : vous cherchez une idée dans le code et vous y retrouvez vos propres mots." src="../diagrams/four-loops-light.svg">
</picture>

## La dilution, ou ce qui se perd

Un bon programme repose sur quelques concepts<sup>[📚](../lexicon.md#concept "concept")</sup> puissants, dont chacun porte un sens profond et précis. Un sens est *profond* quand il tranche des cas que nul n’avait énumérés : de *une commande ne se paie qu’une fois*, il suit que du lait ajouté à une commande déjà payée fait une seconde commande. Un concept est *puissant* quand une grande part du programme peut se dire avec lui.

C’est par dilution<sup>[📚](../lexicon.md#dilution "dilution")</sup> qu’un tel programme se change en un gros programme que nul ne peut plus sonder. Il en est de deux sortes :

- **La dilution conceptuelle : une seule idée, plusieurs noms.** `Basket`, `Cart`, `Trolley`, `BasketV2` et `ShoppingBagService` contiennent tous ce que quelqu’un est sur le point d’acheter, chacun un peu autrement, aucun en entier.
- **La dilution sémantique : un seul nom, plusieurs idées.** Un *article* est une ligne de votre liste, un produit en rayon et une ligne du ticket. Le mot se lit toujours partout et veut dire moins chaque fois.

Chacune nourrit l’autre. Qui rencontre trois noms faibles en ajoute un quatrième ; qui rencontre un mot vague lui fait dire une chose de plus.

## Vos agents diluent ce que vous voulez dire

Un agent devine souvent là où il devrait demander. En 2024, des chercheurs rendirent ambigus, incomplets ou contradictoires des énoncés de programmation : plus de 60 % du temps, les modèles de langage répondirent par du code, non par une question ([Wu et Fard](https://arxiv.org/abs/2406.00215)). En outre, un agent copie le projet qu’il trouve, de sorte qu’un seul nom égaré a bientôt de la compagnie : [Une idée, un nom](one-idea-one-name.md#comment-cela-se-propage) en suit un à travers un petit programme.

## Et vous aussi

Voici une semaine dont chaque pas est raisonnable :

| Jour | Ce qui arrive | Ce que *livrée* veut dire |
|---|---|---|
| Lundi | Vous demandez à un agent que l’écran dise quand une commande est livrée : une fois que tout est à votre porte. | tout est là |
| Mercredi | Le magasin n’a plus de coriandre et la commande passe pour échouée. C’est sévère, dites-vous : qu’on la tienne pour livrée. | presque tout est là |
| Vendredi | La moitié des commissions manquent. L’écran dit « livrée » : c’est ce que l’agent a compris mercredi. | la camionnette est passée |
| Samedi | Vous n’avez pas regardé dans le réfrigérateur, puisque la commande était livrée. Vos invités sont à table. | tout est là, dans votre souvenir |

Vous avez changé le sens d’un mot en voyant ce qu’il faisait à votre programme, comme fait tout le monde, sans vous en apercevoir. Il n’y a pas de dîner.

La recherche éclaire une partie de tout cela :

- **Vous changez ce que vous demandez à mesure que vous voyez ce que vous obtenez.** Dans une petite étude, des personnes qui jugeaient ce qu’un modèle de langage avait produit eurent besoin de critères, que l’exercice même du jugement modifia. Les auteurs nomment cela *dérive<sup>[📚](../lexicon.md#dérive "drift")</sup> des critères* et concluent que l’on ne saurait fixer tout à fait des critères avant d’avoir vu le résultat ([Shankar et autres](https://arxiv.org/abs/2404.12272)). Il faut donc que vos notices<sup>[📚](../lexicon.md#notice "entry")</sup> soient aisées à changer et qu’un changement se voie.

- **Vos mots sont moins partagés que vous ne le croyez.** On a trouvé que même des noms communs ont, d’une personne à l’autre, au moins dix à trente sens dont la différence se mesure ([Martí et autres](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10320827/)). Employer le même mot n’est pas encore vouloir dire la même chose.

- **Vous ne tenez pas ce que vous n’avez pas pensé jusqu’au bout.** Peter Naur soutint en 1985 qu’un programme est avant tout [une théorie dans la tête de ceux qui l’ont fait](https://pages.cs.wisc.edu/~remzi/Naur.pdf), qu’aucun document ne contient en entier. Cinquante-deux ingénieurs apprirent une bibliothèque nouvelle, certains avec un assistant capable d’écrire le code ; à l’épreuve qui suivit, ceux-ci obtinrent 50 % et les autres 67 % ([Shen et Tamkin](https://www.anthropic.com/research/AI-assistance-coding-skills)). Margaret-Anne Storey nomme *[dette cognitive](https://arxiv.org/abs/2603.22106)* la compréhension qui s’érode dans une équipe. Aucun test ne la signale.

De meilleures instructions aux agents ne réparent que la première moitié. À l’autre, il faut quelque chose qui vous revienne.

## Les quatre boucles

### 1. Décider, entre vous et vos mots

**Aller :** vous dites ce qu’une idée veut dire, dans une [notice](../reference/entry.md) d’une page environ, que votre `yes` fait vôtre.

**Retour :** où une phrase laisse un doute, un agent peut vous soumettre [un petit cas à deux issues](../reference/questions.md), entre lesquelles vous choisissez.

Supposez que la notice de *Delivery*, la livraison, dise : *une commande n’est livrée que s’il n’y manque rien.* Le mercredi, votre demande contredit cette phrase ; un agent qui l’a lue peut vous le dire. Peut-être trancherez-vous qu’une commande peut aussi arriver *en partie* et nommer ce qui manque. Le vendredi, l’écran dit alors *en partie*, avec la liste ; vous passez chez l’épicier du coin.

### 2. Dire, entre vos mots et les agents

**Aller :** avant d’écrire, les agents lisent dans `AGENTS.md` [une ligne pour chaque concept](../reference/page.md).

**Retour :** où une demande ajoute à un sens, il revient à l’agent de [proposer la phrase](../reference/acceptance.md) et de la laisser attendre votre `yes`. Lors de [notre essai](../../../evals/RESULTS.md), 12 agents sur 53 le firent, devant 5 des 21 demandes.

### 3. Contrôler, entre les agents et le code

**Aller :** l’agent écrit, dans vos mots.

**Retour :** ce qui s’en écarte est nommé. Lancez le [contrôle](../reference/commands.md#check) avant chaque commit : il trouve le texte qui a changé sans vous et, si vous en avez, les [cloisons](../reference/walls.md) franchies et les [assertions](what-a-claim-is-worth.md) mises en défaut. Avec des cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>, Claude Code reçoit aussi une [remarque](../reference/advice.md) à la modification même qui nomme un type d’un mot que vous évitez, là où il modifie par ses propres outils et non depuis le shell.

C’est la boucle la plus courte, celle aussi qui tourne le plus souvent.

### 4. Comprendre, entre le code et vous

**Aller :** vous cherchez une idée, par son nom.

**Retour :** vous trouvez vos propres mots. `four-loops ask basket` dit ce que le mot veut dire ici et, en Rust, en Python ou en Clojure, quels types et quelles fonctions le contiennent. Où le code est [rangé selon ses concepts](../how-to/bring-existing-code-under-its-concepts.md), un seul dossier contient l’idée et sa notice dit à quoi elle sert. Quand vous ne reconnaissez plus vos idées dans du code en Rust, en Python ou en Clojure, [notre compétence pour Claude Code](../how-to/look-for-ideas-that-drifted.md) le lit au regard de vos notices, répare ce qu’elles tranchent déjà et vous demande le reste.

## Demandez aussi des explications et des schémas

Ce qui vous revient ne vaut que ce que vous en comprenez. Aussi four-loops tient-il brève sa propre part : une ligne pour chaque concept, un cas à la fois et une notice que l’on peut lire sans aucun code. Il n’écrit aucune explication de votre programme et n’en dessine aucun schéma.

Demandez les unes et les autres à vos agents, comme vous leur demandez des tests : une page qui dise comment une chose marche et pourquoi, une image de tout ce qu’un nouveau venu doit se figurer, dans les mots de vos notices. Ces pages-ci furent faites ainsi. La plupart ont leur image et [Quarto](https://quarto.org) en fait un livre. Quand vous ne parvenez pas à suivre une explication, ne vous en prenez pas à vous-même : ou bien la page a tort, ou bien c’est le programme.

## Ce que l’on sait et ce que l’on ignore

- **Les études ci-dessus portent sur des personnes et des modèles, non sur four-loops.** Plusieurs sont petites et quelques-unes sont des prépublications ou des articles de réflexion.
- **Ce que nous avons mesuré tient surtout à la première moitié**, à savoir si les agents s’en tiennent à vos mots : [Ce qu’il apporte](what-it-brings.md).
- **Nul n’a mesuré si four-loops vous conserve la maîtrise de votre propre programme.** Nous ne connaissons aucune manière reconnue de le mesurer. Ce qui s’en approche le plus est [l’histoire](written-again-from-seven-ideas.md) d’un autre programme du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> de four-loops, à qui l’on demanda à quoi ce programme servait et qui le fit récrire d’après sept idées.

[La conception par concepts](concept-design.md) dit d’où vient l’idée de concept ; [Comment les parties œuvrent ensemble](how-the-parts-work-together.md) montre ce qui fait tourner chaque boucle.

<!-- translates 72f95d5a0616970a391d8806fb517489935887e6 -->
