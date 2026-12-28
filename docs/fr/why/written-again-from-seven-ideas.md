# Récrit d’après sept idées

**En deux jours, [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp) passa de 24 708 lignes de source à 7 253 : la moitié environ, si l’on met à part les fonctionnalités auxquelles son propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> renonça. Ses réponses devinrent meilleures et des défauts parurent qu’aucun test n’avait montrés.** En novembre, huit jours de consolidation, où l’on gardait toutes les fonctionnalités, en avaient retranché un septième. En décembre, on demanda pour la première fois au propriétaire à quoi servait le programme : on put renoncer à des fonctionnalités et chacune de ses idées fut consignée avant que l’on n’écrivît le moindre code.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/written-again-dark.svg">
  <img alt="Lignes de Python dans la source de kb-mcp : 27 627 le 22 novembre ; 23 908 le 30 novembre, après huit jours de rangement qui conservèrent toutes les fonctionnalités ; 24 708 le 23 décembre ; 7 253 le 26 décembre, une fois le programme récrit d’après sept concepts, avec moins de fonctionnalités." src="../diagrams/written-again-light.svg">
</picture>

kb-mcp copie sur la machine d’une personne ce qu’elle peut lire à son travail, par exemple des pages de wiki, des tickets, des notes et des conversations, puis il y fait des recherches et en cite des passages aux agents de cette personne. Ce sont des agents qui l’écrivirent, en deux mois et quelque deux mille commits.

## Pourquoi ranger ne suffisait pas

Son propriétaire, qui le trouvait « extrêmement fragmenté et d’une piètre clarté conceptuelle », lui fixa un budget de 12 000 lignes. La suite fut menée avec rigueur :

- **34 plans en huit jours**, dont onze consacrés à la seule consolidation.
- **Des plafonds qui ne pouvaient que baisser**, contrôlés par un test, et un garde-fou qui refusait tout nom nouveau à une idée ancienne.
- **Une liste de toutes les fonctionnalités**, dont aucune ne devait se perdre.

La source y perdit un septième de ses lignes. C’étaient, pour les trois quarts, des chaînes de documentation : la logique avait diminué de 2 % et 88 % des noms étaient encore là. Une étude du projet jugea alors sa structure « déjà alignée » et n’y vit plus que 2 ou 3 % à gagner, à moins que quelqu’un ne décidât à quoi servait le programme et de quoi il pouvait se passer.

Ce n’est pas que les idées mêmes manquassent. Il y en avait douze, réunies en une page de onze mille mots.

## Ce que l’on demanda cette fois

```mermaid
flowchart LR
  A["À quoi sert-il ?"] --> B["Quelles sont les<br/>quelques idées<br/>qui y servent ?"]
  B --> C["Que promet<br/>chacune ?"]
  C --> D["Ces promesses<br/>s’accordent-elles ?"]
  D --> E["Alors seulement :<br/>le code"]
```

