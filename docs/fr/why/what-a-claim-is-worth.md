# Ce que vaut une assertion

**Une assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> vaut le cas qui la mettrait en défaut.** C’est une phrase d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup>, énoncée une seconde fois en [Alloy](https://alloytools.org), afin qu’un programme puisse chercher un monde où la phrase est fausse. Tant qu’elle tient, aucun petit monde ne contredit cette phrase, les actions étant telles qu’on les a consignées. Elle ne dit rien de votre code. Comment en écrire une, c’est l’affaire de [la référence](../reference/claims.md).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-sentence-that-breaks-dark.svg">
  <img alt="La phrase est : une commande ne se paie qu’une fois. Le cas : à un moment, Order$2 est payée par carte ; elle est payée une seconde fois et, au moment suivant, la même commande est payée par bon d’achat. Rien ne l’interdit." src="../diagrams/a-sentence-that-breaks-light.svg">
</picture>

## Une phrase qui pourrait être fausse

*Order* (la commande) fixe ce que quelqu’un achète et ce qu’il en a payé. Sa notice dit *An order is paid once* (une commande ne se paie qu’une fois) et donne deux actions : une commande est passée ; une commande est payée, par carte ou par bon d’achat. Si rien n’empêche qu’une commande soit payée une seconde fois, la phrase est un vœu. Un lecteur attentif s’en apercevrait peut-être. Alloy, lui, cherche le cas.

Pour le demander, on écrit ce que le concept<sup>[📚](../lexicon.md#concept "concept")</sup> garde en mémoire et ce que chaque action y fait :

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
- **Une action compare deux moments.** La première ligne de `pay` dit quand elle peut avoir lieu : la commande a été passée et n’a pas encore de paiement. La seconde dit ce qui est alors différent.

La phrase tient en une ligne de plus, sous les mots qu’elle énonce. `step` désigne l’une ou l’autre action :

```alloy
-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4
```

En français : quelle que soit l’action qui nous mène d’un moment au suivant, une commande qui avait un paiement a toujours le même.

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

- **Cette réponse est certaine.** Suivez `Order$2` : au premier moment, elle est payée par carte ; au suivant, la même commande est payée par bon d’achat. Vous pouvez le vérifier à la main.
- **Elle dit que deux de vos textes ne peuvent subsister ensemble** : la phrase en dit trop, ou les actions n’en disent pas assez. Lequel des deux est affaire de sens ; cela devient donc une question qui vous est posée.

### *Il n’y en a pas, jusqu’à quatre*

- **Cette réponse aussi est certaine, pour des mondes de cette taille**, que l’on nomme l’**étendue**<sup>[📚](../lexicon.md#étendue "scope")</sup>. Ce n’est pas une preuve pour de plus grands.
- **Une étendue trop petite n’éprouve rien.** Laissez l’erreur en place et demandez `check PaidOnce for 1` : l’assertion tient, puisqu’un seul moment n’a ni avant ni après.
- **La plupart des défauts de cette sorte se montrent dans de très petits mondes.** C’est une croyance bien étayée, non une loi : sur des structures de données en Java, des cas de taille trois au plus ont débusqué 91 % des défauts introduits à dessein dans une structure et 61 % dans une autre ([Marinov et coll.](https://www.cs.columbia.edu/~andoni/papers/TR921.pdf)).

Donnez donc à une assertion la place de son histoire et une ou deux choses de plus. Une étendue plus grande [coûte bientôt fort cher en temps](why-alloy-is-slow-or-fast.md).

### *Je n’ai pas fini*

La question était trop ardue pour le temps qui lui était accordé. `check` dit `undecided` (indécis) et sort avec un code qui n’est qu’à lui : ce n’est ni un succès ni un défaut.

## Énoncée pour être mise en défaut, non pour être obéie

On peut aussi énoncer une phrase sous forme de `fact`, une règle à laquelle chaque monde doit obéir. Cela paraît plus fort et cela cache le défaut : l’erreur étant toujours dans `pay`, Alloy laisse de côté chacun des mondes où elle se montrerait, comme on le lui a prescrit.

- **Une règle dit au solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> ce qu’il doit croire. Une assertion lui demande ce qui s’ensuit.** C’est pourquoi four-loops parle d’assertions.
- **Une assertion que rien ne pourrait mettre en défaut ne dit rien.** Celle qui répète la condition même d’une action tient, quoi que veuille dire la notice.
- **Éprouvez chacune d’elles** : gâtez une action à dessein, [dans une copie](../how-to/state-a-claim.md#éprouver-une-assertion-qui-tient), et voyez l’assertion mise en défaut.

Une assertion mise en défaut est une bonne nouvelle : elle a trouvé, avant qu’aucun code ne fût bâti dessus, l’endroit où deux de vos phrases ne peuvent être vraies ensemble.

## Ce que four-loops demande sans qu’on le lui dise

Vous choisissez les phrases à énoncer. Quatre autres questions peuvent être posées à n’importe quel ensemble de définitions et four-loops les pose de lui-même.

| Question | Ce que veut dire un échec | Exemple |
|---|---|---|
| L’ensemble est-il **cohérent** (*consistent*) ? | aucun monde ne satisfait tous les faits, de sorte que chaque assertion tient faute de cas | un fait dit qu’une certaine commande n’est jamais payée, un autre que toutes le sont |
| Chaque chose, chaque action est-elle **possible** ? | ce qui ne peut jamais arriver fait tenir à vide chaque assertion qui en parle | `pay` demande une commande qui a un paiement et n’en a pas |
| Deux choses sont-elles **distinctes** (*distinct*) ? | une même idée a été définie deux fois | les commandes *payées* et les commandes *réglées* |
| Chacune est-elle **indépendante** (*independent*) ? | ce qui est gardé en deux endroits peut un jour se contredire | `State` garde `closed`, qu’un fait lie à `payment` |

- **Les deux dernières voient moins dans les assertions qui portent sur deux moments.** *Distinct* ne compare rien de ce qui prend un moment, comme `fun paid[s: State]: set Order`. *Independent* voit ce qu’un fait fixe, non ce que les actions maintiennent. Quand vous soupçonnez une seule idée sous deux noms, énoncez que les deux désignent la même chose et souhaitez que l’assertion soit mise en défaut :

  ```alloy
  assert PaidIsSettled { all s: State | paid[s] = settled[s] }
  check PaidIsSettled for 4
  ```

- **L’une et l’autre comparent ce que dit le fichier, non ce que ses mots veulent dire.**

- **Un échec est confirmé avant d’être annoncé**, avec cinq choses de chaque sorte au lieu de trois, puisqu’un petit monde peut manquer de ce qu’il lui faut.

## Ce qu’elle ne peut voir

- **Si l’Alloy dit ce que dit la phrase.** `check` vérifie que la citation se trouve dans la notice, mot pour mot, et non si la formule placée dessous veut dire la même chose : une assertion peut tenir et demander peu. Il convient donc qu’elle soit lue une fois par quelqu’un qui s’efforce de la mettre en défaut à la main.
- **Si la phrase est ce que vous vouliez dire.** Une définition claire, cohérente et fausse passe toutes les épreuves.
- **Une seule idée sous deux noms, dans deux notices.** Rien ne compare *Basket* (le panier) à une autre notice, mettons *Cart*, qui décrit en d’autres mots la même chose.
- **Le code.** Le code peut faire payer cinq fois une commande tandis que chaque assertion tient. Un contre-exemple<sup>[📚](../lexicon.md#contre-exemple "counterexample")</sup> est souvent un bon test à écrire. Les assertions [entre plusieurs concepts](../reference/claims.md#les-assertions-entre-concepts), dans `TIES.als`, s’en approchent davantage : elles disent ce que fait le code qui relie les concepts et demandent si une phrase y survit. Mais c’est quelqu’un qui a consigné ce que fait ce code. Où il l’a mal lu, où le code a changé depuis, l’assertion tient et le programme, non.
- **Une longue histoire.** Une assertion connaît deux moments, ou les quelques-uns que nomme une histoire. Elle ne peut dire *tôt ou tard* et four-loops refuse les opérateurs du temps.

## Quand une phrase mérite une assertion

Un concept n’est pas tenu d’en avoir. Une phrase en mérite une quand trois choses sont vraies :

1. Elle pourrait être fausse ;
2. Quelque chose irait mal si elle l’était ;
3. Quelqu’un pourrait un jour la changer sans s’en apercevoir.

**La moitié de cette valeur vient avant que le solveur ne tourne.** Pour écrire `pay`, il a fallu que quelqu’un décidât si une commande qui n’a jamais été passée peut être payée et ce qu’il advient de son premier paiement. Les mots de tous les jours permettent d’enjamber de telles questions.

**Elle s’ajoute à la lecture et ne la remplace pas.** Des personnes qui lisaient des textes ordinaires, dans chacun desquels on avait glissé une contradiction, en remarquèrent 36 % ([ContraDoc](https://arxiv.org/abs/2311.09182)).

## Pourquoi Alloy

Les autres voies répondent à d’autres questions :

- **Un raisonneur sur une ontologie**, tels ceux d’OWL 2, n’a pas de limite de taille, mais n’offre aucune manière naturelle d’énoncer une action ;
- **Un assistant de preuve**, tel Lean, donne une preuve qui vaut à toute taille, mais il faut que quelqu’un la trouve ; une recherche qui n’en trouve pas ne dit pas que la phrase est fausse.

Alloy cherche par lui-même et répond par un cas. Pour un outil dont le but est de vous apporter une décision que vous puissiez prendre, le cas importe plus que la preuve. La limite de taille en est le prix.

<!-- translates effd04fa394448ef4f1072bcf3ded499edfed23d -->
