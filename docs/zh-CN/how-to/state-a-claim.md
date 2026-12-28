# 提出论断

走完这份指南，[词条](../reference/entry.md)里的一个句子便已用 Alloy 陈述出来，有一个程序曾设法推翻它，而您也亲眼见过它推翻得了。词条<sup>[📚](../lexicon.md#词条 "entry")</sup>里若有句子可能不成立，便用得着这份指南。它写给撰写论断<sup>[📚](../lexicon.md#论断 "claim")</sup>的一方，智能体也好，您也好。您需要 [Java 和 Alloy](install-four-loops.md)。若从未读过 Alloy，请从[不要求您懂 Alloy 的那一课](../tutorials/an-existing-project-in-rust.md)开始。若已有论断被推翻，请直接看[弄清是谁错了](#弄清是谁错了)。

例子是一个不大的程序 `groceries` 的概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Basket*（购物篮）。它的词条给出三个动作：把一件商品放进购物篮，从中取出，或选作它的礼物，由店家包装。

## 选一个句子

找一个可能不成立的句子：它说的或是无论发生什么都始终为真的事，或是两个动作合起来的结果。用途不可能不成立，要用的词也不可能。*Basket* 的词条说：

> The gift in a basket is one of its own items.（购物篮里的礼物，是它自己的商品之一。）

每个动作之后都是如此吗？这值得一问。

## 写下概念知道什么，每个动作做什么

在词条旁边写一份 `CONCEPT.proposed.als`。先写它所说到的东西，再写在一个时刻所知道的：

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

-- What is known at one moment: the items that each basket holds, and the one to be wrapped.
sig State { holds: Basket -> Item, gift: Basket -> lone Item }
```

`lone` 的意思是至多一个：购物篮可以没有礼物。

然后写每个动作，把它写成两个时刻之间的关系，之前的时刻是 `pre`，之后的时刻是 `post`。先说它何时可能发生，再说每个字段变成什么，保持不变的也要写。词条说了的就写，没有说的一概不写：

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

## 陈述这个句子

在紧靠 `assert` 段落上方的注释里，用双引号逐字引用这个句子。论断说的是：句子若在一个时刻为真，便没有哪个动作会使它在下一个时刻不成立：

```alloy
-- What is true at every moment.
pred sound[s: State] { s.gift in s.holds }

-- "The gift in a basket is one of its own items."
assert GiftIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check GiftIsItsOwn for 3
```

别忘了最后一行。真正发问的是它，在这里，问遍了至多有三件商品、三个购物篮和三个时刻的所有世界。

## 让 Alloy 设法推翻它

运行检查<sup>[📚](../lexicon.md#检查 "check")</sup>：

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

比较这两个时刻，略去没有变的。在第一个时刻，`Basket$2` 里有三件商品，`Item$2` 是它的礼物。在第二个时刻，`Item$2` 已不在其中，却还是礼物。有人把礼物取出了购物篮，仍要付钱请店家包装它。

您的论断若一次就成立，请直接看[试一试成立的论断](#试一试成立的论断)。

## 弄清是谁错了

用词条里的词，把这个案例讲成一个故事，再来评判这个故事：

```mermaid
flowchart TD
  B["论断被推翻：把它的案例讲成故事"] --> Q{"词条对这个故事怎么说？"}
  Q -->|"它禁止"| M["您的论断错了：改正论断"]
  Q -->|"它允许，或没有说，或自相矛盾"| A["询问负责人"]
  A -->|"负责人回答"| W["把负责人的句子写进提议，并改正动作"]
  M --> C["再检查一次"]
  W --> C
```

在这里，词条说商品可以取出，对礼物却只字未提。不要给 `take_out` 再添一个条件，好让错误消失：那是替负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>作决定。请用错误末尾给出的那条命令去问负责人：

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

负责人回答之后，才会看到推荐，尽管提问的文件（在 `.four-loops/questions/` 里）以明文写着它。提问待答期间，论断随之等候，不再使检查失败：

```console
$ four-loops check
...
awaiting the owner: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items.", asked in gift-taken-out
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`, then `four-loops accept`
```

## 写下回答

负责人[回答](answer-a-question.md)之后，请把其句子写进 `CONCEPT.proposed.md`：从这时起，论断又成为错误，直到您照着回答去做。在这里，负责人说，购物篮便没有礼物了。所以要改正这个句子所说到的动作，让它现在把礼物也一并去掉：

```alloy
pred take_out[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds - b -> i
  post.gift = pre.gift - b -> i
}
```

新的句子也是一个论断：

```alloy
-- "A basket whose gift is taken out has no gift, until another is chosen."
assert NoGiftLeft {
  all pre, post: State, i: Item, b: Basket |
    take_out[pre, post, i, b] and pre.gift[b] = i implies no post.gift[b]
}
check NoGiftLeft for 3
```

现在两个都成立，剩下的，便是等候负责人点头：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
claims: 29 of 29 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

总数不止两个，因为其中还有其他概念的论断，以及 [four-loops 自行推导的检验](../reference/claims.md#各项检验)。

## 试一试成立的论断

故意改坏一个动作，看论断被推翻：成立的论断，只有推翻得了，才算说了些什么。请在 git 之外的副本里做，副本需要设置和概念的文件夹。项目的[纪事](find-out-whether-it-helps.md)会把每个被推翻的论断记作它的一个发现，您这一试，也会算作一个：

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/groceries/basket | tar -xf - -C "$copy"
$ cd "$copy"
```

在副本里，从 `choose` 中去掉 `b -> i in pre.holds`，使任何商品都可以选作礼物，然后运行检查。副本里没有词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>，所以只读关于论断的内容：

```console
$ four-loops check
...
error: claim: src/groceries/basket/CONCEPT.proposed.als:30: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$0; gift Basket$0 -> Item$0
  State$2: holds Basket$0 -> Item$0; gift Basket$0 -> Item$1
...
```

它被推翻了，本该如此：论断守着那个条件。请回到项目，那里什么也没有改变。

- **假如论断依然成立**，它便没有告诉您关于 `choose` 的任何事，您就该去找需要这个条件的句子，或者舍弃这个条件。
- **请选能使句子本身不成立的错误**。论断因一个错误而被推翻，并不表明换一个错误也会如此：[论断的价值](../why/what-a-claim-is-worth.md)说明还有什么看不见。

## 为几个概念共同守住的句子提出论断

`groceries` 还有一个概念 *Later*（稍后再买），收的是有人搁在一边、改天再买的商品。它的词条说：

> What is brought back is as it was.（取回来的，与当初一样。）

对原本在购物篮里的商品，也是如此吗？*Later* 说不上来。它知道有哪些商品在它那里等候，对购物篮却一无所知。*Basket* 也说不上来，它对搁在一边的东西一无所知。答案在连接二者的代码里，即 `src/groceries/syncs/`，句子也就在那里写成论断，文件名为 `TIES.als`。它由智能体来写，如同写测试一样：它不是提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，不等候任何人点头。

*Later* 有自己的论断，其中的 `State` 记着什么在 `waiting`（等候），还有动作 `set_aside`（搁在一边）和 `bring_back`（取回）。新文件[打开它们](../reference/claims.md#跨概念的论断)，也打开 *Basket* 的论断，各用其文件夹的名字，首字母大写。

请从代码开始，而不是从词条开始。凡是把东西从一个概念传给另一个概念的函数，都读一遍，各写一个谓词，说明它做什么，并在上方写出它的名字。它不去碰的，也要写明：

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

`Same` 说的是，*Basket* 的商品和 *Later* 的商品是同一样东西。`B/sound[a]` 从 *Basket* 所允许的一个时刻开始：它就是前面那些论断里的谓词。让 Alloy 来试：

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

讲成故事：Ada 误把巧克力搁在一边，一分钟后又取了回来。巧克力不再等候，她的购物篮里却也没有了。

可能出错的有三样，在这里，查看的次序与前面不同：

1. **文件**。`when_set_aside` 做的，是 `leaves` 所说的吗？在这里失手，最为可能，改起来也最省事。
2. **代码**。在这里，`when_set_aside` 确实把商品取了出来，而 `when_brought_back` 哪里也没有放回。两个概念各守其言，程序却没有。请写一个测试来显示它，再改正代码。
3. **句子**。词条本该少许诺一些吗？这要由负责人来说，写成一个关于 *Later* 的提问。

假定代码已经改正，搁在一边的商品仍留在购物篮里，只是在它等候期间，购物篮略过它。这时，谓词要说的便是代码现在所做的：

```alloy
-- `when_set_aside`, in item_set_aside.py, leaves the baskets as they are: they pass over what waits.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds
  post.gift = pre.gift
}
```

论断成立了。和前面一样，只有推翻得了它，这才说明了些什么；而在这里，直接在文件里就很容易问：把同一个故事去掉 `leaves` 再讲一遍，让 Alloy 去发现诺言落空。

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and L/bring_back[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

`WithoutLeaves` 不限定购物篮从 `a` 到 `b` 会变成什么样，而它果然发现诺言落空：论断确实看着 `when_set_aside` 所做的事。请为 `returns` 也写一个。假如它一无所获，检查便会失败，并告诉您没有哪个诺言需要这个谓词。至于论断是否会察觉 `when_set_aside` 的某一个错误，问法[如前](#试一试成立的论断)：在副本里改坏 `leaves`，这里的副本还要有 `src/groceries/later` 和 `src/groceries/syncs`。

没有什么会拿这个文件与代码相比。谁改动 `when_set_aside`，谁就在同一次提交里改动 `leaves`，Alloy 便会再试一次这个论断。一个概念独自守住的句子，不要为它写这样的文件。也不要对运行它抱最大的指望：它能发现的，大半在您为了写下代码所做的事而读代码时，就已经发现了。

## 另见

- [论断](../reference/claims.md)：每一种写法，以及每种错误说的是什么。
- [论断的价值](../why/what-a-claim-is-worth.md)：它不能证明什么。

<!-- translates d8aee8d0b595c780dc7a6f5d11a9b1e3142420ce -->