1. **À quoi sert-il ?** Le propriétaire répondit en deux lignes. L’une demandait que l’on donnât à ses agents « un bon contexte et une bonne compréhension de mon travail ». L’autre était une question qu’il se posait lui-même : « qui m’a parlé de x il y a trois mois ? »
2. **Quelles sont les quelques idées qui y servent ?** Sept, au lieu de douze auparavant : Copy (la copie), Search (la recherche), Answer (la réponse), Person (la personne), Sign-in (l’identification), Consent (le consentement) et Evaluation (l’évaluation). *Stage* (l’étape), *store* (la réserve) et *connector* (le connecteur) disparurent. Ces mots disent comment un programme fonctionne, non le service qu’il rend à quelqu’un.
3. **Que promet chacune ?** On le trancha par de petits cas, chacun à deux issues<sup>[📚](../lexicon.md#issue "ending")</sup>. On retire une page du site : disparaît-elle de ma copie, ou y reste-t-elle, donnée pour disparue ? Le propriétaire choisit la seconde issue.
4. **Ces promesses s’accordent-elles ?** Avant que l’on écrivît une seule ligne, des agents qui ne savaient rien du projet lurent chaque texte et un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> s’efforça d’en mettre les phrases en défaut.

On mit alors de côté l’ancienne source et un seul agent écrivit le programme d’après les sept textes. Douze minutes plus tard, celui-ci répondait à sa première question ; dans l’heure, il avait toutes les fonctionnalités que l’on devait garder. Relectures et réparations prirent encore trois heures ce jour-là, puis la soirée du même jour et celle du lendemain.

Lors d’un essai antérieur, on avait réparti l’ancien code selon ses douze idées et compté 514 importations de l’une à l’autre. Entre les dossiers des sept idées, il n’en est aucune. Sur 22 questions auxquelles l’ancien code avait, à un moment ou à un autre, répondu en plus d’un endroit, telle *combien de temps attendre un serveur occupé ?*, 13 ont maintenant leur réponse en un seul endroit, contre 4 auparavant.

## Ce que devinrent les lignes

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/where-the-lines-went-dark.svg">
  <img alt="Des 24 708 lignes de l’ancien programme, 8 301 servaient des fonctionnalités dont son propriétaire consentit à se passer, 3 400 répondaient à un besoin que l’on satisfait désormais d’une autre manière, 5 754 s’en allèrent parce que tout le reste se dit en moins de code ; le nouveau programme en a 7 253." src="../diagrams/where-the-lines-went-light.svg">
</picture>

- **Élagué.** Une fois dit à quoi sert un programme, on peut dire à quoi il ne sert pas : des tableaux de bord pour un seul lecteur, des exécutions enregistrées pour être rejouées, trois manières supplémentaires de découper un texte. Le propriétaire lut la liste de ce qui avait disparu, redemanda deux choses et les eut toutes deux le soir même.
- **Autrement.** L’ancien programme maintenait l’accord entre plusieurs réserves de données. *Une copie et son âge* se révéla n’être qu’une seule idée, qui tient maintenant en un seul fichier.
- **Moins de code.** Tout le reste tient en un peu plus de la moitié de la place qu’il occupait. La ligne de commande remplissait 45 fichiers ; il lui en suffit d’un.

## Ce que devinrent les réponses

On posa aux deux programmes 144 questions, dont on connaît les réponses, sur une entreprise inventée. La première réponse contenait 64 % des mots attendus, contre 37 % auparavant : meilleure pour 43 questions, moins bonne pour 2. Les nouvelles réponses sont deux fois plus longues. Ramenées à la longueur des anciennes, elles contenaient 49 % des mots attendus, meilleures pour 27 questions, moins bonnes pour 11.

Ce gain a sa cause propre. Un essai avait montré, le 2 décembre, que l’on trouve davantage quand la réponse cite *les passages qui répondent* que lorsqu’elle cite un seul endroit de chaque document. Le propriétaire trancha en ce sens au moment où commençait la réécriture et c’est là le but que la notice<sup>[📚](../lexicon.md#notice "entry")</sup> de *Search* donne à la recherche.

## Les défauts qu’aucun test n’avait montrés

Un test vérifie ce que son auteur a compris. Où l’auteur s’est mépris, le test se méprend avec lui et n’en réussit pas moins.

- **Des agents au regard neuf, qui virent les sept textes et rien du code, posèrent des questions qui firent découvrir trois défauts du nouveau programme.** Pour l’un d’eux, un test tenait pour juste la mauvaise réponse : on croyait la recherche devenue moins bonne, alors qu’un document qu’elle trouvait naguère était simplement tombé dans l’oubli.
- **Un agent qui confronta le code aux textes releva neuf endroits où ils ne s’accordaient plus.** Tous furent réparés dans le code.
- **Des assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> sur ce que plusieurs idées promettent ensemble firent découvrir trois autres défauts de ce programme**, alors que 501 tests réussissaient. Interrogé sur ce qui se trouvait sous un certain document, le programme répondait « rien n’a été trouvé », sans avoir jamais lu un autre projet, où cela se trouvait peut-être.

Des relectures ordinaires en trouvèrent d’autres, en plus grand nombre : quelque vingt-cinq à la première relecture de l’ensemble. Les textes n’en tiennent pas lieu. Ils donnent au relecteur, pour juger, un autre étalon que le code même.

## Ce que cela montre

Il ne s’agit que d’un seul programme, récrit une seule fois, par des agents qui disposaient des leçons de deux mois. Nul ne l’a récrit sans four-loops, de sorte que l’on ne saurait distinguer sa part de celle qui revient à un nouveau départ et à une liste plus courte. Ce que l’on peut dire, c’est *de quoi* l’on repartit : de sept textes d’une page environ, dont [Search](https://github.com/piotr-yuxuan/kb-mcp/tree/main/src/kb_mcp/search). Ils sont toujours là et tout agent qui travaille à kb-mcp reçoit une ligne de chacun avant de commencer.

Les comptes et les programmes qui permettent de les refaire sont dans [`evals/kb-mcp/`](../../../evals/kb-mcp).

## À votre tour

Vous n’avez rien à récrire : [N’en prendre qu’une partie et garder vos dossiers](../how-to/take-only-a-part.md). La première question est la même : [Trouver les concepts d’un projet](../how-to/find-a-projects-concepts.md).

<!-- translates d0476917eca174ca012af55a4a988a9a5c8c52ae -->
