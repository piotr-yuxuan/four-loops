# 论断的价值

**论断<sup>[📚](../lexicon.md#论断 "claim")</sup>的价值，在于那个足以推翻它的案例**。论断是词条<sup>[📚](../lexicon.md#词条 "entry")</sup>里的一个句子，用 [Alloy](https://alloytools.org) 再陈述一遍，好让程序去找一个这句子不成立的世界。只要论断成立，就没有哪个小世界与这个句子相违，前提是各个动作确如所写。至于您的代码，它一个字也没有说。怎样写论断，请看[参考](../reference/claims.md)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-sentence-that-breaks-dark.svg">
  <img alt="句子是：一张订单只付一次钱。案例：在一个时刻，Order$2 已用银行卡付款；它又付了一次，到了下一个时刻，同一张订单成了用代金券付款。没有什么禁止这件事。" src="../diagrams/a-sentence-that-breaks-light.svg">
</picture>

## 一个可能不成立的句子

*Order*（订单）确定一个人买了什么，又为此付了什么。它的词条说 *An order is paid once*（一张订单只付一次钱），并给出两个动作：下订单，以及为订单付款，用银行卡或代金券。如果没有什么阻止一张订单付第二次，这个句子便只是一个心愿。细心的读者或许会留意到。Alloy 则动手去找那个案例。

要发问，先写下这个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>记着什么，再写每个动作对它做了什么：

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

- **`sig` 的意思是“有这样一类东西”**。`State` 是一个时刻：已下的各张订单，以及每张订单至多一笔的付款（`lone`）。
- **一个动作比较两个时刻**。`pay` 的第一行说它何时可能发生：订单已下，且还没有付款。第二行说此后有什么不同。

句子本身只是再添一行，写在它所陈述的原话之下。`step` 代表两个动作中的任何一个：

```alloy
-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4
```

译成平常的话：不论哪个动作把我们从一个时刻带到下一个时刻，已经付过款的订单，付款仍是原来那一笔。

## 三种回答

### “这里有一个”

把 `and no pre.payment[o]` 这几个词从 `pay` 中去掉，就像有人忘了写那样，Alloy 便以一个案例作答：

```console
error: claim: src/groceries/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$2
  State$0: placed Order$2; payment Order$2 -> Card$0
  State$1: placed Order$2; payment Order$2 -> Voucher$0
  ...
```

- **这个回答是确定的**。跟着 `Order$2` 看：在第一个时刻，它用银行卡付款；到了下一个时刻，同一张订单成了用代金券付款。您可以亲手核对。
- **它说明您写的两处文字不能并存**：不是句子说得过头，就是动作说得不够。究竟是哪一处，关乎含义，于是成为向您的提问。

### “四个以内，没有”

- **这个回答也是确定的，但只就那样大小的世界而言**，这个大小称为**范围**<sup>[📚](../lexicon.md#范围 "scope")</sup>。对更大的世界，它不是证明。
- **范围太小，便什么也没有检验**。让错误留着，去问 `check PaidOnce for 1`：论断成立，因为只有一个时刻，便谈不上先后。
- **这一类缺陷，大多在很小的世界里就会现形**。这是证据充分的信念，不是定律：就 Java 的数据结构而言，大小不超过三的案例，在一种结构里捉住了 91% 的植入缺陷，在另一种里捉住了 61%（[Marinov 等人](https://www.cs.columbia.edu/~andoni/papers/TR921.pdf)）。

所以，给论断留出讲完它的故事的余地，再多给一两个。范围再大，[不久便要耗去大量时间](why-alloy-is-slow-or-fast.md)。

### “我还没有做完”

题目太难，给的时间不够。`check` 说 `undecided`（未决），并以一个专用的状态退出：既不算通过，也不算缺陷。

## 供人推翻，不是要人遵守

也可以把一个句子写成 `fact`（事实），即每个世界都必须遵守的规则。它看上去更为有力，却把缺陷藏了起来：错误仍在 `pay` 里，而凡是会使错误现形的世界，Alloy 都奉命略过。

- **规则告诉求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>该相信什么，论断则问它由此得出什么**。four-loops 说论断而不说规则，道理就在这里。
- **没有什么推翻得了的论断，等于什么也没有说**。论断若只是重复动作自身的条件，那么不论词条是什么意思，它都成立。
- **每一个都试一试**：故意改坏一个动作，[在副本里](../how-to/state-a-claim.md#试一试成立的论断)做，看论断被推翻。

论断被推翻是好消息：趁着还没有代码建在上面，它就找到了您的两个句子不能同时为真的地方。

## four-loops 不待吩咐便会问什么

陈述哪些句子，由您选择。另有四问，对任何一组定义都问得，four-loops 会自己去问。

| 所问 | 不通过意味着什么 | 例子 |
|---|---|---|
| 是否**一致**？ | 没有哪个世界满足每一个事实，于是每个论断都因为没有案例而成立 | 一个事实说有某张订单永远不付款，另一个说每张订单都付款 |
| 每样东西是否**可能**，每个动作是否可能？ | 永远不会发生的事，使关于它的每个论断都白白成立 | `pay` 要求订单既有付款，又没有付款 |
| 两样东西是否**相异**？ | 一个想法定义了两遍 | *已付款*的订单和*已结清*的订单 |
| 每一样是否**独立**？ | 存了两份的东西，有朝一日可能彼此不符 | `State` 保存着 `closed`，而一个事实把它系在 `payment` 上 |

- **在关于两个时刻的论断里，后两问看到的较少**。*相异*不比较任何带有时刻的东西，例如 `fun paid[s: State]: set Order`。*独立*看得见事实所限定的，看不见动作所保持的。您若疑心同一个想法用了两个名字，就陈述二者相同，并盼着它被推翻：

  ```alloy
  assert PaidIsSettled { all s: State | paid[s] = settled[s] }
  check PaidIsSettled for 4
  ```

- **两者比较的都是文件所说的，不是其中的词所指的**。

- **不通过的，先经确认，才说出来**：每一类东西由三个增为五个，因为小世界里可能缺了它所需要的。

## 它看不见什么

- **Alloy 所说的，是不是句子所说的**。`check` 核实引文逐字见于词条，并不核实引文之下的公式是同一个意思：论断可能成立，而所问甚少。所以应当有人把它读一遍，并试着亲手推翻它。
- **句子是不是您的本意**。一个清楚、一致而错误的定义，处处都通过。
- **同一个想法，在两份词条里用了两个名字**。没有什么会拿 *Basket* 与另一份词条相比，譬如 *Cart*，哪怕后者换了说法，描述的是同一样东西。
- **代码**。代码可以向一张订单收五次钱，而每个论断都成立。反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>往往值得写成一个测试。`TIES.als` 里[跨概念的论断](../reference/claims.md#跨概念的论断)离代码更近：它们说出连接各概念的代码做什么，并问某个句子经过这段代码之后是否依然成立。但代码做什么，是有人写下来的。若是此人读错了，或者代码后来变了，论断照旧成立，程序却不然。
- **漫长的历史**。论断只知道两个时刻，或故事所写出的寥寥几个。它说不了*迟早*，而 four-loops 拒绝表示时间的运算符。

## 什么句子配得上一个论断

一个概念可以一个论断也没有。句子要配得上论断，须满足三条：

1. 它可能不成立；
2. 它若不成立，便会出事；
3. 有朝一日，有人可能改动了它而不自知。

**价值的一半，在求解器运行之前便已到手**。要写 `pay`，就得有人决定，从未下过的订单能不能付款，它的第一笔付款又会怎样。寻常的文字，容人从这样的问题上一步跨过去。

**它为阅读添力，并不取代阅读**。有人请读者读一批寻常的文本，每篇都植入了一处矛盾，读者察觉了其中的 36%（[ContraDoc](https://arxiv.org/abs/2311.09182)）。

## 为什么用 Alloy

别的选择，回答的是别的问题：

- **本体的推理机**，例如用于 OWL 2 的那些，没有大小的限制，却也没有自然的方式来陈述动作。
- **证明助手**，例如 Lean，给出的证明在任何大小下都成立，但须有人把它找出来；而找不到证明，并不说明句子不成立。

Alloy 自己去搜寻，并以案例作答。一件工具，用途若是把您作得了的决定送到您面前，案例便比证明要紧。大小的限制，就是代价。

<!-- translates effd04fa394448ef4f1072bcf3ded499edfed23d -->
