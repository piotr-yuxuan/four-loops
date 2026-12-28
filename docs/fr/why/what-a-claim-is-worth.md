# Ce que vaut une assertion

**Une assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> vaut ce que vaut le cas qui la mettrait en défaut.** C’est une phrase d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup>, énoncée une seconde fois en [Alloy](https://alloytools.org), afin qu’un programme puisse chercher un monde où cette phrase soit fausse. Tant que l’assertion tient, aucun petit monde ne contredit la phrase, étant admises les actions telles qu’on les a consignées. Elle ne dit rien de votre code. La manière d’en écrire une est l’affaire de [la référence](../reference/claims.md).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-sentence-that-breaks-dark.svg">
  <img alt="La phrase est : une commande ne se paie qu’une fois. Le cas : à un moment, Order$2 est payée par carte ; elle est payée une seconde fois et, au moment suivant, la même commande est payée par bon d’achat. Rien ne l’interdit." src="../diagrams/a-sentence-that-breaks-light.svg">
</picture>

## Une phrase qui pourrait être fausse

*Order* (la commande) fixe ce que quelqu’un achète et le prix qu’il en a payé. Sa notice dit *An order is paid once* (une commande ne se paie qu’une fois) et énumère deux actions : on passe une commande ; on paie une commande, par carte ou par bon d’achat. Si rien n’empêche de payer une commande une seconde fois, la phrase n’est qu’un vœu. Un lecteur attentif s’en apercevrait peut-être. Alloy, lui, cherche le cas.

Pour l’interroger, on écrit ce que le concept<sup>[📚](../lexicon.md#concept "concept")</sup> garde en mémoire et ce qu’y change chaque action :

```alloy
sig Item {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}
sig Order { items: some Item }

-- What is known at one moment.
sig State { placed: set Order, payment: Order -> lone Payment }

pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed and post.payment = pre.payment ++ o -> p
}
```

- **`sig` veut dire « il y a des choses de cette sorte ».** Un `State` est un moment : les commandes qui ont été passées et, pour chacune, un paiement tout au plus (`lone`).
- **Une action compare deux moments.** La première ligne de `pay` dit à quelle condition l’action peut avoir lieu : la commande a été passée et n’a pas encore de paiement. La seconde dit ce qui change alors.

La phrase demande une ligne de plus, placée sous les mots qu’elle énonce. `step` désigne l’une ou l’autre action :

```alloy
-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4
```

En français : quelle que soit l’action qui nous mène d’un moment au suivant, une commande qui avait un paiement garde le même.

## Les trois réponses

### *En voici un*

Ôtez de `pay` les mots `and no pre.payment[o]`, que l’on pourrait oublier d’écrire, et Alloy répond par un cas :

```console
error: claim: src/groceries/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$2
  State$0: placed Order$2; payment Order$2 -> Card$0
  State$1: placed Order$2; payment Order$2 -> Voucher$0
  ...
```

- **Cette réponse est certaine.** Suivez `Order$2` : au premier moment, elle est payée par carte ; au suivant, la même commande est payée par bon d’achat. Vous pouvez le vérifier vous-même, le crayon à la main.
- **Elle établit que deux de vos textes sont inconciliables** : la phrase en dit trop, ou les actions n’en disent pas assez. Savoir lequel corriger est affaire de sens ; la question vous est donc posée.

### *Il n’y en a pas, jusqu’à quatre*

- **Cette réponse aussi est certaine, pour des mondes de cette taille**, que l’on nomme l’**étendue**<sup>[📚](../lexicon.md#étendue "scope")</sup>. Elle ne prouve rien pour de plus grands.
- **Une étendue trop petite n’éprouve rien.** Laissez l’erreur en place et demandez `check PaidOnce for 1` : l’assertion tient, puisqu’un seul moment n’a ni avant ni après.
- **La plupart des défauts de cette sorte se révèlent dans de très petits mondes.** C’est là une conviction bien étayée, non une loi : sur des structures de données en Java, des cas de taille trois au plus ont débusqué 91 % des défauts introduits à dessein dans une structure et 61 % dans une autre ([Marinov et coll.](https://www.cs.columbia.edu/~andoni/papers/TR921.pdf)).

Donnez donc à une assertion de quoi loger le cas qui la mettrait en défaut et une ou deux choses de plus. Une étendue plus grande [coûte bientôt fort cher en temps](why-alloy-is-slow-or-fast.md).

### *Je n’ai pas fini*

La question était trop ardue pour le temps qui lui était accordé. `check` affiche `undecided` (indécis) et rend un code de sortie réservé à cette réponse : ce n’est ni un succès ni un défaut.

## Énoncée pour être mise en défaut, non pour être obéie

On peut aussi énoncer une phrase sous la forme d’un `fact`, règle à laquelle tout monde doit obéir. Le procédé paraît plus fort, mais il cache le défaut : l’erreur étant toujours dans `pay`, Alloy écarte tous les mondes où elle se montrerait, comme on le lui a prescrit.

- **Une règle dit au solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> ce qu’il doit croire. Une assertion lui demande ce qui s’ensuit.** C’est pourquoi four-loops parle d’assertions.
- **Une assertion que rien ne pourrait mettre en défaut ne dit rien.** Celle qui répète la condition même d’une action tient, quoi que veuille dire la notice.
- **Éprouvez-les une à une** : faussez une action à dessein, [dans une copie](../how-to/state-a-claim.md#éprouver-une-assertion-qui-tient), et constatez que l’assertion est mise en défaut.

Une assertion mise en défaut est une bonne nouvelle : elle a désigné deux de vos phrases qui ne sauraient être vraies ensemble, avant qu’aucun code ne fût bâti sur elles.

## Ce que four-loops demande de lui-même

Le choix des phrases à énoncer vous appartient. Quatre autres questions valent pour tout ensemble de définitions et four-loops les pose de lui-même.

| Question | Ce que veut dire un échec | Exemple |
|---|---|---|
| L’ensemble est-il **cohérent** (*consistent*) ? | aucun monde ne satisfait tous les faits, de sorte que toute assertion tient, faute de cas | un fait dit qu’une certaine commande n’est jamais payée, un autre que toutes le sont |
| Chaque chose, chaque action est-elle **possible** ? | toute assertion qui porte sur ce qui ne peut jamais arriver tient à vide | `pay` exige une commande qui ait un paiement et n’en ait pas |
| Deux choses sont-elles **distinctes** (*distinct*) ? | une même idée a été définie deux fois | les commandes *payées* et les commandes *réglées* |
| Chacune est-elle **indépendante** (*independent*) ? | ce qui est gardé en deux endroits peut un jour se contredire | `State` garde `closed`, qu’un fait lie à `payment` |

- **Les deux dernières sont moins clairvoyantes quand les assertions portent sur deux moments.** *Distinct* ne compare rien de ce qui prend un moment pour argument, comme `fun paid[s: State]: set Order`. *Independent* voit ce qu’un fait impose, non ce que les actions préservent. Quand vous soupçonnez qu’une seule idée se cache sous deux noms, énoncez que l’un et l’autre désignent la même chose et souhaitez que l’assertion soit mise en défaut :

  ```alloy
  assert PaidIsSettled { all s: State | paid[s] = settled[s] }
  check PaidIsSettled for 4
  ```

- **L’une et l’autre comparent ce que dit le fichier, non ce que ses mots veulent dire.**

- **Un échec est confirmé avant d’être annoncé**, avec cinq choses de chaque sorte au lieu de trois, car un petit monde peut manquer du nécessaire.

## Ce qu’elle ne peut voir

- **Si l’Alloy dit ce que dit la phrase.** `check` vérifie que la citation figure mot pour mot dans la notice, non que la formule placée dessous ait le même sens : une assertion peut tenir et n’exiger que peu de chose. Il convient donc que quelqu’un la lise une fois en s’efforçant, sans le secours du solveur, de la mettre en défaut.
- **Si la phrase est ce que vous vouliez dire.** Une définition claire, cohérente et fausse satisfait à toutes les épreuves.
- **Une seule idée sous deux noms, dans deux notices.** Rien ne compare *Basket* (le panier) à une autre notice, mettons *Cart*, qui décrirait la même chose en d’autres termes.
- **Le code.** Il peut faire payer cinq fois une commande alors que toutes les assertions tiennent. Un contre-exemple<sup>[📚](../lexicon.md#contre-exemple "counterexample")</sup> fournit souvent la matière d’un bon test. Les assertions [entre plusieurs concepts](../reference/claims.md#les-assertions-entre-concepts), dans `TIES.als`, le serrent de plus près : elles disent ce que fait le code qui relie les concepts et demandent si une phrase y résiste. Encore a-t-il fallu que quelqu’un consignât ce que fait ce code. S’il l’a mal lu, ou si le code a changé depuis, l’assertion tient et le programme, non.
- **Une longue suite d’événements.** Une assertion ne connaît que deux moments, ou les quelques-uns que nomme un récit. Elle ne saurait dire *tôt ou tard* et four-loops refuse les opérateurs temporels.

## Quand une phrase mérite une assertion

Un concept n’est pas tenu d’en avoir. Une phrase en mérite une quand trois conditions sont réunies :

1. Elle pourrait être fausse ;
2. Si elle l’était, cela tirerait à conséquence ;
3. Quelqu’un pourrait un jour la changer sans s’en apercevoir.

**La moitié du profit est acquise avant que le solveur n’entre en jeu.** Pour écrire `pay`, il a fallu que quelqu’un décidât si l’on peut payer une commande qui n’a jamais été passée et ce qu’il advient de son premier paiement. Le langage de tous les jours permet d’éluder de telles questions.

**Une assertion complète la lecture sans la remplacer.** Des lecteurs de textes ordinaires, dans chacun desquels on avait glissé une contradiction, en remarquèrent 36 % ([ContraDoc](https://arxiv.org/abs/2311.09182)).

## Pourquoi Alloy

Les autres voies répondent à d’autres questions :

- **Un raisonneur sur une ontologie**, tels ceux d’OWL 2, n’a pas de limite de taille, mais n’offre aucune manière naturelle d’énoncer une action ;
- **Un assistant de preuve**, tel Lean, fournit une preuve qui vaut pour toutes les tailles, mais encore faut-il que quelqu’un la trouve ; n’en point trouver ne prouve pas que la phrase soit fausse.

Alloy cherche seul et répond par un cas. Pour un outil dont le but est de vous soumettre une décision que vous puissiez prendre, le cas importe plus que la preuve. La limite de taille en est le prix.

<!-- translates effd04fa394448ef4f1072bcf3ded499edfed23d -->
