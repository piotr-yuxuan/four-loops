# 提出论断

照这份指南做完，[词条](../reference/entry.md)里便有一个句子用 Alloy 陈述了出来，由程序设法推翻过，您也亲眼见到它确实推翻得了。词条<sup>[📚](../lexicon.md#词条 "entry")</sup>里若有句子可能不成立，便用得着这份指南。谁写论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，指南便给谁看，智能体也好，您也好。请先装好 [Java 和 Alloy](install-four-loops.md)。若从未读过 Alloy，请从[不要求懂 Alloy 的那一课](../tutorials/an-existing-project-in-rust.md)开始。若已有论断被推翻，请直接看[弄清是谁错了](#弄清是谁错了)。

例子取自一个不大的程序 `groceries`，是其中的概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Basket*（购物篮）。词条列出三个动作：把一件商品放进购物篮，从篮中取出，或选作这一篮的礼物，由店家包装。

## 选一个句子

找一个可能不成立的句子：说的要么是无论发生什么都始终为真的事，要么是两个动作合起来的结果。用途无所谓成立不成立，要用的词也是如此。*Basket* 的词条说：

> The gift in a basket is one of its own items.（购物篮的礼物，就是篮中的一件商品。）

无论哪个动作之后，都还是如此吗？值得一问。

## 写下概念知道什么，每个动作做什么

在词条旁边写一份 `CONCEPT.proposed.als`。先写其中说到的东西，再写某一时刻所知的情形：

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

-- What is known at one moment: the items that each basket holds, and the one to be wrapped.
sig State { holds: Basket -> Item, gift: Basket -> lone Item }
```

`lone` 的意思是至多一个：购物篮可以没有礼物。

然后逐个写动作，写成前后两个时刻的关系：动作之前是 `pre`，之后是 `post`。先写动作何时可能发生，再写每个字段变成什么，不变的也要写。词条说了的就写，没说的一概不写：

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

把这个句子一字不改，加上双引号，写进紧靠 `assert` 段落上方的注释里。论断说的是：句子若在某一时刻为真，无论发生哪个动作，下一时刻都依然成立：

```alloy
-- What is true at every moment.
pred sound[s: State] { s.gift in s.holds }

-- "The gift in a basket is one of its own items."
assert GiftIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check GiftIsItsOwn for 3
```

别忘了最后一行：真正发问的是它。这里问遍了所有的世界，其中商品、购物篮和时刻各不超过三个。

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

比较这两个时刻，没有变的略去不看。前一个时刻，`Basket$2` 里有三件商品，`Item$2` 是礼物；后一个时刻，`Item$2` 已不在篮中，却还是礼物。有人把礼物取出了购物篮，仍要付钱请店家包装。

您的论断若一次就成立，请直接看[试一试成立的论断](#试一试成立的论断)。

## 弄清是谁错了

用词条里的词，把这个案例讲成故事，再对故事作出评判：

```mermaid
flowchart TD
  B["论断被推翻：把案例讲成故事"] --> Q{"词条对这个故事怎么说？"}
  Q -->|"禁止"| M["您的论断错了：改正论断"]
  Q -->|"允许，或没有说，或自相矛盾"| A["询问负责人"]
  A -->|"负责人回答"| W["把负责人的句子写进提议，并改正动作"]
  M --> C["再检查一次"]
  W --> C
```

这里，词条说商品可以取出，对礼物却只字未提。不要为了让错误消失，便给 `take_out` 再添一个条件：那是替负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>作决定。请用错误末尾的那条命令去问负责人：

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

推荐虽以明文写在提问的文件里（位于 `.four-loops/questions/`），却要等负责人回答之后才会显示。提问待答期间，论断随之等候，检查不再因此失败：

```console
$ four-loops check
...
awaiting the owner: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items.", asked in gift-taken-out
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`, then `four-loops accept`
```

## 写下回答

负责人[回答](answer-a-question.md)之后，请把负责人的句子写进 `CONCEPT.proposed.md`：从这时起，论断又成为错误，直到您照着回答改好为止。这里，负责人说，购物篮便没有礼物了。所以要改正句子说到的那个动作，让它把礼物也一并去掉：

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

现在两个论断都成立，只等负责人点头：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
claims: 29 of 29 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

总数不止两个：其他概念的论断，以及 [four-loops 自行推导的检验](../reference/claims.md#各项检验)，也都算在内。

## 试一试成立的论断

故意改坏一个动作，看论断如何被推翻：论断成立，还要推翻得了，才算言之有物。请在 git 之外的副本里试，副本里要有设置和概念的文件夹。若在项目里试，[纪事](find-out-whether-it-helps.md)会把每个被推翻的论断都记作一次发现，您这一试也算在内：

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/groceries/basket | tar -xf - -C "$copy"
$ cd "$copy"
```

在副本里，从 `choose` 中去掉 `b -> i in pre.holds`，这样任何商品都可以选作礼物，然后运行检查。副本里没有词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>，所以只看说到论断的那几行：

```console
$ four-loops check
...
error: claim: src/groceries/basket/CONCEPT.proposed.als:30: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$0; gift Basket$0 -> Item$0
  State$2: holds Basket$0 -> Item$0; gift Basket$0 -> Item$1
...
```

论断被推翻了，本该如此：它守着的正是那个条件。请回到项目，那里什么也没有变。

- **假如论断依然成立**，关于 `choose`，它便什么也没有说明；您就该去找需要这个条件的句子，或者舍弃这个条件。
- **请选能使句子本身不成立的错误**。论断因这个错误而被推翻，换一个错误却未必：还有什么看不见，见[论断的价值](../why/what-a-claim-is-worth.md)。

## 几个概念共守的句子

`groceries` 还有一个概念 *Later*（稍后再买），收的是有人搁在一边、改天再买的商品。词条说：

> What is brought back is as it was.（取回来的，与当初一样。）

商品原本若在购物篮里，也是如此吗？*Later* 说不上来：哪些商品在它那里等候，它知道；购物篮的事，它一无所知。*Basket* 也说不上来：搁在一边的东西，它一无所知。答案在连接二者的代码里，即 `src/groceries/syncs/`；句子也就在那里写成论断，文件名为 `TIES.als`。这个文件由智能体来写，如同写测试：它不是提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，不必等谁点头。

*Later* 有自己的论断：`State` 记着哪些在 `waiting`（等候），动作有 `set_aside`（搁在一边）和 `bring_back`（取回）。新文件[打开这些论断](../reference/claims.md#跨概念的论断)，也打开 *Basket* 的，各用所在文件夹的名字，首字母大写。

请从代码入手，不要从词条入手。凡是把东西从一个概念传给另一个概念的函数，都读一遍，各写一个谓词，说明函数做什么，并在上方写出函数名。函数不去碰的，也要写明：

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

`Same` 的意思是，*Basket* 的商品和 *Later* 的商品是同一样东西。`B/sound[a]` 从 *Basket* 所允许的某一时刻开始：它就是前面那些论断里的谓词。让 Alloy 来试：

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

讲成故事：Ada 误把巧克力搁在一边，一分钟后又取了回来。巧克力不再等候，购物篮里却也没有了。

可能出错的有三处，这里查看的次序与前面不同：

1. **文件**。`when_set_aside` 所做的，果真如 `leaves` 所说吗？这里最容易失手，改起来也最省事。
2. **代码**。这里，`when_set_aside` 确实把商品取了出来，`when_brought_back` 却没有放回任何地方。两个概念各守其言，程序却没有。请写一个测试，把错处显出来，再改正代码。
3. **句子**。词条是否许诺得太多？这要由负责人来说，请就 *Later* 写一个提问。

假定代码已经改正：商品搁在一边，仍留在购物篮里，只是等候期间，购物篮把它略过。谓词便照代码现在所做的来写：

```alloy
-- `when_set_aside`, in item_set_aside.py, leaves the baskets as they are: they pass over what waits.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds
  post.gift = pre.gift
}
```

论断成立了。和前面一样，还要推翻得了，才算言之有物；这一回，在文件里问便很容易：去掉 `leaves`，把同一个故事再讲一遍，让 Alloy 去发现诺言落空。

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and L/bring_back[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

从 `a` 到 `b`，购物篮会变成什么样，`WithoutLeaves` 不作限定，结果发现诺言落空：论断确实顾及了 `when_set_aside` 所做的事。请为 `returns` 也写一个。假如它一无所获，检查便会失败，并告诉您没有哪个诺言需要这个谓词。至于 `when_set_aside` 若有某个特定的错误，论断会不会察觉，问法[如前](#试一试成立的论断)：在副本里改坏 `leaves`，这回副本里还要有 `src/groceries/later` 和 `src/groceries/syncs`。

没有哪个工具会拿这个文件与代码比对。谁改动 `when_set_aside`，谁就在同一次提交里改动 `leaves`，Alloy 便会把论断再试一次。句子若由一个概念独自守住，不要写这样的文件。也不要对运行寄望太高：它能发现的毛病，大半在您为写这个文件而读代码时，就已经发现了。

## 另见

- [论断](../reference/claims.md)：各种写法，以及各种错误的意思。
- [论断的价值](../why/what-a-claim-is-worth.md)：论断不能证明什么。

<!-- translates d8aee8d0b595c780dc7a6f5d11a9b1e3142420ce -->
