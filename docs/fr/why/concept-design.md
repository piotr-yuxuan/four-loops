# La conception par concepts, l’idée sur laquelle repose four-loops

**Un concept<sup>[📚](../lexicon.md#concept "concept")</sup> est une seule chose qu’un programme fait pour quelqu’un, énoncée de telle sorte qu’elle se comprenne par elle-même.** Daniel Jackson, qui enseigne la conception de logiciels au MIT, propose de concevoir un programme comme un ensemble de concepts et de trancher ce que chacun veut dire avant d’en écrire le code. four-loops met cette idée à l’œuvre là où travaillent les agents qui écrivent du code.

Cette page montre ce qu’est un concept, ce que Jackson et ses collègues en ont récemment tiré, comment s’en servir et en quoi four-loops les suit ou s’éloigne d’eux.

## Un concept que vous connaissez déjà

Vous supprimez un fichier par mégarde, ouvrez la corbeille et l’y reprenez. La corbeille est un concept et, dans le livre de Jackson, un concept a quatre parties :

| Partie | Pour la corbeille |
|---|---|
| **But** : pourquoi elle est là | permettre de revenir sur une suppression |
| **Principe de fonctionnement** : le bref récit où on la voit à l’œuvre | après avoir supprimé un élément, vous pouvez le restaurer depuis la corbeille, jusqu’à ce qu’on la vide |
| **État** : ce qu’elle garde en mémoire | les éléments qui se trouvent dans la corbeille |
| **Actions** : ce qui peut arriver | supprimer, restaurer, vider |

Vous en avez appris l’usage une seule fois, avec les fichiers, puis vous l’avez reconnue dans votre courrier et dans vos photographies. Aucune des quatre parties ne parle d’écran, de classe ni de table : un concepteur, un programmeur, un utilisateur et un agent peuvent donc tous les lire et en disputer avant qu’il y ait le moindre code.

## Ce qui en découle

### Un concept est ce que l’on fait, non ce que l’on conserve

Un *utilisateur* n’est pas un seul concept. La même personne s’identifie, ce qui en est un, puis montre un nom aux autres, ce qui en est un second. Chacun retient de cette personne ce qu’il lui faut savoir ; aucun n’a besoin du reste.

C’est par là qu’un concept se distingue d’une classe ou d’une entité de la conception pilotée par le domaine (*domain-driven design*). Celles-ci rassemblent ce qui est vrai d’une même sorte de choses ; un concept rassemble ce qui concourt à un même but. Ne demandez donc pas *quelles choses avons-nous ?* mais *que faisons-nous pour quelqu’un ?* Un concept peut néanmoins porter le nom d’une chose, telle la corbeille, pourvu que sa raison d’être soit ce que l’on en fait.

### Un concept, un but

Un concept ne sert qu’un seul but et un but ne relève que d’un seul concept. Voyez ce qu’il advient dans le cas contraire. Pendant quelques années, un clic sur le visage en colère de Facebook eut deux sens. Pour qui cliquait, il voulait dire *ceci m’a mis en colère*. Pour le programme, il comptait cinq fois autant qu’un « j’aime » et signalait que la publication méritait d’être montrée ([*Making Software Meaningful*](https://arxiv.org/abs/2606.11051), section 5.1). Ce sont là deux concepts, dire ce que l’on ressent et classer des publications, dont le second se cachait derrière le premier. Dès lors que chacun porte un nom, on peut s’y opposer.

### Nul concept n’en connaît un autre

*Quand un article manque à la livraison, remboursez-le* n’appartient en propre à aucun des concepts d’un magasin : la livraison, la commande et le remboursement y ont tous trois part. Placez cette phrase dans l’un d’eux et vous ne pourrez plus le changer ni le comprendre à lui seul. Sa place est au-dehors, dans une règle que Jackson nomme **synchronisation**<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>, ou depuis peu *réaction*, et qui s’énonce par un *quand*, un *sachant* et un *alors* (*when*, *where* et *then* ; même article, section 4.5) :

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-synchronization-dark.svg">
  <img alt="Delivery (la livraison), Order (la commande) et Refund (le remboursement), dont aucun ne nomme les autres. Hors d’eux, une règle lie les trois : quand Delivery dit qu’un article manque et qu’Order dit ce qui en fut payé, Refund le rembourse." src="../diagrams/a-synchronization-light.svg">
</picture>

Le programme consiste alors en ses concepts et en ces règles, dont chacune se lit, s’ajoute ou se retire à part.

## Pourquoi cela importe davantage avec des agents

Un agent travaille d’après ce qu’il a sous les yeux. Si nul concept ne dépend d’un autre, il peut donc en écrire un sans voir les autres. Et quand des agents écrivent le plus gros du code, ce qui vous reste en propre, c’est le sens du programme.

Le livre de Jackson, [*The Essence of Software*](https://essenceofsoftware.com), date de 2021. Quatre articles de 2025 et de 2026 poussent l’idée plus avant :

- **Le code peut avoir la même forme que le sens.** Dans [*What You See Is What It Does*](https://arxiv.org/abs/2508.14511) (2025), Eagon Meng et Jackson assignent à chaque concept un module qui ne dépend d’aucun autre et à chaque synchronisation une petite règle qui lui est propre. Ce que fait le programme se lit alors dans son code, qu’un modèle peut écrire partie par partie.

- **Un même sens peut servir à tous.** [*Making Software Meaningful*](https://arxiv.org/abs/2606.11051) (juin 2026), de Meng, Abutalib Namazov, Carmel Schare, Alcino Cunha et Jackson, demande que les actions que voit un utilisateur se retrouvent, sous les mêmes noms, dans le code et dans le registre d’exécution. L’article rend compte d’un cours du MIT, qui donna lieu à quelque 80 projets individuels et 20 projets d’équipe. Muni du texte écrit d’un seul concept, un modèle en écrivait le code de façon fiable. Les étudiants qui s’en remirent beaucoup à des agents perdirent la maîtrise de leurs propres programmes, ce que les auteurs nomment *dette agentique* (*agentic debt*).

- **Ce n’est pas selon les choses qu’il contient qu’il faut découper un programme.** Quand quelqu’un met un article parmi ses favoris, cela relève-t-il de l’utilisateur ou de l’article ? Dans [*Beyond Objects*](https://arxiv.org/abs/2606.27258) (juin 2026), Jackson soutient qu’à répartir entre ses objets ce que fait un programme, on disperse un même acte entre plusieurs d’entre eux et l’on mêle plusieurs buts dans un même objet. Il en fait, lui, un concept à part.

- **Les règles entre concepts peuvent se vérifier.** Dans [*Verified LLM-Driven Synthesis for Concept Design*](https://arxiv.org/abs/2607.15718) (juillet 2026), Cunha charge un modèle de proposer les synchronisations, puis un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> de chercher un cas où le programme mettrait alors en défaut une phrase qui doit toujours tenir. Sur douze variantes, un modèle trouva la conception voulue 10 fois à partir des scénarios de l’auteur, 8 fois à partir d’un texte en prose, 5 fois à partir de dix scénarios de son propre cru, jugés par une personne, et 9 fois à partir de vingt.

Ce sont là des arguments, un cours et de petites études, dont aucun n’a mis four-loops à l’essai. Ce que l’on a mesuré de four-loops même se trouve dans [Ce qu’il apporte](what-it-brings.md).

## S’en servir sur votre propre projet

Prenez une idée et une feuille de papier, plutôt que le code, lequel a son opinion.

1. **Choisissez un mot qui désigne un service que votre programme rend à quelqu’un.** Dans un programme qui fait vos commissions, prenez *panier* : non pas une liste que l’on conserve, mais une façon de choisir avant de payer.

2. **Dites ce que nul ne pourrait plus faire sans cela.** *Gérer les paniers* ne dit rien, puisque cela conviendrait à n’importe quel programme. *Payer ce que l’on voit et rien d’autre* est un but.

3. **Faites le plus court récit où l’on voie le but atteint.** *Après que vous avez mis des articles dans le panier, il les montre tous ; ce qu’il montre est ce que vous payez.* Si votre récit s’achève sur *l’enregistrement est mis à jour*, personne n’a encore été servi.

4. **Énumérez ce qu’il doit garder en mémoire et ce qui peut lui arriver.** Il retient le nombre d’exemplaires de chaque article ; quelqu’un y met un article, en retire un, le vide. Laissez de côté ce dont aucune action n’a besoin.

5. **Soumettez-le à trois questions.**

   | Demandez | Sinon |
   |---|---|
   | Sert-il un seul but ? | Scindez-le. |
   | Se comprend-il sans un autre concept ? | Retirez-en ce qui appartient à l’autre et reliez-les du dehors. |
   | Est-il le seul pour ce but ? | Réunissez les deux ou renoncez à l’un des noms. |

6. **Dites ce qui le lie aux autres**, chaque fois en une phrase : *quand une commande est payée, le panier se vide.*

Éprouvez ensuite votre texte sur un cas. Quelqu’un demande un panier qui se remplisse de lui-même, chaque vendredi, des articles habituels. Votre texte dit que l’on peut retirer un article ; ce panier-là l’y remettrait. Ou bien un panier doit se rappeler aussi ce qu’on en a retiré, ou bien c’est là un autre concept, une commande permanente qui le remplit. Quel que soit votre choix, vous aurez décidé ce que *panier* veut dire avant qu’aucun code soit écrit.

Ensuite, dix minutes suffisent, avec [Votre premier mot](../tutorials/your-first-word.md), pour donner une seule idée à vos agents et, avec [Trouver les concepts d’un projet](../how-to/find-a-projects-concepts.md), un agent vous conduit à tous les concepts, un petit cas à la fois.

## Ce que four-loops prend, ajoute et laisse

| | Dans la conception par concepts | Dans four-loops |
|---|---|---|
| **Prend** | but, principe de fonctionnement, état, actions | quatre des sections d’[une notice](../reference/entry.md), le texte d’un concept |
| | nul concept ne renvoie à un autre | [une cloison](../reference/walls.md) entre leurs dossiers, en Rust, en Python et en Clojure |
| | les synchronisations ont leur place au-dehors | un dossier qui leur est réservé et peut importer tous les concepts |
| **Ajoute** | | ce que le concept n’est pas et ce qui se fait là et nulle part ailleurs : deux sections de plus, présentes dans toute notice |
| | | des mots à éviter, que les agents lisent sur [la page des mots](../reference/page.md) avant d’écrire |
| | | [votre assentiment](why-only-you-accept.md), sans lequel aucun sens n’est accepté |
| | | [une question](../reference/questions.md) sous la forme d’un petit cas, quand un sens est indécis. L’outil de Cunha soumet lui aussi des cas au jugement d’une personne ; ici, la réponse devient une phrase de la notice |
| | | [des assertions](what-a-claim-is-worth.md) : des phrases d’une notice, énoncées aussi en [Alloy](https://alloytools.org), langage que l’on devait déjà à Jackson, pour qu’un solveur cherche un cas qui en mette une en défaut, comme celui de Cunha le fait pour les règles entre concepts |
| **Laisse** | un moteur qui exécute les synchronisations | les synchronisations y sont du code ordinaire, le vôtre |
| | un registre de chaque action du programme | votre programme conserve les registres qu’il a déjà |
| | du code engendré d’après le texte d’un concept | vos agents l’écrivent comme ils le font aujourd’hui |

Rien ne vous oblige non plus à tout prendre : [N’en prendre qu’une partie](../how-to/take-only-a-part.md) commence par les mots, sans qu’aucun fichier change de place. four-loops est une lecture de ces idées, faite pour des agents qui écrivent du code. Si elle se trompe, l’erreur n’est pas de Jackson.

## Pour aller plus loin

- Daniel Jackson, [*The Essence of Software: Why Concepts Matter for Great Design*](https://essenceofsoftware.com), Princeton University Press, 2021 : l’idée même, avec maint programme de votre connaissance démonté pièce à pièce.
- Eagon Meng, Abutalib Namazov, Carmel Schare, Alcino Cunha et Daniel Jackson, [*Making Software Meaningful*](https://arxiv.org/abs/2606.11051), arXiv, juin 2026 : commencez par là, si vous travaillez avec des agents. L’article parle de *faits* (*facts*) là où cette page parle d’état ; il laisse au livre le but et le récit.
- Eagon Meng et Daniel Jackson, [*What You See Is What It Does: A Structural Pattern for Legible Software*](https://arxiv.org/abs/2508.14511), Onward! 2025.
- Daniel Jackson, [*Beyond Objects*](https://arxiv.org/abs/2606.27258), arXiv, juin 2026.
- Alcino Cunha, [*Verified LLM-Driven Synthesis for Concept Design*](https://arxiv.org/abs/2607.15718), arXiv, juillet 2026.
- Dans ces pages, [Comment les parties œuvrent ensemble](how-the-parts-work-together.md) montre les huit concepts de four-loops même et ce qui les lie.

<!-- translates 0cbea3440310b4ef0e18cfa38fc8ce82917189ef -->
