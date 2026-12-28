# 论断的价值

**论断<sup>[📚](../lexicon.md#论断 "claim")</sup>的价值，在于那个足以推翻它的案例**。论断是词条<sup>[📚](../lexicon.md#词条 "entry")</sup>里的一个句子，用 [Alloy](https://alloytools.org) 再陈述一遍，好让程序去找一个世界，在那里这句话不成立。论断只要成立，照各个动作所写的来看，便没有哪个小世界与这句话相违。至于您的代码，论断一个字也没有说。怎样写论断，请看[参考](../reference/claims.md)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-sentence-that-breaks-dark.svg">
  <img alt="句子是：一张订单只付一次钱。案例：在一个时刻，Order$2 已用银行卡付款；它又付了一次，到了下一个时刻，同一张订单成了用代金券付款。没有哪句话禁止它。" src="../diagrams/a-sentence-that-breaks-light.svg">
</picture>

## 一个可能不成立的句子

*Order*（订单）定下一个人买的是什么，付的又是什么。它的词条说 *An order is paid once*（一张订单只付一次钱），并给出两个动作：一是下订单，一是为订单付款，银行卡、代金券皆可。倘若一张订单付第二次也无人阻拦，这句话便只是心愿。细心的读者或许看得出来。Alloy 则动手去找那个案例。

要问它，先写下这个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>记着什么，再写每个动作怎样改动这些：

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

- **`sig` 的意思是“有这样一类东西”**。`State` 是一个时刻：下过哪些订单，每张订单又付了哪一笔款，至多一笔（`lone`）。
- **动作比较的是两个时刻**。`pay` 的第一行说它何时可以发生：订单已下，还没有付款。第二行说发生之后有何不同。

句子本身，不过再添一行，写在它所陈述的原话之下。`step` 代表两个动作，哪一个都行：

```alloy
-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4
```

用平常的话来说：从一个时刻到下一个时刻，不论其间发生的是哪个动作，付过款的订单，付款仍是原来那一笔。

## 三种回答

### “找到一个”

从 `pay` 里去掉 `and no pre.payment[o]` 这几个词，只当是有人忘了写，Alloy 便拿出一个案例来作答：

```console
error: claim: src/groceries/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$2
  State$0: placed Order$2; payment Order$2 -> Card$0
  State$1: placed Order$2; payment Order$2 -> Voucher$0
  ...
```

- **这个回答确凿无疑**。盯住 `Order$2` 看：第一个时刻，它用银行卡付款；到了下一个时刻，同一张订单却成了用代金券付款。您可以自己核对一遍。
- **它说明您写的两处文字不能并存**：不是句子说得过头，就是动作说得不够。究竟是哪一处，关乎含义，于是成了一个提问，送到您面前。

### “四个以内，没有”

- **这个回答同样确凿，但只管这般大小的世界**，这个大小称为**范围**<sup>[📚](../lexicon.md#范围 "scope")</sup>。世界再大些，它便算不得证明。
- **范围太小，便什么也检验不到**。错误留着不改，去问 `check PaidOnce for 1`：只有一个时刻，谈不上先后，论断便成立了。
- **这一类缺陷，大多在很小的世界里就会现形**。这个看法颇有凭据，却不是定律：拿 Java 的数据结构来说，故意植入的缺陷，大小不超过三的案例在一种结构里捉住了 91%，在另一种里捉住了 61%（[Marinov 等人](https://www.cs.columbia.edu/~andoni/papers/TR921.pdf)）。

所以，范围要容得下论断的故事，再多给一两样东西的余地。更大的范围，[很快便要耗去大量时间](why-alloy-is-slow-or-fast.md)。

### “还没有算完”

题目太难，给的时间不够用。`check` 便说 `undecided`（未决），退出状态也自成一种：既不算通过，也不算缺陷。

## 供人推翻，不是要人遵守

句子也可以写成 `fact`（事实），即每个世界都必须遵守的规则。这样看似更有力，却把缺陷藏了起来：错误还在 `pay` 里，而凡是会让它现形的世界，Alloy 都奉命略过。

- **规则是叫求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>相信什么，论断是问它由此得出什么**。four-loops 说论断而不说规则，道理就在这里。
- **怎么也推翻不了的论断，等于什么也没有说**。论断若只把动作自身的条件重说一遍，不论词条是什么意思，它都成立。
- **每一条都要试一试**：[在副本里](../how-to/state-a-claim.md#试一试成立的论断)故意改坏一个动作，看着论断被推翻。

论断被推翻，是好消息：您有两个句子不能同时为真，趁着还没有代码建在上面，它便找了出来。

## four-loops 不待吩咐便会问什么

陈述哪些句子，由您选择。另有四问，对任何一组定义都问得，four-loops 会自己去问。

| 所问 | 不通过意味着什么 | 例子 |
|---|---|---|
| 是否**一致**？ | 没有哪个世界满足所有事实，找不到案例，论断便条条成立 | 一个事实说有张订单永不付款，另一个说每张订单都付款 |
| 每样东西是否**可能**，每个动作是否可能？ | 事情既然永远不会发生，关于它的论断便条条白白成立 | `pay` 要求订单既有付款，又没有付款 |
| 两样东西是否**相异**？ | 一个想法定义了两遍 | *已付款*的订单和*已结清*的订单 |
| 每一样是否**独立**？ | 存了两份的东西，有朝一日可能彼此不符 | `State` 里存着 `closed`，却有一个事实把它与 `payment` 绑在一起 |

- **论断若谈两个时刻，后两问便看得少些**。凡带有时刻的，*相异*一概不比，例如 `fun paid[s: State]: set Order`。*独立*看得见事实限定了什么，看不见动作保持了什么。您若疑心一个想法用了两个名字，就陈述二者相同，再盼着这条论断被推翻：

  ```alloy
  assert PaidIsSettled { all s: State | paid[s] = settled[s] }
  check PaidIsSettled for 4
  ```

- **这两问比较的，都是文件写了什么，不是词语指什么**。

- **没有通过的，先确认一遍才说出来**：小世界里可能缺了所需的东西，所以每一类由三个增为五个。

## 它看不见什么

- **Alloy 写的，与句子说的，是不是一回事**。`check` 只核实引文逐字见于词条，并不核实底下的公式是不是同一个意思：论断尽可成立，问的却不多。所以应当有人读它一遍，试着不借程序之力把它推翻。
- **句子是不是您的本意**。定义可以清楚、一致而错误，照样处处通过。
- **同一个想法，在两份词条里用了两个名字**。另有一份词条，譬如 *Cart*，说的若是同一样东西，只是换了说法，也没有谁会拿它与 *Basket* 相比。
- **代码**。代码就算向一张订单收五次钱，论断照样条条成立。反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>往往值得写成测试。`TIES.als` 里[跨概念的论断](../reference/claims.md#跨概念的论断)离代码近些：连接各概念的代码做些什么，由它们说出来，再问某个句子经过这段代码是否依然成立。但代码做些什么，终究是有人写下来的。那人若读错了，或者代码后来变了，论断照旧成立，程序却不然。
- **漫长的历史**。论断只认得两个时刻，或者故事里点到的那几个。*迟早*二字，它说不出来；表示时间的运算符，four-loops 一概拒绝。

## 什么句子值得写成论断

概念可以一条论断也没有。句子值得写成论断，须合乎三条：

1. 可能不成立；
2. 一旦不成立，便会出事；
3. 有朝一日，可能有人改动了它，自己却没有察觉。

**价值有一半，在求解器运行之前便已到手**。要写 `pay`，就得有人决定：没有下过的订单能不能付款，第一笔付款后来又怎样。寻常文字里，这样的问题，一步便跨过去了。

**它为阅读添一分力，却不取代阅读**。有人拿一批寻常的文章请人来读，每篇都暗藏一处矛盾，读者察觉了其中的 36%（[ContraDoc](https://arxiv.org/abs/2311.09182)）。

## 为什么用 Alloy

别的选择，回答的是别的问题：

- **本体推理机**，例如 OWL 2 所用的那些，不受大小限制，却没有顺手的办法来陈述动作。
- **证明助手**，例如 Lean，给出的证明不论多大都成立，只是须有人去找；找来找去找不到，也不说明句子不成立。

Alloy 自己去搜寻，拿案例作答。工具的用途，既是把您作得了主的决定送到您面前，案例便比证明要紧。代价，就是大小的限制。

<!-- translates effd04fa394448ef4f1072bcf3ded499edfed23d -->
