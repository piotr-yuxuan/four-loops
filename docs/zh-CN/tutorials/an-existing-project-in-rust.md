# 一个已有的 Rust 项目

学完这一课，拿到一个已有的程序，您就能找出其中哪个想法顶着两个名字；能用寥寥几行说出它的含义，让求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>在您的话里找漏洞；再把代码搬到这个想法如今安身的地方。拿来练手的程序不大，也能用，只是已经开始自相矛盾。

程序的每个想法，four-loops 都存有一段短文，编程智能体动笔之前先读。使用的方式有[三种](../../../README.zh-CN.md#选择您的方式)，后一种总包含前一种：

- **词语**：只有短文。[您的第一个词](your-first-word.md)教的是这一种，课也短些。
- **词语和墙**<sup>[📚](../lexicon.md#墙 "wall")</sup>：每个想法还各有一个文件夹，凡有导入从一个通往另一个，检查<sup>[📚](../lexicon.md#检查 "check")</sup>都会找出来。[一个新的 Python 项目](a-new-project-in-python.md)教的是这一种。
- **词语、墙和论断**<sup>[📚](../lexicon.md#论断 "claim")</sup>：另有一个求解器，设法推翻短文里的某些句子。**本课教的就是这一种**。

大约四十分钟。请备好 Rust、git 和 `four-loops`，连同它的 Java 和 Alloy（[安装 four-loops](../how-to/install-four-loops.md)）。Rust 得懂一点；Alloy 则一窍不通也无妨。

全课的路线如下：

```mermaid
flowchart LR
  see["看一个程序<br/>自相矛盾"] --> say["说出它的<br/>两个想法<br/>是什么"]
  say --> solve["让求解器找出<br/>遗漏的案例"]
  solve --> decide["由您决定，<br/>并认可短文"]
  decide --> move["把代码搬到<br/>短文之下"]
```

凡 `$` 之后的命令，请逐条输入。输出列在命令下面，其中 `...` 代表略去的内容，或因机器而异之处。凡列出文件，路径都写在它的上方，请把全文照此存好。途中有七道思考题，每道的答案，下一步都用得着，所以请先自己作答，再打开来看。

## 这个程序

程序名叫 `groceries`，替您付买菜的钱。先建一个同名的空文件夹，进去：

```console
$ mkdir groceries
$ cd groceries
```

凡是 crate，都得有清单文件：

`Cargo.toml`：

```toml
[package]
name = "groceries"
version = "0.1.0"
edition = "2024"
```

代码分三个文件。第一个写明订单是什么，又是用什么付的钱：

`src/order.rs`：

```rust
//! What somebody bought, and what paid for it.

#[derive(Debug, PartialEq)]
pub enum Payment {
    Card(u32),
    Voucher(u32),
}

pub struct Order {
    pub items: Vec<String>,
    pub payment: Option<Payment>,
}

impl Order {
    pub fn place(items: Vec<String>) -> Order {
        let payment = None;
        Order { items, payment }
    }

    pub fn pay(&mut self, payment: Payment) {
        self.payment = Some(payment);
    }
}

#[test]
fn an_order_says_what_paid_for_it() {
    let mut order = Order::place(vec!["milk".to_string()]);
    assert_eq!(order.payment, None);
    order.pay(Payment::Card(120));
    assert_eq!(order.payment, Some(Payment::Card(120)));
}
```

第二个把买的东西加起来，送去收银台结账。若有代金券，就全用代金券付：

`src/basket.rs`：

```rust
//! What somebody is about to buy, and the way to the checkout.

use crate::order::{Order, Payment};

/// One thing in the cart.
pub struct CartItemDto {
    pub name: String,
    pub pence: u32,
}

/// What came of the checkout.
pub struct TrolleyTotals {
    pub paid_by_voucher: bool,
    pub left_to_pay: u32,
}

/// Pays for what is named. A voucher pays for all of it.
pub fn check_out(names: &[String], voucher: bool) -> (Order, TrolleyTotals) {
    let mut cart = Vec::new();
    for name in names {
        let pence = price(name);
        cart.push(CartItemDto { name: name.clone(), pence });
    }
    let total = cart.iter().map(|item| item.pence).sum();
    let mut order = Order::place(cart.into_iter().map(|item| item.name).collect());
    let mut left_to_pay = total;
    if voucher {
        order.pay(Payment::Voucher(total));
        left_to_pay = 0;
    }
    order.pay(Payment::Card(total));
    (order, TrolleyTotals { paid_by_voucher: voucher, left_to_pay })
}

fn price(name: &str) -> u32 {
    match name {
        "bread" => 140,
        "eggs" => 220,
        "milk" => 120,
        _ => panic!("the shop has no {name}"),
    }
}

/// The line that says what was in the basket, and what paid for it.
pub fn line(order: &Order) -> String {
    let paid = match &order.payment {
        Some(Payment::Card(pence)) => format!("{pence}p, by card"),
        Some(Payment::Voucher(pence)) => format!("{pence}p, by voucher"),
        None => "not paid".to_string(),
    };
    format!("Your {}: {paid}", order.items.join(" and "))
}
```

第三个是命令行：

`src/main.rs`：

```rust
mod basket;
mod order;

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    let voucher = names.iter().any(|name| name == "voucher");
    names.retain(|name| name != "voucher");
    let (order, totals) = basket::check_out(&names, voucher);
    println!("{}", basket::line(&order));
    if totals.paid_by_voucher {
        println!("Trolley: paid by voucher, {}p left to pay", totals.left_to_pay);
    }
}
```

程序生成的东西，不进 git：

`.gitignore`：

```text
/target/
```

现在买点菜。有人送了您一张代金券，那就用上：

```console
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by card
Trolley: paid by voucher, 0p left to pay
```

把这两行再读一遍。代金券已把钱付清，您的银行卡却照扣不误。

**思考题 1**。程序编译得过，测试也通过。第一行来自类型 `Payment`，第二行来自类型 `TrolleyTotals`。两个类型，错的是哪一个？

<details><summary>答案</summary>

单看哪一个，都没有错：买菜的钱是用什么付的，两个都说得出来。错就错在有两个。两者各由一行代码填写，两行之间又全无约束，于是一个说成了 *card*（银行卡），另一个说成了 *voucher*（代金券）。就算把写错的那行改好，下次一改动，两者又可以各说各话。

</details>

这就是您的起点，把程序原样存进 git：

```console
$ git init --quiet
$ git add .
$ git commit --quiet -m "Pay for the shopping"
```

## 备齐 four-loops 所需

```console
$ four-loops init rust
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
created: AGENTS.md
created: CLAUDE.md
...
created: four-loops.toml
...
```

`init` 看出这个 crate 已有代码，所以只在旁边添了文件：三个源文件、`Cargo.toml` 和 `.gitignore`，都原样未动。新文件里，今天要紧的有四个：

- `four-loops.toml` 说明概念<sup>[📚](../lexicon.md#概念 "concept")</sup>都要放在 `src/` 之下；
- `AGENTS.md` 里有概念的词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>，每个智能体一启动就读。眼下一个概念也没有列；
- `CLAUDE.md` 把 Claude Code 引到那个词汇页；
- `.claude/settings.json` 允许智能体运行检查；只归您做的事，智能体要做，一概拒绝。

```console
$ git add .
$ git commit --quiet -m "Give the project four-loops"
$ four-loops check
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; nothing awaits the owner
```

第一行数的是论断（*claims*），即求解器设法推翻过的句子。下面您就要写一个。第二行说的是墙（*walls*），将来立在程序的各个想法之间，凡有导入从一个通往另一个，便拦下来。

**思考题 2**。程序仍旧自相矛盾，检查为什么还通过？

<details><summary>答案</summary>

检查是拿您说过的话来要求代码，您却什么都还没说。想法都没有文件夹，也就没有墙；句子都没有写成论断，也就没有什么可推翻。four-loops 不在代码里找矛盾：想法要靠读代码的人去找，那正是下一步。

</details>

## 找出想法

把三个文件再读一遍，逐个问一问：它替您做什么，而不是存着什么。

`basket.rs` 装着您正打算买的东西，并算出一共多少钱。这是一个想法，就随文件的名字，叫它 *Basket*（购物篮）。代码里还有别的叫法：`CartItemDto` 里叫 *cart*，`TrolleyTotals` 里叫 *trolley*。三个名字，从来没有人说过是一回事。

`order.rs` 记着买了什么，又是用什么付的钱。这是第二个想法，*Order*（订单）。用什么付的钱，写成一个 `Payment`。

再看看别处，是不是也在回答同一个问题：*这次买菜的钱，是用什么付的*？`basket.rs` 也有答案，写在自己的类型 `TrolleyTotals` 里：一个 `paid_by_voucher`，一个剩下要付的 `left_to_pay`。所以 `Payment` 和 `TrolleyTotals` 也是**一个想法，两个名字**：

```mermaid
flowchart LR
  question["买菜的钱<br/>是用什么付的？"]
  question --> payment["<b>Payment</b><br/>在 order.rs 里"]
  question --> totals["<b>TrolleyTotals</b><br/>在 basket.rs 里"]
  payment --> card["<i>银行卡</i>"]
  totals --> voucher["<i>代金券</i>"]
```

项目若真有些规模，这件事就该与智能体一起做：`init` 刚添上的技能 `/concept-design` 会先读代码，再把小案例一个一个拿来问您（[找出项目的概念](../how-to/find-a-projects-concepts.md)）。

## 说出它们的含义

现在给每个想法写一份*词条*<sup>[📚](../lexicon.md#词条 "entry")</sup>，即各自文件夹里的文件 `CONCEPT.md`。您是这个项目的负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>，所以由您来写，用自己的话。*Order* 的词条是这样：

`src/order/CONCEPT.md`：

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what paid for it: a voucher, or a card. An order is
paid once.

## State

- For each order: its items and, once it is paid, its payment.

## Actions

- place (items): an order for these items waits to be paid.
- pay (order, pence, voucher): the order is paid: by voucher where there is one, by card where there is none.

## Words to use

- order
- payment: what paid for an order

## Words to avoid

- total: say payment
- transaction: say payment

## What it is not

What somebody is still choosing.

## Done here and nowhere else

Deciding what paid for an order.
```

*运作原理*（Operational principle）用一个小故事，讲这个想法怎样派上用场。另有两行，说的正是您刚发现的事：*total* 要叫作 payment（付款）；一张订单是用什么付的钱，只由 *Order* 决定。

同一件事，*Basket* 的词条也从自己这边说了一遍，写在 *What it is not*（它不是什么）之下，并废去另外两个名字：

`src/basket/CONCEPT.md`：

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows each of them, and what they come to together.

## State

- The items in the basket, each with its price.

## Actions

- put (item): the basket holds this item too, at its price.

## Words to avoid

- cart: say basket
- trolley: say basket

## What it is not

A judgement of how the shopping is paid for: it says what the items come to, and no more.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
awaiting the owner: acceptance: Order was never accepted
...
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
note: wall: src/order.rs: the code of order is not in its folder yet: 0 of its imports will cross a wall once it is src/order/mod.rs
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

检查读了两份词条，没有发现格式上的毛病。两份都 *await the owner*（等候负责人）：未经您认可<sup>[📚](../lexicon.md#认可 "accept")</sup>，一概不算数，而您暂且还不打算认可。那两条附注说的是代码：代码还放在新文件夹的旁边，这不急。

## 试着推翻一句话

词条说：*An order is paid once.*（一张订单只付一次钱。）听起来没错。可是，倘若人人都照词条说的做，此外什么也不做，这句话还成立吗？这个问题可以交给求解器 Alloy。您先写明动作，再写明句子，Alloy 便去找这样的案例：动作都照办了，句子却不成立。这样写明的句子，叫作**论断**。

这个文件通常由智能体来写。今天请您亲手放到词条旁边，再从头读到尾：

`src/order/CONCEPT.als`：

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Order {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}

-- What is known at one moment: which orders were placed, and the payment of those that are paid.
sig State { placed: set Order, payment: Order -> lone Payment }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o
  post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed
  post.placed = pre.placed
  post.payment = pre.payment ++ o -> p
}
-- Either of them.
pred step[pre, post: State] {
  some o: Order | place[pre, post, o] or (some p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 2
```

- 每个 `sig` 是一类东西：订单；付款，共有两种；还有时刻，名为 `State`。任一时刻，每张订单至多有一笔付款，这就是 `lone` 的意思。
- 每个 `pred` 是词条里的一个动作，写明动作前后各是什么情形。要付钱（*pay*），订单必须已经下过。付过之后，下过的订单还是那些；订单若原有一笔付款，`++` 便用这一笔取而代之。
- `assert` 就是那个句子：不论走哪一步，先前已有付款的订单，之后仍是同一笔付款。
- 最后一行要 Alloy 在每类东西至多两个的所有案例里，找出一个推翻这句话的。

**思考题 3**。Alloy 找得到这样的案例吗？请看 `pay` 的第一行，说的是订单何时可以付钱；再看最后一行，说的是付过之后有何不同。

<details><summary>答案</summary>

找得到。订单要付钱，必须已经下过，此外别无要求。付过钱的订单也是下过的，所以可以再付一次，`++` 便用新的付款顶替了旧的。

</details>

```console
$ four-loops check
...
error: claim: src/order/CONCEPT.als:27: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$0
  State$0: placed Order$0; payment Order$0 -> Voucher$0
  State$1: placed Order$0; payment Order$0 -> Card$0
  Order$0, Card$0, Voucher$0
  four-loops question ask <id> --claim order.PaidOnce
claims: 8 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
failed: 1 error; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

句子被推翻了。请把这个案例当故事来读。`Order$0` 是某一张订单，`State$0` 和 `State$1` 是一前一后的两个时刻：

```mermaid
flowchart LR
  subgraph before["State$0，之前的时刻"]
    first["Order$0<br/>用<b>代金券</b>付款"]
  end
  subgraph after["State$1，之后的时刻"]
    second["Order$0<br/>用<b>银行卡</b>付款"]
  end
  first -->|"pay，<br/>第二次"| second
```

词条里没有哪一句禁止第二次付款：动作只说 *the order is paid*（这张订单付了钱），没有说已经付过的订单会怎样。（另外八项检验，是 four-loops [自行添上的](../reference/claims.md#各项检验)。）

**思考题 4**。Alloy 从没读过您的代码：这个漏洞，是在您的话里找到的。一模一样的事，出在 `basket.rs` 的哪里？

<details><summary>答案</summary>

出在 `check_out` 里。若有代金券，先用代金券为订单付了钱，接着往下走，到末了又用银行卡为同一张订单付了一次。您的卡照扣不误，就因为这第二个 `pay`。定义上有个窟窿，错误便从那里钻进了代码。

</details>

## 交由负责人定夺

第二次付款该如何处置？两种办法都讲得通，所以 Alloy 说不出，智能体也说不出。要定的是含义，所以写成一则*提问*，交给负责人：一个小案例，两种结局<sup>[📚](../lexicon.md#结局 "ending")</sup>，任选其一。

本该由智能体来写。这一回请您代笔，写完再换回身份：

`question.toml`：

```toml
case = """
You buy milk and eggs with a voucher that covers them. The checkout takes the voucher for the order. It goes on and,
at the end, charges your card for the same order. You ask what paid for your shopping."""

[[ending]]
happens = "The voucher did. Your card is refused, since the order is paid."
says = "An order is paid once, and what comes after is refused."

[[ending]]
happens = "Your card did. The last payment counts."
says = "An order may be paid again, and its last payment counts."

[recommendation]
ending = 1
because = "Whoever gives a voucher does not expect to pay as well."
```

取个名字，几个词便够，再用错误信息里给出的命令提出来：

```console
$ four-loops question ask voucher-then-card --claim order.PaidOnce < question.toml
asked, in .four-loops/questions/voucher-then-card.toml
The owner answers with `cd '.../groceries' && four-loops question answer voucher-then-card`
$ rm question.toml
```

这则提问从此存在项目里，您写的那个文件便用不着了。

现在您又是负责人了。下一条命令会停下来等您。请读案例，输入 `1`，再用几个字说明缘由；命令又问一次时，按回车，保留您的回答：

```console
$ four-loops question answer voucher-then-card
About Order, from claim PaidOnce, asked on ....

You buy milk and eggs with a voucher that covers them. The checkout takes the voucher for the order. It goes on and,
at the end, charges your card for the same order. You ask what paid for your shopping.

1. The voucher did. Your card is refused, since the order is paid.
   The entry would then say: "An order is paid once, and what comes after is refused."

2. Your card did. The last payment counts.
   The entry would then say: "An order may be paid again, and its last payment counts."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, nobody pays twice

Your answer is kept. The recommendation was 1: Whoever gives a voucher does not expect to pay as well.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
...
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  An order is paid once, and what comes after is refused.

`four-loops check` keeps a note until an entry holds it.
```

推荐意见等您选过之后才亮出来，好让您自己拿主意。这个案例，代码当初只是碰巧定了下来；如今是您定的，还说明了理由。

**思考题 5**。此刻若运行 `four-loops check`，那个论断会成立吗？

<details><summary>答案</summary>

不会，照旧要被推翻。您的回答只说了该写哪一句，并没有改动任何文字。词条里还是旧的句子，动作 *pay* 也仍旧照收付过钱的订单。

</details>

## 照回答去做

从论断被推翻，到含义定下来、人人照着做，您开口两次：一次选择，一次认可。

```mermaid
flowchart LR
  breaks["一个论断<br/>被推翻"] -->|"智能体<br/>来问"| question["一个提问：<br/>一个案例，<br/>两种结局"]
  question -->|"<b>您<br/>选择</b>"| text["词条及其<br/>论断的<br/>新文字"]
  text -->|"<b>您<br/>认可</b>"| meaning["每个智能体<br/>读到的<br/>含义"]
```

接下来写新的文字。换作智能体，词条本身碰不得，此时会在旁边的文件 `CONCEPT.proposed.md` 里提议。您却碰得，况且这一份您还没有认可，那就直接改。要改的有两句：一是运作原理的最后一句，如今就是您选的那句；一是动作 *pay*，如今说的是 *an order that waits*（一张等着付的订单）。

`src/order/CONCEPT.md`：

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what paid for it: a voucher, or a card. An order is
paid once, and what comes after is refused.

## State

- For each order: its items and, once it is paid, its payment.

## Actions

- place (items): an order for these items waits to be paid.
- pay (order, pence, voucher): an order that waits is paid: by voucher where there is one, by card where there is none.

## Words to use

- order
- payment: what paid for an order

## Words to avoid

- total: say payment
- transaction: say payment

## What it is not

What somebody is still choosing.

## Done here and nowhere else

Deciding what paid for an order.
```

论断随之而改。*pay* 的第一行添了 `and no pre.payment[o]`，意思是这张订单还没有付款；`assert` 段落上方的注释，则引用新的句子：

`src/order/CONCEPT.als`：

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Order {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}

-- What is known at one moment: which orders were placed, and the payment of those that are paid.
sig State { placed: set Order, payment: Order -> lone Payment }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o
  post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed
  post.payment = pre.payment ++ o -> p
}
-- Either of them.
pred step[pre, post: State] {
  some o: Order | place[pre, post, o] or (some p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once, and what comes after is refused."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 2
```

```console
$ four-loops check
...
claims: 9 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

先前漏掉的那个案例该当如何，定义如今说清楚了。Alloy 想绕过去，试过的案例里，一条路也没有找到。

**思考题 6**。九项检验，九项通过。*程序*现在只收您一次钱了吗？

<details><summary>答案</summary>

没有。您改了两份文字，代码一点没动：`basket.rs` 仍旧为同一张订单付两次钱。论断成立，说的是您的句子在小案例里彼此相符；至于程序，只字未提（[论断的价值](../why/what-a-claim-is-worth.md)）。把代码归到词语之下，是这一课的后半。

</details>

## 认可两份词条

到此为止都是草稿。现在把它定为这个项目的含义。命令把概念一个接一个全文显示，等您输入 `yes`。这只有您能输入：没有终端，命令便不肯运行；`init` 写下的设置，也拒绝智能体运行它（[为什么只有您能认可含义](../why/why-only-you-accept.md)）。

```console
$ four-loops accept

Basket, in src/basket/ (1 of 2)

It has no claims.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing. Ctrl-D stops here, and keeps what you accepted.
> yes
Accepted: Basket.

Order, in src/order/ (2 of 2)

As it stands, its claims hold: no case was found against them. They quote 1 of its sentences.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes, an order is paid once
Accepted: Order.

This line keeps it in git, without which no other worktree has it:

git -C '.../groceries' add -- '.four-loops/accepted/basket.toml' ...
```

末尾那一行，只提交您刚认可的东西，手头若还有别的活计，一概不碰。这里没有别的，所以平常的命令效果相同：

```console
$ git add .
$ git commit --quiet -m "Accept Basket and Order"
```

认可的同时，由词条生成的东西也写好了。看看每个智能体如今读到的词汇页：

```console
$ grep '^- \*\*' AGENTS.md
- **Basket** (`src/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket). Done only there: deciding what somebody is about to pay for.
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: total (say payment), transaction (say payment). Done only there: deciding what paid for an order.
```

如今若有人要智能体添上第三种付款方式，它动手之前就已得知：用什么付的钱，由订单来说，也只由订单来说。

## 搬动 Order 的代码

词语已经定夺，接下来搬代码，一次一个概念。从哪里开始，检查的附注已经说了：`order.rs` 的导入，一处也不会穿墙；`basket.rs` 的，有两处会。所以先搬 *Order*。在 Rust 里，`src/order.rs` 和 `src/order/mod.rs` 是同一个模块，别的都不必改：

```console
$ git mv src/order.rs src/order/mod.rs
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by card
Trolley: paid by voucher, 0p left to pay
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/basket.rs, src/main.rs
passed; nothing awaits the owner
$ git add .
$ git commit --quiet -m "Move the code of Order into its folder"
```

程序照旧能用，矛盾也照旧，只是两个想法之中，有一个已经就位。

## 搬动 Basket 的代码

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 1 file in no concept's folder: src/main.rs
failed: 1 error
```

这就是附注预告过的两处导入。一个概念的文件夹，不得导入另一个概念的：这就是*墙*。刚刚拦下的，恰是 *Basket* 替订单决定用什么付钱的那一行；而 *Order* 的词条说，这件事只在 *Order* 里做，别处一概不做。

**思考题 7**。要让这个错误闭嘴，最快的办法是在 `basket/` 里另写一个类型，说明用什么付的钱，什么也不导入。那样一来，检查会怎么说，您得到的又是什么？

<details><summary>答案</summary>

没有导入穿墙，检查便会通过。而您得到的，又是一个 `TrolleyTotals`：一个想法，两个名字，正好回到起点。所以那条消息以 *Do not copy the type*（不要复制类型）收尾。墙只看得见导入：防备第二个类型，靠的是智能体读到的词语。

</details>

所以 *Basket* 只管唯有它知道的事，即装着哪些商品、一共多少钱，不再过问付款。`TrolleyTotals` 没有了，`CartItemDto` 也随之而去。剩下的是一个购物篮，名字也就叫购物篮：

`src/basket/mod.rs`：

```rust
//! What somebody is about to buy.

/// The items that somebody is about to buy, each with its price in pence.
pub struct Basket(Vec<(String, u32)>);

impl Basket {
    /// A basket with everything that is named.
    pub fn of(names: &[String]) -> Basket {
        Basket(names.iter().map(|name| (name.clone(), price(name))).collect())
    }

    pub fn items(&self) -> Vec<String> {
        self.0.iter().map(|(name, _)| name.clone()).collect()
    }

    /// What the items come to together.
    pub fn pence(&self) -> u32 {
        self.0.iter().map(|(_, pence)| pence).sum()
    }

    /// The line that says what was in the basket, and what paid for it.
    pub fn line(&self, paid: &str) -> String {
        format!("Your {}: {paid}", self.items().join(" and "))
    }
}

fn price(name: &str) -> u32 {
    match name {
        "bread" => 140,
        "eggs" => 220,
        "milk" => 120,
        _ => panic!("the shop has no {name}"),
    }
}
```

*Order* 照词条行事。用什么付钱，由 `pay` 决定；付过钱的订单，一概拒绝。付款怎样写出来，也由 *Order* 来说。新添的测试，就是您对那则提问的回答：

`src/order/mod.rs`：

```rust
//! What somebody bought, and what paid for it.

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Payment {
    Card(u32),
    Voucher(u32),
}

impl fmt::Display for Payment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Payment::Card(pence) => write!(f, "{pence}p, by card"),
            Payment::Voucher(pence) => write!(f, "{pence}p, by voucher"),
        }
    }
}

pub struct Order {
    pub items: Vec<String>,
    pub payment: Option<Payment>,
}

impl Order {
    pub fn place(items: Vec<String>) -> Order {
        let payment = None;
        Order { items, payment }
    }

    /// Pays for the order: by voucher where there is one, by card where there is none.
    pub fn pay(&mut self, pence: u32, voucher: bool) {
        assert!(self.payment.is_none(), "an order is paid once: {}", self.items.join(", "));
        self.payment = Some(match voucher {
            true => Payment::Voucher(pence),
            false => Payment::Card(pence),
        });
    }
}

#[test]
fn an_order_says_what_paid_for_it() {
    let mut order = Order::place(vec!["milk".to_string()]);
    assert_eq!(order.payment, None);
    order.pay(120, true);
    assert_eq!(order.payment.unwrap().to_string(), "120p, by voucher");
}

#[test]
#[should_panic(expected = "an order is paid once")]
fn what_comes_after_a_payment_is_refused() {
    let mut order = Order::place(vec!["milk".to_string()]);
    order.pay(120, true);
    order.pay(120, false);
}
```

现在两者互不相识。有一句话把两者连起来，却不属于任何一方：*有人为购物篮付钱，就按篮里的东西下一张订单*。一个概念对另一个概念的这种反应，叫作*同步*<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，在 `src/syncs/` 里自成一个文件；可以导入每一个概念的，唯有这个文件夹：

`src/syncs/paying_for_it.rs`：

```rust
//! When somebody pays for their basket, an order is placed for what it holds.

use crate::basket::Basket;
use crate::order::Order;

pub fn pay_for(basket: &Basket, voucher: bool) -> Order {
    let mut order = Order::place(basket.items());
    order.pay(basket.pence(), voucher);
    order
}
```

第二个同步，把付款交给要显示的那一行：

`src/syncs/receipt.rs`：

```rust
//! The receipt shows the basket with what paid for its order.

use crate::basket::Basket;
use crate::order::Order;

pub fn receipt(basket: &Basket, order: &Order) -> String {
    let paid = order
        .payment
        .as_ref()
        .map_or("not paid".to_string(), |payment| payment.to_string());
    basket.line(&paid)
}
```

`src/syncs/mod.rs`：

```rust
//! What happens in one concept because of another, one file for each such reaction.

pub mod paying_for_it;
pub mod receipt;
```

命令行调用这两个，自己再没有什么要添的：

`src/main.rs`：

```rust
mod basket;
mod order;
mod syncs;

use basket::Basket;
use syncs::paying_for_it::pay_for;
use syncs::receipt::receipt;

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    let voucher = names.iter().any(|name| name == "voucher");
    names.retain(|name| name != "voucher");
    let basket = Basket::of(&names);
    let order = pay_for(&basket, voucher);
    println!("{}", receipt(&basket, &order));
}
```

再买一遍同样的东西：

```console
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by voucher
$ cargo test --quiet
...
test result: ok. 2 passed; 0 failed; ...
...
$ four-loops check
claims: 9 of 9 checks passed
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

只有一行，而且属实。不在任何概念文件夹里的那个文件是 `main.rs`，本来就不属于哪个概念。如今各样东西的位置如下：

```mermaid
flowchart TB
  main["src/main.rs"] --> syncs
  syncs["<b>src/syncs/</b><br/>paying_for_it.rs<br/>receipt.rs"]
  basket["<b>src/basket/</b><br/>某人正打算<br/>买的东西"]
  wall[["墙：<br/>两个方向<br/>都不许导入"]]
  order["<b>src/order/</b><br/>用什么<br/>付的钱"]
  syncs --> basket
  syncs ~~~ wall
  syncs --> order
```

每个箭头都是一处导入。下一种付款方式，比如礼品卡，就写在 `src/order/` 里，再没有第二处会让人忘了改。

```console
$ git add .
$ git commit --quiet -m "Let the order alone say what paid for it"
$ git log --format=%s
Let the order alone say what paid for it
Move the code of Order into its folder
Accept Basket and Order
Give the project four-loops
Pay for the shopping
```

## 学会了什么

- 问一问每个类型回答的是什么问题，找出顶着两个名字的同一个想法。
- 在词条里说出一个想法的含义，再把其中一句写成论断，让求解器设法推翻。
- 把推翻一句话的案例，当作一前一后两个时刻的故事来读，再决定该当如何。
- 说出论断成立有多大价值：它说的是您的话，不是您的代码。
- 把代码归到词语之下，一次一个想法，每走一步，程序都照常运行。

## 接下来去哪里

- 在自己的项目里，先坐下来谈一次：[找出项目的概念](../how-to/find-a-projects-concepts.md)。
- 然后[把已有代码归到概念之下](../how-to/bring-existing-code-under-its-concepts.md)，一次一个，花上几天都随您。
- 墙若拦下一处导入，看[修复穿墙的导入](../how-to/mend-an-import-that-crosses-a-wall.md)。
- 哪句话值得写成论断，看[提出论断](../how-to/state-a-claim.md)。
- 这一切为什么要走在代码前头，看[一个想法，一个名字](../why/one-idea-one-name.md)。

<!-- translates fd4c20e9e757542ec78a72a6e3c7b9435d5b0ff2 -->
