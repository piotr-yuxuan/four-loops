# Énoncer une assertion

Au terme de ce guide, vous aurez énoncé en Alloy une phrase d’une [notice](../reference/entry.md), un programme se sera efforcé de la mettre en défaut et vous aurez vu qu’il pouvait y parvenir. Ce guide vous est utile quand une notice<sup>[📚](../lexicon.md#notice "entry")</sup> contient une phrase qui pourrait être fausse. Il s’adresse à quiconque écrit les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, un agent ou vous-même. Il vous faut [Java et Alloy](install-four-loops.md). Si vous n’avez jamais lu d’Alloy, commencez par [la leçon qui n’en suppose aucune connaissance](../tutorials/an-existing-project-in-rust.md). Si une assertion est déjà mise en défaut, allez à [Chercher d’où vient l’erreur](#chercher-doù-vient-lerreur).

L’exemple est le concept<sup>[📚](../lexicon.md#concept "concept")</sup> *Basket* (le panier) d’un petit programme, `groceries` (les commissions). Sa notice prévoit trois actions : mettre un article dans un panier, l’en ôter, ou l’y choisir pour cadeau, que le magasin emballe.

## Choisir la phrase

Cherchez-en une qui pourrait être fausse : ce qui reste vrai quoi qu’il arrive, ou ce à quoi aboutissent deux actions. Un but ne peut être faux ; un mot à employer, pas davantage. On lit dans la notice de *Basket* :

> The gift in a basket is one of its own items. (Le cadeau d’un panier est l’un de ses propres articles.)

Est-ce vrai après chaque action ? La question mérite d’être posée.

## Consigner ce que sait le concept et ce que fait chaque action

Écrivez `CONCEPT.proposed.als`, à côté de la notice. Déclarez-y d’abord les choses dont il est question, puis ce que l’on sait à un moment donné :

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

-- What is known at one moment: the items that each basket holds, and the one to be wrapped.
sig State { holds: Basket -> Item, gift: Basket -> lone Item }
```

`lone` veut dire un tout au plus : un panier peut n’avoir pas de cadeau.

Donnez ensuite à chaque action la forme d’une relation entre le moment qui la précède, `pre`, et le moment qui la suit, `post`. Dites quand elle peut avoir lieu, puis ce que devient chaque champ, même s’il ne change pas. Écrivez ce que dit la notice et rien de plus :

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

## Mettre la phrase à l’épreuve d’Alloy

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

Comparez les deux moments et laissez de côté ce qui ne change pas. Au premier, `Basket$2` contient trois articles et `Item$2` est son cadeau. Au second, `Item$2` n’y est plus et demeure pourtant le cadeau. Quelqu’un a ôté le cadeau du panier et paiera pour le faire emballer.

Si la vôtre tient du premier coup, allez à [Éprouver une assertion qui tient](#éprouver-une-assertion-qui-tient).

## Chercher d’où vient l’erreur

Faites le récit du cas, dans les termes de la notice, puis jugez ce récit :

```mermaid
flowchart TD
  B["Une assertion est mise en défaut : faites le récit de son cas"] --> Q{"Que dit la notice de ce récit ?"}
  Q -->|"elle l’interdit"| M["Vos assertions sont fautives : corrigez-les"]
  Q -->|"elle le permet, se tait ou se contredit"| A["Demandez au propriétaire"]
  A -->|"il répond"| W["Écrivez sa phrase dans la proposition et corrigez l’action"]
  M --> C["Contrôlez de nouveau"]
  W --> C
```

Ici, la notice dit que l’on peut ôter un article, mais ne dit rien du cadeau. Ne faites pas disparaître l’erreur en ajoutant une condition à `take_out` : ce serait décider à la place du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>. Posez-lui la question, par la commande qui termine le message d’erreur :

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

Le propriétaire ne voit la recommandation qu’une fois qu’il a répondu, quoique le fichier de la question, dans `.four-loops/questions/`, la contienne en clair. Tant que la question est ouverte, l’assertion attend avec elle et ne fait plus échouer le contrôle :

```console
$ four-loops check
...
awaiting the owner: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items.", asked in gift-taken-out
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`, then `four-loops accept`
```

## Consigner la réponse

Une fois que le propriétaire a [répondu](answer-a-question.md), l’assertion redevient une erreur, jusqu’à ce que vous donniez suite à la réponse : écrivez sa phrase dans `CONCEPT.proposed.md`. Ici, il a répondu que le panier n’avait plus de cadeau. Corrigez donc l’action dont parle la phrase, qui ôte désormais aussi le cadeau :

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

Les deux tiennent à présent et ce qui reste attend l’assentiment du propriétaire :

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
claims: 29 of 29 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

Le compte dépasse deux, parce qu’il comprend les assertions des autres concepts et les vérifications que [four-loops déduit](../reference/claims.md#les-vérifications) de lui-même.

## Éprouver une assertion qui tient

Faussez une action à dessein et voyez l’assertion mise en défaut : celle qui tient ne vous apprend quelque chose que si elle peut l’être. Faites-le dans une copie hors de git, avec les réglages et le dossier du concept. [Le journal](find-out-whether-it-helps.md) du projet consigne chaque assertion mise en défaut comme une trouvaille ; votre essai y passerait pour l’une d’elles :

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/groceries/basket | tar -xf - -C "$copy"
$ cd "$copy"
```

Là, ôtez `b -> i in pre.holds` de `choose`, de sorte que l’on puisse choisir n’importe quel article, puis lancez le contrôle. La page des mots n’est pas dans la copie : ne lisez donc que ce qui concerne les assertions :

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

- **Si l’assertion avait tenu malgré tout**, elle ne vous aurait rien appris sur `choose` et il vous aurait fallu chercher la phrase qui exige cette condition, ou renoncer à celle-ci.
- **Choisissez l’erreur qui rend fausse la phrase elle-même.** Qu’une erreur mette une assertion en défaut ne prouve pas qu’une autre le ferait : [Ce que vaut une assertion](../why/what-a-claim-is-worth.md) dit ce qui passe inaperçu.

## Énoncer ce que plusieurs concepts garantissent ensemble

`groceries` a un autre concept, *Later* (plus tard), pour les articles que l’on met de côté afin de les acheter un autre jour. On lit dans sa notice :

> What is brought back is as it was. (Ce que l’on reprend est tel qu’il était.)

Est-ce vrai d’un article qui se trouvait dans un panier ? *Later* ne peut le dire. Il sait quels articles attendent chez lui, mais ignore tout des paniers. *Basket* ne le peut pas davantage, qui ignore tout de ce que l’on met de côté. La réponse se trouve dans le code qui relie les deux, dans `src/groceries/syncs/`, et c’est là que l’on énonce la phrase en assertion, dans un fichier nommé `TIES.als`. Un agent écrit ce fichier, comme il écrit un test : le fichier n’est pas une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> et n’attend l’assentiment de personne.

*Later* a ses propres assertions, avec un `State` qui contient ce qui attend, `waiting`, et les actions `set_aside` et `bring_back`. Le nouveau fichier [les ouvre](../reference/claims.md#les-assertions-entre-concepts), ainsi que celles de *Basket*, en nommant chaque fois le dossier du concept, avec une capitale.

Commencez par le code et non par les notices. Lisez chaque fonction qui transmet quelque chose d’un concept à l’autre et écrivez un prédicat qui dise ce qu’elle fait, en inscrivant au-dessus le nom de cette fonction. Dites aussi ce à quoi elle ne touche pas :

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

`Same` dit que l’article de *Basket* et l’article de *Later* sont une seule et même chose. Avec `B/sound[a]`, on part d’un moment que *Basket* permet : c’est le prédicat des assertions ci-dessus. Laissez Alloy s’y essayer :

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

En voici le récit : Ada met par erreur les chocolats de côté et les reprend une minute plus tard. Ils n’attendent plus, mais son panier ne les contient plus.

L’erreur peut venir de trois endroits ; examinez-les ici dans un autre ordre que plus haut :

1. **Le fichier.** `when_set_aside` fait-elle ce que dit `leaves` ? Une méprise à cet endroit est ce qu’il y a de plus probable et de moins coûteux à corriger.
2. **Le code.** Ici, `when_set_aside` ôte bien l’article, mais `when_brought_back` ne le remet nulle part. Chaque concept tient parole, le programme non. Écrivez un test qui le montre, puis corrigez le code.
3. **La phrase.** La notice aurait-elle dû promettre moins ? C’est au propriétaire de le dire, en réponse à une question sur *Later*.

Supposons le code corrigé, de sorte que les paniers conservent un article mis de côté, mais n’en tiennent pas compte tant qu’il attend. Le prédicat dit alors ce que le code fait à présent :

```alloy
-- `when_set_aside`, in item_set_aside.py, leaves the baskets as they are: they pass over what waits.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds
  post.gift = pre.gift
}
```

L’assertion tient. Là encore, cela n’apprend quelque chose que si elle peut être mise en défaut ; il est aisé ici de s’en assurer dans le fichier même : reprenez le même récit sans `leaves` et laissez Alloy trouver la promesse rompue.

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and L/bring_back[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

`WithoutLeaves` ne dit pas ce que deviennent les paniers de `a` à `b` et trouve la promesse rompue : l’assertion tient donc bien compte de ce que fait `when_set_aside`. Écrivez-en un autre pour `returns`. Si le premier n’avait rien trouvé, le contrôle aurait échoué et vous aurait dit qu’aucune promesse n’avait besoin de ce prédicat. Pour savoir si l’assertion décèlerait telle erreur particulière de `when_set_aside`, procédez comme [ci-dessus](#éprouver-une-assertion-qui-tient), en faussant `leaves` dans une copie, qui doit ici contenir aussi `src/groceries/later` et `src/groceries/syncs`.

Rien ne compare le fichier au code. Quiconque change `when_set_aside` change `leaves` dans le même commit et Alloy éprouve de nouveau l’assertion. N’écrivez pas de tel fichier pour une phrase dont un seul concept répond. N’attendez pas non plus de son exécution le plus grand profit : l’essentiel de ce qu’il trouve, vous le découvrez en lisant le code afin d’écrire le fichier.

## Voir aussi

- [Les assertions d’un concept](../reference/claims.md) : chacune de leurs formes et ce que dit chaque erreur ;
- [Ce que vaut une assertion](../why/what-a-claim-is-worth.md) : ce qu’elle ne prouve pas.

<!-- translates d8aee8d0b595c780dc7a6f5d11a9b1e3142420ce -->
