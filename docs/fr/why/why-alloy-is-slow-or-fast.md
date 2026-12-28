# Pourquoi Alloy est lent, ou rapide

**Avec les changements que décrit cette page, un contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> de 41 questions sur un projet réel prit 12,5 secondes au lieu de 53,7, pour les mêmes verdicts ; quant à un contrôle où rien n’est nouveau, il ne lance aucun solveur<sup>[📚](../lexicon.md#solveur "solver")</sup>.** four-loops se donne cette peine parce qu’un contrôle qui prend une minute se lance une fois par jour, alors qu’un contrôle qui prend quelques secondes se lance à chaque changement. Si le vôtre est lent, [Accélérer Alloy](../how-to/speed-up-alloy.md) dit que faire.

```mermaid
flowchart LR
  file["CONCEPT.als"] --> kept{"Ce texte a-t-il<br/>déjà été soumis ?"}
  kept -->|oui| answer["Le verdict conservé :<br/>aucun Java ne démarre"]
  kept -->|non| translate["Alloy le traduit en<br/>une seule grande formule"]
  translate --> solve["MiniSat l’explore<br/>jusqu’au bout"]
  solve --> verdict["Un verdict, conservé<br/>pour la fois suivante"]
```

## La traduction et ses bornes dont personne n’a besoin

- **Alloy 6 sait parler du temps et en paie le prix là même où personne n’en parle.** Pour chaque champ, il tient une description des valeurs que ce champ peut prendre et recopie, pour chacun, celles de tous les autres. Le travail croît comme le carré du nombre des champs.
- **four-loops désactive cela pendant qu’il traduit**, par un commutateur interne d’Alloy dont seul l’analyseur syntaxique a besoin. Sur des définitions fabriquées de 100 concepts<sup>[📚](../lexicon.md#concept "concept")</sup>, une vérification passa de 4 866 ms à 330, puis à 84 avec le solveur dont il est question plus bas.
- **Vos assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> n’en peuvent souffrir**, puisqu’elles ne peuvent parler du temps : four-loops refuse `var`. Pour la seule question qu’il pose avec un `var` de son cru, celle de savoir si un champ est [indépendant des autres](what-a-claim-is-worth.md#ce-que-four-loops-demande-sans-quon-le-lui-dise), il désactive aussi le raccourci qui se tromperait.

## La résolution et ses bibliothèques construites sans soin

- **Les solveurs que porte Alloy 6.2 furent compilés sans optimisation** ([signalé en amont](https://github.com/AlloyTools/org.alloytools.alloy/issues/352)).
- **Le coût retombe sur les assertions qui tiennent**, puisqu’il faut essayer tous les cas. Une assertion mise en défaut l’est promptement : le solveur s’arrête au premier cas.
- **`make natives` compile MiniSat comme il faut**, une fois pour chaque machine, sous Linux.

| Le contrôle entier d’un projet réel, sur un ordinateur portable occupé | Temps d’Alloy |
|---|---|
| Alloy 6.2 tel qu’il est publié | 53,7 s |
| Bornes désactivées, solveurs du jar | 55,6 s |
| Bornes désactivées, MiniSat optimisé | 12,5 s |

Le projet comptait 58 sortes de choses, trop peu pour gagner au premier changement. Pour de petites assertions, telles que celles de four-loops même, le solveur optimisé épargne quelques dixièmes de seconde.

**Quand Alloy ne peut charger une bibliothèque, il la remplace par un solveur plus lent, sans un mot.** four-loops, lui, le dit dans une note et la ligne `claims:` de `four-loops check --fresh` nomme le solveur qui a servi.

## Démarrer Java aussi rarement que possible

- **Il faut à une machine Java d’un quart de seconde à une demi-seconde pour s’éveiller.** `check` en démarre une au plus et lui pose toutes les questions d’un concept, puis celles du suivant, enfin celles qui portent [sur plusieurs concepts](../reference/claims.md#les-assertions-entre-concepts).
- **Les verdicts sont conservés sous une empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> de tout ce qui pourrait les altérer** : le texte, les réglages, le jar, le solveur, le code des vérifications. L’emplacement du fichier n’y entre pas, de sorte qu’une assertion vérifiée dans un arbre de travail n’a pas à l’être de nouveau dans le suivant.
- **Une réponse qui n’a pas été obtenue à temps n’est jamais conservée.**

## Jamais au moment d’une modification

[Le guichet](../reference/hook.md) (*hook*) passe avant chaque modification d’un agent et ne doit pas se faire sentir ; aussi n’interroge-t-il jamais Alloy. Le prix en est qu’un agent dont la proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> met une assertion en défaut ne l’apprend qu’à son prochain `four-loops check`. C’est assez tôt, puisqu’une proposition ne compte pour rien tant que vous ne l’avez pas acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup>.

## Le plus grand levier est l’étendue

L’étendue<sup>[📚](../lexicon.md#étendue "scope")</sup> est le nombre de choses de chaque sorte qu’Alloy peut mettre dans un monde. Une de plus de chaque sorte multiplie les mondes. Sur une assertion d’un projet réel, avec Alloy tel qu’il est publié :

| Étendue | 3 | 4 | 5 | 6 |
|---|---|---|---|---|
| Secondes | 0,4 | 1,9 | 10 | 60 |

Donnez donc à chaque assertion la plus petite étendue où trouve place [l’histoire qui la mettrait en défaut](what-a-claim-is-worth.md#il-ny-en-a-pas-jusquà-quatre).

<!-- translates 738307ede65f5bd973ee328102cfc3dfcee6b850 -->
