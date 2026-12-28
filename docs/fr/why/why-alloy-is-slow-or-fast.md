# Pourquoi Alloy est lent, ou rapide

**Grâce aux changements que décrit cette page, un contrôle de 41 questions sur un projet réel prit 12,5 secondes au lieu de 53,7, avec les mêmes verdicts ; quand rien n’est nouveau, le contrôle ne lance même aucun solveur<sup>[📚](../lexicon.md#solveur "solver")</sup>.** four-loops se donne cette peine parce qu’un contrôle d’une minute se lance une fois par jour, alors qu’un contrôle de quelques secondes se lance à chaque changement. Si le vôtre est lent, [Accélérer Alloy](../how-to/speed-up-alloy.md) dit que faire.

```mermaid
flowchart LR
  file["CONCEPT.als"] --> kept{"Ce texte a-t-il<br/>déjà été soumis ?"}
  kept -->|oui| answer["Le verdict conservé :<br/>aucun Java ne démarre"]
  kept -->|non| translate["Alloy le traduit en<br/>une seule grande formule"]
  translate --> solve["MiniSat l’explore<br/>jusqu’au bout"]
  solve --> verdict["Un verdict, conservé<br/>pour la fois suivante"]
```

## La traduction et ses bornes dont personne n’a besoin

- **Alloy 6 sait parler du temps et en paie le prix là même où personne n’en parle.** Pour chaque champ, il conserve une description des valeurs possibles et recopie en outre celles de tous les autres. Le travail croît comme le carré du nombre des champs.
- **four-loops désactive ce mécanisme pendant la traduction**, au moyen d’un commutateur interne d’Alloy dont seul l’analyseur syntaxique a besoin. Sur les définitions de 100 concepts<sup>[📚](../lexicon.md#concept "concept")</sup> inventés pour l’occasion, une vérification passa de 4 866 ms à 330, puis à 84 avec le solveur dont il est question plus bas.
- **Vos assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> n’en peuvent souffrir**, puisqu’elles ne peuvent parler du temps : four-loops refuse `var`. Pour la seule question qu’il pose avec un `var` de son cru, celle de savoir si un champ est [indépendant des autres](what-a-claim-is-worth.md#ce-que-four-loops-demande-de-lui-même), il désactive aussi le raccourci qui l’induirait en erreur.

## La résolution et ses bibliothèques construites sans soin

- **Les solveurs livrés avec Alloy 6.2 furent compilés sans optimisation** ([signalé aux auteurs d’Alloy](https://github.com/AlloyTools/org.alloytools.alloy/issues/352)).
- **Le coût retombe sur les assertions qui tiennent**, puisqu’il faut essayer tous les cas. Une assertion mise en défaut l’est promptement : le solveur s’arrête au premier cas.
- **`make natives` compile MiniSat comme il faut**, une fois par machine, sous Linux.

| Le contrôle entier d’un projet réel, sur un ordinateur portable occupé à d’autres tâches | Temps d’Alloy |
|---|---|
| Alloy 6.2 tel qu’il est publié | 53,7 s |
| Bornes désactivées, solveurs du jar | 55,6 s |
| Bornes désactivées, MiniSat optimisé | 12,5 s |

Le projet comptait 58 sortes de choses, trop peu pour que le premier changement lui profitât. Pour de petites assertions, telles que celles de four-loops même, le solveur optimisé épargne quelques dixièmes de seconde.

**Quand Alloy ne peut charger une bibliothèque, il la remplace par un solveur plus lent, sans un mot.** four-loops, lui, le signale dans une note et la ligne `claims:` de `four-loops check --fresh` nomme le solveur qui a servi.

## Démarrer Java aussi rarement que possible

- **Une machine Java met d’un quart de seconde à une demi-seconde à s’éveiller.** `check` en démarre une au plus et lui pose toutes les questions d’un concept, puis celles du suivant, enfin celles qui portent [sur plusieurs concepts](../reference/claims.md#les-assertions-entre-concepts).
- **Les verdicts sont conservés sous une empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> de tout ce qui pourrait les altérer** : le texte, les réglages, le jar, le solveur, le code des vérifications. L’emplacement du fichier n’y entre pas, de sorte qu’une assertion vérifiée dans un arbre de travail n’a pas à l’être de nouveau dans un autre.
- **Une réponse qui n’a pas été obtenue à temps n’est jamais conservée.**

## Jamais au moment d’une modification

[Le guichet](../reference/hook.md) (*hook*) intervient avant chaque modification d’un agent et doit passer inaperçu ; aussi n’interroge-t-il jamais Alloy. En contrepartie, un agent dont la proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> met une assertion en défaut ne l’apprend qu’à son prochain `four-loops check`. C’est assez tôt, puisqu’une proposition ne compte pour rien tant que vous ne l’avez pas acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup>.

## Ce qui compte le plus, c’est l’étendue

L’étendue<sup>[📚](../lexicon.md#étendue "scope")</sup> est le nombre de choses de chaque sorte qu’Alloy peut mettre dans un monde. En ajouter une de chaque sorte multiplie les mondes. Sur une assertion d’un projet réel, avec Alloy tel qu’il est publié :

| Étendue | 3 | 4 | 5 | 6 |
|---|---|---|---|---|
| Secondes | 0,4 | 1,9 | 10 | 60 |

Donnez donc à chaque assertion la plus petite étendue où trouve place [le cas qui la mettrait en défaut](what-a-claim-is-worth.md#il-ny-en-a-pas-jusquà-quatre).

<!-- translates 738307ede65f5bd973ee328102cfc3dfcee6b850 -->
