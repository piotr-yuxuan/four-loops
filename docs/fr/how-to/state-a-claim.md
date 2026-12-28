# Énoncer une assertion

Au terme de ce guide, une phrase d’une [notice](../reference/entry.md) est énoncée en Alloy, un programme s’est efforcé de la mettre en défaut et vous avez vu qu’il pouvait y parvenir. Ce guide vous sert quand une notice<sup>[📚](../lexicon.md#notice "entry")</sup> contient une phrase qui pourrait être fausse. Il s’adresse à quiconque écrit les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, un agent ou vous-même. Il vous faut [Java et Alloy](install-four-loops.md). Si vous n’avez jamais lu d’Alloy, commencez par [la leçon qui n’en suppose aucune connaissance](../tutorials/an-existing-project-in-rust.md). Si une assertion est déjà mise en défaut, allez à [Chercher à qui est l’erreur](#chercher-à-qui-est-lerreur).

L’exemple est le concept<sup>[📚](../lexicon.md#concept "concept")</sup> *Basket* (le panier) d’un petit programme, `groceries` (les commissions). Sa notice donne trois actions : un article est mis dans un panier, en est ôté, ou en est choisi pour cadeau, que le magasin emballe.

## Choisir la phrase

Cherchez-en une qui pourrait être fausse : ce qui reste vrai quoi qu’il arrive, ou ce à quoi aboutissent deux actions. Un but ne peut être faux ; un mot à employer ne le peut pas non plus. La notice de *Basket* dit :

> The gift in a basket is one of its own items. (Le cadeau d’un panier est l’un de ses propres articles.)

En est-il ainsi après chaque action ? Voilà qui mérite d’être demandé.

## Consigner ce que sait le concept et ce que fait chaque action

Écrivez `CONCEPT.proposed.als`, à côté de la notice. Viennent d’abord les choses dont il parle, puis ce que l’on sait à un moment donné :

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

-- What is known at one moment: the items that each basket holds, and the one to be wrapped.
sig State { holds: Basket -> Item, gift: Basket -> lone Item }
```

`lone` veut dire un tout au plus : un panier peut être sans cadeau.

Puis chaque action, comme une relation entre le moment qui la précède, `pre`, et le moment qui la suit, `post`. Dites quand elle peut avoir lieu, puis ce que devient chaque champ, y compris ceux qui restent les mêmes. Écrivez ce que dit la notice et rien qu’elle ne dise pas :

```alloy
pred put[pre, post: State, i: Item, b: Basket] {
  post.holds = pre.holds + b -> i
  post.gift = pre.gift
}
pred take_out[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds - b -> i
  post.gift = pre.gift
}
pred choose[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds
  post.gift = pre.gift ++ b -> i
}
-- Any action of the concept.
pred step[pre, post: State] {
  some i: Item, b: Basket | put[pre, post, i, b] or take_out[pre, post, i, b] or choose[pre, post, i, b]
}
```

## Énoncer la phrase

Citez-la mot pour mot, entre guillemets doubles, dans le commentaire placé juste au-dessus du bloc `assert`. L’assertion dit que, si la phrase est vraie à un moment, aucune action ne la rend fausse au suivant :

```alloy
-- What is true at every moment.
pred sound[s: State] { s.gift in s.holds }

-- "The gift in a basket is one of its own items."
assert GiftIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check GiftIsItsOwn for 3
```

N’oubliez pas la dernière ligne. C’est elle qui pose la question, ici parmi tous les mondes d’au plus trois articles, trois paniers et trois moments.

## Laisser Alloy s’efforcer de la mettre en défaut

Lancez le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> :

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als
error: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$0, Basket$2 -> Item$1, Basket$2 -> Item$2; gift Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$2
  State$2: holds Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$0, Basket$2 -> Item$1; gift Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$2
  ...
  four-loops question ask <id> --claim basket.GiftIsItsOwn
```

Comparez les deux moments et laissez de côté ce qui ne change pas. Au premier, `Basket$2` contient trois articles et `Item$2` est son cadeau. Au second, `Item$2` n’est plus parmi eux et il est toujours le cadeau. Quelqu’un a ôté le cadeau du panier et paiera pour le faire emballer.

Si la vôtre tient du premier coup, allez à [Éprouver une assertion qui tient](#éprouver-une-assertion-qui-tient).

## Chercher à qui est l’erreur

Contez le cas comme une histoire, dans les mots de la notice, puis jugez l’histoire :

```mermaid
flowchart TD
  B["Une assertion est mise en défaut : contez son cas comme une histoire"] --> Q{"Que dit la notice de cette histoire ?"}
  Q -->|"elle l’interdit"| M["Vos assertions sont fautives : corrigez-les"]
  Q -->|"elle la permet, se tait ou se contredit"| A["Demandez au propriétaire"]
  A -->|"il répond"| W["Écrivez sa phrase dans la proposition et corrigez l’action"]
  M --> C["Contrôlez de nouveau"]
  W --> C
```

Ici, la notice dit qu’un article peut être ôté et ne dit rien du cadeau. Ne faites pas disparaître l’erreur en ajoutant une condition à `take_out` : ce serait décider à la place du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>. Posez-lui la question, par la commande sur laquelle l’erreur se termine :

```sh
four-loops question ask gift-taken-out --claim basket.GiftIsItsOwn <<'EOF'
case = """
Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the
chocolates out of the basket. She goes to the checkout."""

[[ending]]
happens = "Nothing is wrapped, until she chooses another gift."
says = "A basket whose gift is taken out has no gift, until another is chosen."

[[ending]]
happens = "The chocolates are still the gift, and she pays to have them wrapped."
says = "The gift in a basket stays when its item is taken out."

[recommendation]
ending = 1
because = "Somebody who takes an item out of the basket expects not to pay for it in any way."
EOF
```

La recommandation n’est montrée au propriétaire qu’une fois qu’il a répondu, quoique le fichier de la question, dans `.four-loops/questions/`, la contienne en clair. Tant que la question est ouverte, l’assertion attend avec elle et ne fait plus échouer le contrôle :

```console
$ four-loops check
...
awaiting the owner: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items.", asked in gift-taken-out
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`, then `four-loops accept`
```

## Consigner la réponse

Écrivez la phrase du propriétaire dans `CONCEPT.proposed.md` une fois qu’il a [répondu](answer-a-question.md) : dès lors, l’assertion est de nouveau une erreur, jusqu’à ce que vous donniez suite à la réponse. Ici, il a dit que le panier n’a plus de cadeau. Corrigez donc l’action dont parle la phrase, qui ôte désormais aussi le cadeau :

```alloy
pred take_out[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds - b -> i
  post.gift = pre.gift - b -> i
}
```

La nouvelle phrase est une assertion, elle aussi :

```alloy
-- "A basket whose gift is taken out has no gift, until another is chosen."
assert NoGiftLeft {
  all pre, post: State, i: Item, b: Basket |
    take_out[pre, post, i, b] and pre.gift[b] = i implies no post.gift[b]
}
check NoGiftLeft for 3
```

Les deux tiennent à présent et ce qui reste attend le oui du propriétaire :

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
claims: 29 of 29 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

Le compte dépasse deux, parce qu’il comprend les assertions des autres concepts et les vérifications que [four-loops déduit](../reference/claims.md#les-vérifications) de lui-même.

## Éprouver une assertion qui tient

Gâtez une action à dessein et voyez l’assertion mise en défaut : celle qui tient n’a dit quelque chose que si elle peut l’être. Faites-le dans une copie hors de git, à laquelle il faut les réglages et le dossier du concept. [Le journal](find-out-whether-it-helps.md) du projet consigne chaque assertion mise en défaut comme une chose qu’il a trouvée ; un essai y compterait pour l’une d’elles :

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/groceries/basket | tar -xf - -C "$copy"
$ cd "$copy"
```

Là, ôtez `b -> i in pre.holds` de `choose`, de sorte que n’importe quel article puisse être choisi, puis lancez le contrôle. La page des mots n’est pas dans la copie : ne lisez donc que ce qui est dit des assertions :

```console
$ four-loops check
...
error: claim: src/groceries/basket/CONCEPT.proposed.als:30: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$0; gift Basket$0 -> Item$0
  State$2: holds Basket$0 -> Item$0; gift Basket$0 -> Item$1
...
```

L’assertion est mise en défaut, comme il se doit : elle veille sur cette condition. Retournez au projet, où rien n’a changé.

- **Si l’assertion avait tenu malgré tout**, elle ne vous aurait rien appris de `choose` et vous auriez cherché la phrase qui a besoin de la condition, ou renoncé à la condition.
- **Choisissez l’erreur qui rend fausse la phrase elle-même.** Qu’une erreur mette une assertion en défaut ne montre pas qu’une autre le ferait : [Ce que vaut une assertion](../why/what-a-claim-is-worth.md) dit ce qui reste inaperçu.

## Énoncer ce que plusieurs concepts gardent ensemble

`groceries` a un autre concept, *Later* (plus tard), pour les articles que quelqu’un met de côté afin de les acheter un autre jour. Sa notice dit :

> What is brought back is as it was. (Ce que l’on fait revenir est tel qu’il était.)

En est-il ainsi d’un article qui se trouvait dans un panier ? *Later* ne peut le dire. Il sait quels articles attendent chez lui et ne sait rien des paniers. *Basket* ne le peut pas davantage, qui ne sait rien de ce qui est mis de côté. La réponse se trouve dans le code qui relie les deux, dans `src/groceries/syncs/`, et c’est là que la phrase est énoncée en assertion, dans un fichier nommé `TIES.als`. Un agent l’écrit, comme il écrit un test : ce n’est pas une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> et cela n’attend le oui de personne.

*Later* a des assertions qui lui sont propres, avec un `State` qui contient ce qui est en attente, `waiting`, et les actions `set_aside` et `bring_back`. Le nouveau fichier [les ouvre](../reference/claims.md#les-assertions-entre-concepts), ainsi que celles de *Basket*, chacune par le nom de son dossier, avec une capitale.

Commencez par le code et non par les notices. Lisez chaque fonction qui passe quelque chose d’un concept à l’autre et écrivez un prédicat qui dise ce qu’elle fait, avec son nom au-dessus. Dites aussi ce à quoi elle ne touche pas :

```alloy
-- What Basket and Later keep together, through the code of this folder.
open Basket as B
open Later as L

-- One item, as each of the two knows it.
one sig Same { item: L/Item one -> one B/Item }

-- `when_set_aside`, in item_set_aside.py, takes the item out of every basket.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds - B/Basket -> Same.item[i]
  post.gift = pre.gift - B/Basket -> Same.item[i]
}
-- `when_brought_back`, in item_brought_back.py, tells no basket.
pred returns[pre, post: B/State] {
  post.holds = pre.holds
  post.gift = pre.gift
}

-- "What is brought back is as it was."
-- Taken for granted of Basket, whose own claims try it: the gift in a basket is one of its own items.
assert AsItWas {
  all a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and leaves[a, b, i] and L/bring_back[y, z, i] and returns[b, c]
      implies c.holds = a.holds and c.gift = a.gift
}
check AsItWas for 3
```

`Same` dit que l’article de *Basket* et l’article de *Later* sont une seule chose. `B/sound[a]` part d’un moment que *Basket* permet : c’est le prédicat des assertions ci-dessus. Laissez Alloy s’y essayer :

```console
$ four-loops check
...
error: claim: src/groceries/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
  a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
  B/State$2: holds B/Basket$0 -> B/Item$0, ...
  B/State$1: holds B/Basket$0 -> B/Item$1, ...
  ...
  Same$0: item L/Item$0 -> B/Item$2, L/Item$1 -> B/Item$1, L/Item$2 -> B/Item$0
  ...
  look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
...
```

Contée comme une histoire : Ada met par erreur les chocolats de côté et les fait revenir une minute plus tard. Ils n’attendent plus et son panier ne les contient plus.

Trois choses peuvent être fautives ; vous les regardez ici dans un autre ordre que plus haut :

1. **Le fichier.** `when_set_aside` fait-elle ce que dit `leaves` ? Une méprise à cet endroit est la plus probable et la moins coûteuse à corriger.
2. **Le code.** Ici, `when_set_aside` ôte bien l’article et `when_brought_back` ne le remet nulle part. Chaque concept tient parole, le programme non. Écrivez un test qui le montre, puis corrigez le code.
3. **La phrase.** La notice aurait-elle dû promettre moins ? C’est au propriétaire de le dire, par une question sur *Later*.

Mettons que le code soit corrigé, de sorte que les paniers gardent un article mis de côté et n’en tiennent pas compte tant qu’il attend. Le prédicat dit alors ce que le code fait à présent :

```alloy
-- `when_set_aside`, in item_set_aside.py, leaves the baskets as they are: they pass over what waits.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds
  post.gift = pre.gift
}
```

L’assertion tient. Comme auparavant, cela ne dit quelque chose que si elle peut être mise en défaut ; il est aisé ici de le demander dans le fichier même : contez la même histoire sans `leaves` et laissez Alloy trouver la promesse rompue.

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and L/bring_back[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

`WithoutLeaves` laisse ouvert ce que deviennent les paniers de `a` à `b` et trouve la promesse rompue : l’assertion regarde donc bien ce que fait `when_set_aside`. Écrivez-en un autre pour `returns`. Si le premier n’avait rien trouvé, le contrôle aurait échoué et vous aurait dit qu’aucune promesse n’a besoin de ce prédicat. Pour savoir si l’assertion remarquerait telle erreur particulière de `when_set_aside`, on procède comme [ci-dessus](#éprouver-une-assertion-qui-tient), en gâtant `leaves` dans une copie, qui contient ici `src/groceries/later` et `src/groceries/syncs` en plus.

Rien ne compare le fichier au code. Quiconque change `when_set_aside` change `leaves` dans le même commit et Alloy éprouve de nouveau l’assertion. N’écrivez pas un tel fichier pour une phrase qu’un concept garde à lui seul. N’attendez pas non plus le meilleur de son exécution : la plus grande part de ce qu’il trouve, vous le trouvez en lisant le code pour le consigner.

## Voir aussi

- [Les assertions d’un concept](../reference/claims.md) : chacune de leurs formes et ce que dit chaque erreur ;
- [Ce que vaut une assertion](../why/what-a-claim-is-worth.md) : ce qu’elle ne prouve pas.

<!-- translates d8aee8d0b595c780dc7a6f5d11a9b1e3142420ce -->
