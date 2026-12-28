# 一個已有的 Rust 專案

學完這一課，您能在一個已有的程式裡，找出一個頂著兩個名字的想法；能用寥寥幾行說出它的含義，讓求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>在您的話裡找漏洞，再把程式碼搬到這個想法如今安身的地方。拿來練手的程式不大，它能用，只是已經開始自相矛盾。

four-loops 為程式的每個想法保存一段短文，程式代理人動筆之前先讀它。使用的方式有[三種](../../../README.zh-TW.md#選擇您的方式)，後一種總包含前一種：

- **詞語**：只有短文。[您的第一個詞](your-first-word.md)教的是這一種，也是較短的一課。
- **詞語與牆**<sup>[📚](../lexicon.md#牆 "wall")</sup>：每個想法還有自己的資料夾，凡是從一個通往另一個的匯入，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>都會找出來。[一個新的 Python 專案](a-new-project-in-python.md)教的是這一種。
- **詞語、牆與論斷**<sup>[📚](../lexicon.md#論斷 "claim")</sup>：另有一個求解器，設法推翻短文裡的某些句子。**本課教的就是這一種**。

大約四十分鐘。您需要 Rust、git 和 `four-loops`，連同它的 Java 和 Alloy（[安裝 four-loops](../how-to/install-four-loops.md)）。您得懂一點 Rust；Alloy 則一竅不通也無妨。

全課的路線如下：

```mermaid
flowchart LR
  see["看一個程式<br/>自相矛盾"] --> say["說出它的<br/>兩個想法<br/>是什麼"]
  say --> solve["讓求解器找出<br/>遺漏的案例"]
  solve --> decide["對它作出決定，<br/>並認可短文"]
  decide --> move["把程式碼搬到<br/>短文之下"]
```

凡 `$` 之後的命令，請逐條輸入。輸出列在命令下面，其中 `...` 代表略去的內容，或因機器而異之處。凡列出檔案之處，請把全文存到它上方所寫的路徑。途中有七道思考題：請先自己作答，再打開答案，因為下一步就建立在它上面。

## 這個程式

它名叫 `groceries`，替您付買菜的錢。在同名的空資料夾裡開始：

```console
$ mkdir groceries
$ cd groceries
```

一個 crate 得有清單檔案：

`Cargo.toml`：

```toml
[package]
name = "groceries"
version = "0.1.0"
edition = "2024"
```

程式碼有三個檔案。第一個知道訂單是什麼，又是用什麼付的錢：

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

第二個把買的東西加起來，送到收銀台。若有抵用券，全部由它來付：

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

第三個是命令列：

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

程式產生的東西，不進 git：

`.gitignore`：

```text
/target/
```

現在買點菜。有人送了您一張抵用券，那就用上：

```console
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by card
Trolley: paid by voucher, 0p left to pay
```

把這兩行再讀一遍。有了抵用券，已經沒有什麼要付的了，您的信用卡卻照刷不誤。

**思考題 1**。程式編譯得過，測試也通過。第一行來自型別 `Payment`，第二行來自型別 `TrolleyTotals`。兩個型別，錯的是哪一個？

<details><summary>答案</summary>

單看哪一個，都沒有錯：它們各自都說得出，買菜的錢是用什麼付的。錯在有兩個。兩者各由一行程式碼填寫，沒有什麼把這兩行拴在一起，於是一個說成了 *card*（信用卡），另一個說成了 *voucher*（抵用券）。就算您把寫錯的那行改好，下一次改動，兩者又可以各說各話。

</details>

把程式原樣存進 git，因為這就是您的起點：

```console
$ git init --quiet
$ git add .
$ git commit --quiet -m "Pay for the shopping"
```

## 給它 four-loops 所需的東西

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

`init` 看出這個 crate 既有程式碼，所以只在旁邊添了檔案：您的三個原始檔、您的 `Cargo.toml` 和您的 `.gitignore`，都是您離開時的樣子。新檔案裡，今天要緊的有四個：

- `four-loops.toml` 說明您的概念<sup>[📚](../lexicon.md#概念 "concept")</sup>要住在 `src/` 之下；
- `AGENTS.md` 裡有概念的詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>，每個代理人一啟動就讀它。眼下它一個概念也沒有列；
- `CLAUDE.md` 把 Claude Code 引到那個詞彙頁；
- `.claude/settings.json` 允許代理人執行檢查，並拒絕它去做只歸您做的事。

```console
$ git add .
$ git commit --quiet -m "Give the project four-loops"
$ four-loops check
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; nothing awaits the owner
```

第一行數的是論斷（*claims*），即求解器設法推翻過的句子。下面您就要寫一個。第二行說的是牆（*walls*），它們將立在程式的各個想法之間，攔下從一個到另一個的匯入。

**思考題 2**。程式仍舊自相矛盾。檢查為什麼通過？

<details><summary>答案</summary>

它拿您說過的話來要求程式碼，而您還什麼都沒說。沒有哪個想法有資料夾，所以沒有牆；沒有哪句話寫成論斷，所以沒有什麼可推翻。four-loops 不在程式碼裡找矛盾：找出想法，要靠讀程式碼的人，那正是下一步。

</details>

## 找出想法

把三個檔案再讀一遍，對每一個都問它為您做什麼，而不是它存著什麼。

`basket.rs` 裡是您正打算買的東西，並說出一共多少錢。這是一個想法。就跟著檔案，叫它 *Basket*（購物籃）。它的程式碼還說 *cart*，在 `CartItemDto` 裡；又說 *trolley*，在 `TrolleyTotals` 裡：三個名字，誰也沒有說過它們是一回事。

`order.rs` 記著某人買了什麼，又是用什麼付的錢。這是第二個想法，*Order*（訂單）。付錢所用的，是一個 `Payment`。

現在到別處去找同一個問題：*這次買菜的錢，是用什麼付的*？`basket.rs` 也回答了它，用的是自己的型別 `TrolleyTotals`，裡面有 `paid_by_voucher`，還有剩下要付的 `left_to_pay`。所以 `Payment` 和 `TrolleyTotals` 也是**一個想法，兩個名字**：

```mermaid
flowchart LR
  question["買菜的錢<br/>是用什麼付的？"]
  question --> payment["<b>Payment</b><br/>在 order.rs 裡"]
  question --> totals["<b>TrolleyTotals</b><br/>在 basket.rs 裡"]
  payment --> card["<i>信用卡</i>"]
  totals --> voucher["<i>抵用券</i>"]
```

專案若有真實的規模，這件事該與代理人一起做：`init` 剛添上的技能 `/concept-design` 會讀程式碼，再把小案例一個一個拿來問您（[找出專案的概念](../how-to/find-a-projects-concepts.md)）。

## 說出它們的含義

每個想法現在都有了自己的*詞條*<sup>[📚](../lexicon.md#詞條 "entry")</sup>，即各自資料夾裡的一個檔案 `CONCEPT.md`。您是這個專案的負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>，所以由您來寫，用您自己的話。這是 *Order* 的：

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

*運作原理*（Operational principle）是一個小故事，講這個想法如何盡其職。另有兩行，說的正是您剛發現的事：*total* 要叫作 payment（付款）；一張訂單是用什麼付的錢，只由 *Order* 決定。

*Basket* 的詞條在 *What it is not*（它不是什麼）之下，從自己這一邊說了同樣的事，並廢去另外兩個名字：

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

檢查讀了兩份詞條，沒有發現格式上的毛病。它們 *await the owner*（等候負責人）：在您認可<sup>[📚](../lexicon.md#認可 "accept")</sup>之前一概不算數，而您暫且還不打算認可。那兩則附註說的是程式碼，它還在新資料夾的旁邊。這可以等等。

## 試著推翻一句話

詞條說：*An order is paid once.*（一張訂單只付一次錢。）聽起來不錯。可是，倘若人人都照詞條說的做，此外什麼也不做，它還成立嗎？這個問題可以交給求解器 Alloy。您先寫明動作，再寫明句子，Alloy 便去找一個案例：動作都照辦了，句子卻是假的。這樣寫明的句子，叫作**論斷**。

這個檔案通常由代理人來寫。今天請您自己把它放到詞條旁邊，再從頭讀到尾：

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

- 每個 `sig` 是一類東西：訂單；付款，共有兩種；還有時刻，名為 `State`。在一個時刻，每張訂單至多有一筆付款，這就是 `lone` 的意思。
- 每個 `pred` 是詞條裡的一個動作，講的是動作之前什麼為真，之後什麼為真。要為一張訂單付錢（*pay*），它必須已經下單。之後，下過的訂單還是那些，而 `++` 用這筆付款取代訂單原有的那筆，如果原來有的話。
- `assert` 就是那個句子：不論走哪一步，先前已有付款的訂單，之後仍是同一筆付款。
- 最後一行要求找出一個推翻它的案例，在每類東西至多兩個的所有案例之中找。

**思考題 3**。Alloy 會找到一個案例嗎？請看 `pay` 的第一行，它說的是訂單何時可以付錢；再看最後一行，它說的是付過之後有何不同。

<details><summary>答案</summary>

會。一張訂單要付錢，必須已經下單，此外別無要求。付過錢的訂單也是下過單的，所以可以再付一次，`++` 便用新的付款頂替了舊的。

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

句子被推翻了。請把這個案例當故事來讀。`Order$0` 是某一張訂單，`State$0` 和 `State$1` 是一前一後的兩個時刻：

```mermaid
flowchart LR
  subgraph before["State$0，之前的時刻"]
    first["Order$0<br/>用<b>抵用券</b>付款"]
  end
  subgraph after["State$1，之後的時刻"]
    second["Order$0<br/><b>刷卡</b>付款"]
  end
  first -->|"pay，<br/>第二次"| second
```

詞條裡沒有哪一句禁止第二次付款：動作只說 *the order is paid*（這張訂單付了錢），沒有說一張已經付過的訂單會怎樣。（另外八項檢驗，出自 four-loops [自己所做的那些](../reference/claims.md#各項檢驗)。）

**思考題 4**。Alloy 從沒讀過您的程式碼：這個漏洞，是它在您的話裡找到的。一模一樣的故事，在 `basket.rs` 的哪裡上演？

<details><summary>答案</summary>

在 `check_out` 裡。有抵用券時，它為訂單付了錢，接著往下走，到末了又刷卡為同一張訂單付了一次。您的卡被刷，就是因為這第二個 `pay`。錯誤是從定義的窟窿裡鑽進程式碼的。

</details>

## 交由負責人定奪

第二次付款該如何處置？Alloy 說不出，代理人也說不出，因為兩種辦法都講得通。這是關於含義的決定，所以作為一個*提問*交給負責人：一個小案例，兩種結局<sup>[📚](../lexicon.md#結局 "ending")</sup>，任選其一。

本該由代理人來寫。請您代它寫一回，然後換把椅子坐：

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

給它起個幾個詞的名字，用錯誤訊息裡給出的命令提出來：

```console
$ four-loops question ask voucher-then-card --claim order.PaidOnce < question.toml
asked, in .four-loops/questions/voucher-then-card.toml
The owner answers with `cd '.../groceries' && four-loops question answer voucher-then-card`
$ rm question.toml
```

這個提問從此存在專案裡，所以您寫的那個檔案已經完成使命。

現在您又是負責人了。下一道命令會停下來等您。請讀案例，輸入 `1` 和幾個字說明緣由；它再問一次時，按 Enter 保留您的回答：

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

推薦意見等您選過之後才亮出來，好讓選擇是您自己的。這個案例，程式碼當初只是碰巧定了下來；如今由您作了決定，還附上了理由。

**思考題 5**。此刻若執行 `four-loops check`，那個論斷會成立嗎？

<details><summary>答案</summary>

不會，它會像先前一樣被推翻。您的回答說的是該寫哪一句，並沒有改動任何文字。詞條裡還是舊的句子，它的動作 *pay* 也仍舊照收付過錢的訂單。

</details>

## 照回答去做

從一個論斷被推翻，到一個人人據以工作的含義，您開口兩次：一次選擇，一次認可。

```mermaid
flowchart LR
  breaks["一個論斷<br/>被推翻"] -->|"代理人<br/>來問"| question["一個提問：<br/>一個案例，<br/>兩種結局"]
  question -->|"<b>您<br/>選擇</b>"| text["詞條及其<br/>論斷的<br/>新文字"]
  text -->|"<b>您<br/>認可</b>"| meaning["每個代理人<br/>讀到的<br/>含義"]
```

接下來是新的文字。換作代理人，此時會在詞條旁邊的檔案 `CONCEPT.proposed.md` 裡提議，因為詞條本身它碰不得。您碰得，況且這一份您還沒有認可，那就直接改。有兩句不同：一是運作原理的最後一句，如今就是您選的那句；一是動作 *pay*，如今說的是 *an order that waits*（一張等著付的訂單）。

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

論斷隨之而改。*pay* 的第一行添了 `and no pre.payment[o]`，意思是這張訂單還沒有付款；`assert` 段落上方的註解，則引用新的句子：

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

先前缺的那個案例該當如何，定義如今說明白了。Alloy 想找條路繞過去，在它試過的案例裡，一條也沒有找到。

**思考題 6**。九項檢驗，九項通過。*程式*現在只向您收一次錢了嗎？

<details><summary>答案</summary>

沒有。您改了兩份文字，程式碼一點沒改：`basket.rs` 仍舊為它的訂單付兩次錢。一個成立的論斷，說的是您的句子在小案例裡彼此相符；至於程式，它隻字未提（[論斷的價值](../why/what-a-claim-is-worth.md)）。讓程式碼歸到詞語之下，是這一課的後半。

</details>

## 認可兩份詞條

到此為止都是草稿。現在讓它成為這個專案的含義。命令把概念一個接一個地全文顯示，並等候您的 `yes`。只有您能給：沒有終端機，命令便不肯執行；`init` 寫下的設定，也拒絕代理人使用它（[為什麼只有您能認可含義](../why/why-only-you-accept.md)）。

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

末尾那一行，提交的是您剛認可的東西，您手頭若還有別的活計，一概不碰。這裡沒有別的，所以平常的命令效果相同：

```console
$ git add .
$ git commit --quiet -m "Accept Basket and Order"
```

認可的同時，由詞條產生的東西也寫好了。看看每個代理人如今讀到的詞彙頁：

```console
$ grep '^- \*\*' AGENTS.md
- **Basket** (`src/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket). Done only there: deciding what somebody is about to pay for.
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: total (say payment), transaction (say payment). Done only there: deciding what paid for an order.
```

若有人請代理人添上第三種付款方式，它動手之前就已得知：用什麼付的錢，由訂單來說，別的誰也不說。

## 搬動 Order 的程式碼

詞語已經定奪。接下來是程式碼，一次一個概念。檢查的附註已經說了從哪裡開始：`order.rs` 的匯入，一處也不會穿牆；`basket.rs` 的，有兩處會。所以 *Order* 先走。在 Rust 裡，`src/order.rs` 和 `src/order/mod.rs` 是同一個模組，別的都不必改：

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

程式照舊能用，矛盾也照舊，只是兩個想法之中，有一個已經就位。

## 搬動 Basket 的程式碼

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 1 file in no concept's folder: src/main.rs
failed: 1 error
```

這就是附註預告過的兩處匯入。任何概念的資料夾都不得匯入另一個的：這就是*牆*。它剛剛攔下的，正是 *Basket* 藉以決定一張訂單用什麼付錢的那一行，而 *Order* 的詞條說，這件事只在那裡做，別處一概不做。

**思考題 7**。要讓這個錯誤閉嘴，最快的辦法是給 `basket/` 一個自己的型別來說明用什麼付的錢，什麼也不匯入。那時檢查會怎麼說，您得到的又是什麼？

<details><summary>答案</summary>

它會通過，因為沒有匯入穿牆。而您得到的，又是一個 `TrolleyTotals`：一個想法，兩個名字，正好回到起點。所以那則訊息以 *Do not copy the type*（不要複製型別）收尾。牆只看得見匯入：防備第二個型別，靠的是代理人讀到的詞語。

</details>

所以 *Basket* 只留下它獨自知道的事，即它裝著哪些商品、一共多少錢，不再談付款。`TrolleyTotals` 沒有了，`CartItemDto` 也隨之而去。剩下的是一個購物籃，名字也就叫購物籃：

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

*Order* 照它的詞條行事。`pay` 決定用什麼付錢，付過錢的訂單，它拒絕再收。付款怎樣寫出來，也由 *Order* 來說。新添的測試，就是您對那個提問的回答：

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

現在兩者互不相識。把它們連起來的，是一句不屬於任何一方的話：*有人為自己的購物籃付錢時，就依籃裡的東西下一張訂單*。一個概念對另一個概念作出的這種反應，叫作*同步*<sup>[📚](../lexicon.md#同步 "synchronization")</sup>。它在 `src/syncs/` 裡有自己的檔案，唯有這個資料夾可以匯入每一個概念：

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

第二個同步，把付款交給要顯示的那一行：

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

命令列呼叫這兩個，自己再沒有什麼要添的：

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

再買一遍同樣的東西：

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

只有一行，而且是真的。那個不在任何概念資料夾裡的檔案是 `main.rs`，它本來就不屬於哪一個。如今各樣東西的位置如下：

```mermaid
flowchart TB
  main["src/main.rs"] --> syncs
  syncs["<b>src/syncs/</b><br/>paying_for_it.rs<br/>receipt.rs"]
  basket["<b>src/basket/</b><br/>某人正打算<br/>買的東西"]
  wall[["牆：<br/>兩個方向<br/>都不許匯入"]]
  order["<b>src/order/</b><br/>用什麼<br/>付的錢"]
  syncs --> basket
  syncs ~~~ wall
  syncs --> order
```

每個箭頭都是一處匯入。下一種付款方式，比如禮物卡，就寫在 `src/order/` 裡，再也沒有第二處可供遺忘。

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

## 您現在會做的事

- 對每個型別問一句它回答的是什麼問題，從而找出頂著兩個名字的同一個想法。
- 在詞條裡說出一個想法的含義，並把其中一句寫明，讓求解器可以設法推翻它。
- 把推翻一句話的案例，當作兩個時刻的故事來讀，並決定該當如何。
- 說出一個成立的論斷價值幾何：它說的是您的話，不是您的程式碼。
- 把程式碼歸到詞語之下，一次一個想法，而程式每一步都照常執行。

## 接下來去哪裡

- 在您自己的專案裡，先坐下來談一次：[找出專案的概念](../how-to/find-a-projects-concepts.md)。
- 然後[把既有程式碼歸到概念之下](../how-to/bring-existing-code-under-its-concepts.md)，一次一個，花上幾天都隨您。
- 牆攔下一處匯入時，看[修復穿牆的匯入](../how-to/mend-an-import-that-crosses-a-wall.md)。
- 哪句話值得一個論斷，看[提出論斷](../how-to/state-a-claim.md)。
- 這一切為什麼要在程式碼之前，看[一個想法，一個名字](../why/one-idea-one-name.md)。

<!-- translates fd4c20e9e757542ec78a72a6e3c7b9435d5b0ff2 -->
