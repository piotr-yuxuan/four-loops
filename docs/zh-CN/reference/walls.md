# 概念之间的墙

每个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>有一个文件夹，彼此的文件夹互不导入。这条规则就是墙<sup>[📚](../lexicon.md#墙 "wall")</sup>，由 `four-loops check` 施行，管的是项目里 Rust（`.rs`）、Python（`.py`）和 Clojure（`.clj`、`.cljc`、`.cljs` 和 `.bb`）源文件的导入。

```mermaid
flowchart TB
  syncs["同步<br/>src/syncs/"]
  subgraph concepts["各个概念"]
    direction LR
    order["src/order/"] x--x|"绝不"| basket["src/basket/"]
  end
  shared["共享文件夹<br/>src/shared/"]
  syncs -->|"可以导入"| concepts
  syncs -->|"可以导入"| shared
  concepts -->|"可以导入"| shared
```

位于别处的代码，可以导入以上各处；以上各处也可以导入它，唯有 crate 或包的[根](#谁可以导入谁)所含的东西例外：三者之中，只有同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>可以导入。

| 想知道 | 阅读 |
|---|---|
| 文件位于其中哪一处 | [文件位于何处](#文件位于何处) |
| 导入允许与否，完整的规则 | [谁可以导入谁](#谁可以导入谁) |
| 哪些导入找得到，哪些找不到 | [读取什么](#读取什么) |
| `check` 的错误或附注是什么意思 | [穿墙错误的写法](#穿墙错误的写法)、[将会穿墙的导入](#将会穿墙的导入)、[文件夹旁边的代码](#文件夹旁边的代码)、[计数](#计数) |
| 服务器怎样施行墙 | [没有 four-loops 的服务器上的墙](#没有-four-loops-的服务器上的墙)、[脱节](#脱节) |

## 文件位于何处

[设置](settings.md)指定同步的文件夹和共享值的文件夹。若[两者都没有指定](settings.md#只有词语没有墙)，项目便没有墙，下文一概不适用。概念的文件夹，就是含有 `CONCEPT.md` 的文件夹。一个文件只位于一处，依次看下列各项，取最先符合的：

1. 文件上方最近的概念文件夹；
2. 同步的文件夹；
3. 共享文件夹；
4. 别处。

所以，`src/groceries/` 和 `src/groceries/basket/` 若都是概念的文件夹，`src/groceries/basket/page.rs` 便位于 *basket*（购物篮），两者之间的导入，不论哪个方向，都是穿墙。概念若仅为提议，周围便还没有墙，检查<sup>[📚](../lexicon.md#检查 "check")</sup>会[预告将来的墙](#将会穿墙的导入)。

在 Clojure 中，文件也算位于旁边那个同名的文件夹里：命名空间 `groceries.order` 只能从文件现在的位置加载，所以 `src/groceries/order.clj` 算位于 `src/groceries/order/`。什么也不必搬动。`syncs.clj` 和 `shared.clj` 也是如此。

一个概念只有一个文件夹。Clojure 概念的代码若分在 `src/clj/groceries/order/` 和 `src/cljs/groceries/order/` 两处，便只有含 `CONCEPT.md` 的那个文件夹在墙内。请把 `.clj`、`.cljc` 和 `.cljs` 并排放在同一个源文件夹之下。

## 谁可以导入谁

| 文件位于 | 另一个概念 | 同步 | 共享文件夹 | 别处 | 根所含的东西 |
|---|---|---|---|---|---|
| 概念的文件夹 | 穿墙 | 穿墙 | 可以 | 可以 | 穿墙 |
| 共享文件夹 | 穿墙 | 穿墙 | 可以 | 可以 | 穿墙 |
| 同步 | 可以 | 可以 | 可以 | 可以 | 可以 |
| 别处，例如 `main.rs` | 可以 | 可以 | 可以 | 可以 | 可以 |

**根**，指 crate 的 `lib.rs` 或 `main.rs`，或最上层包的 `__init__.py`。根自身所含的东西，自有的也好，转出的也好，都由 `crate::Payment` 或 `from groceries import Payment` 取得。其他一切都经由根进来，所以导入整个根也算在内：`use crate::*`、`use crate as root`、`extern crate self as root`、`import groceries`、`from groceries import *`。

Clojure 没有根，每个命名空间都以自己的全名取得：`src/groceries.clj` 和 `src/groceries/core.clj` 位于别处，与 `src/cli.rs` 一样。

测试代码与其他代码一视同仁。

## 读取什么

**Rust**：以 `crate`、`self` 或 `super` 开头的路径，不论在 `use` 的树里、在类型和表达式里，还是在宏的词法单元之间，`$crate` 也在内；以及 `extern crate self as <name>`。

- crate 的根，在文件上方最近一个含有 `lib.rs` 或 `main.rs` 的文件夹里。上方若没有这种文件夹，文件便不属于任何 crate，也就没有导入。
- 路径沿着文件逐级往下找，即 `name.rs` 或 `name/mod.rs`，名字有几级便找几级，通向最后找到的文件：`crate::order::session::Session` 通向 `src/order/session.rs`。路径若不通向任何文件，指的便是根所含的东西。
- 模块若连同主体写在文件里，例如 `mod tests { ... }`，对 `super` 而言便多算一级，在宏的词法单元之间也一样。
- `use` 的树所引入的每个名字，各算一个导入，行号取该名字开头的那一行。

**Python**：`import` 和 `from ... import`，不论写在哪里，相对导入和 `TYPE_CHECKING` 之下的导入也在内。

- 绝对导入，从文件上方最近一个不含 `__init__.py` 的 `src/` 找起；若没有，便从文件所属最上层包的上一级文件夹找起。第一个名字在那里找不到，便从项目的根找起，如 `from src.groceries.order import Payment`；仍找不到，便属于别的库，略去不计。
- 模块通向它的 `__init__.py`，没有则通向它的文件，再没有则通向它的文件夹；文件夹里若有 Python 源文件，或有编译为模块的 Rust 源文件，便可以没有 `__init__.py`。
- 写在 `import` 之后，或写在 `from` 与 `import` 之间的，是模块。模块若是 git 看不见的，例如自动生成的 `_version.py` 或编译出来的 `.so`，则以其路径所指为准。写在 `from groceries import` 之后的名字，若不是 git 看得见的模块，便是 `groceries` 所含的名字。

**Clojure**：凡通向项目某个命名空间的名字，不论写在文件的哪里。

- 命名空间凭顶层的 `ns` 查找，凡是 git 在项目中看得见的源文件都算，不论在哪个源文件夹里。`-` 与 `_` 视为同一个字符。若有几个文件声明同一个命名空间，则看路径开头与导入它的文件有几级文件夹相同，取级数最多的；级数若也相同，则取路径排在最前的。命名空间若没有文件声明，便属于别的库，略去不计。
- `ns` 中 `:require`、`:use`、`:require-macros` 和 `:use-macros` 所指名的，以及 `(require '...)` 和 `(use '...)` 所指名的，都是命名空间，用 `:as-alias` 时也一样。写在前缀之后的，如 `[groceries [order :as order] basket]`，每个名字各算一个导入。
- 写在其他任何地方的符号，带点的都算：未经 `require` 的 `groceries.order/pay`、`#'groceries.order/pay`、经 quote 引用的符号，或宏主体里的符号。斜线之前的是命名空间。
- 关键字若写出命名空间的全名，而全名带点，便算在内，如 `:groceries.order/paid`；映射 `#:groceries.order{...}` 和 `:keys` 里的名字也算。`::order/paid` 用的是别名，读取的是该别名的 `require`。
- 名字的最后一段若以大写字母开头，便是类，如 `groceries.order.Payment`、`groceries.order.Payment.` 或 `groceries.order.Payment/create`；`(:import (groceries.order Payment Order))` 或 `(import ...)` 所指名的，每一个也都是。git 若看得见路径以其名字结尾的 Java 源文件，类便通向那个文件；否则通向最后一段之前的命名空间。`$` 之后的部分略去。
- 读取器条件式的每个分支都读，如同分支就写在条件式的位置上。

写在 `(comment ...)` 里或 `#_` 之后的，不算导入。项目中若有名为 `comment` 或 `import` 的方法，则是代码，要读：`(comment [this text] ...)` 写在另一个形式之内，向量里又没有带点的名字，便视为方法。传给名为 `import` 的函数的参数，也同样要读。

**不读取**以下各项，不论哪种语言：

- 经另一个文件转出的名字：导入以首先通向之处为准；
- 程序运行时才导入的（`importlib`），或凭文本导入的（`include!`、`#[path = "..."]`）；
- 以已在作用域内的名字开头的路径，例如以子模块的名字开头的 `basket::Basket`；
- 在 Python 中，经由已导入的模块取得的属性，例如 `import groceries.basket` 之后的 `groceries.order.Payment`；
- 各自独立的 crate 和包：若每个概念自成一个 crate，墙无从得知；
- 在 Clojure 中，由命名空间转出的名字，`(def pay order/pay)`；凭路径加载的文件，`(load "order/session")`；由文本造出的名字，`(symbol "groceries.order" "pay")`；
- 在 Clojure 中，命名空间只有一个词的关键字或符号，`:order/paid` 或 `order/pay`：与别名或普通的键无从分辨；
- 在 Clojure 中，传给项目里名为 `comment` 的函数的参数；
- 在 Clojure 中，git 看不见的命名空间，例如自动生成的；以及 `gen-class` 另行命名、与其命名空间不同名的类；
- Java 源文件的导入、以字符串引入的 JavaScript 模块，以及 EDN 文件。

文件若无法解析，能读出多少便读多少。注释或字符串里的路径不算导入，`pub(in crate::order)` 也不算，它什么也没有导入。

## 穿墙错误的写法

从一处穿墙通向另一处的所有导入，合为一行，并说明这样的东西该放在哪里：

```text
src/basket/checkout.rs:3: `crate::order::Payment` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

从一处通向另一处的导入若有好几个，这一行先写数目，再逐一列出；在文件的同一行里出现两次的，只写一次。导入所在的文件和行若与前一个不同，便写在导入前面；文件若相同，则只写行，如 `:7`：

```text
src/basket/checkout.rs:3: 3 imports cross the wall between basket and order: `crate::order::Payment`, :7 `crate::order::Order`, src/basket/told.rs:2 `crate::order::Payment`.
```

东西该放在哪里，建议相同的各行排在一起，只由第一行写出：某行若没有写建议，例如上面这一行，便以上方最近一个写有建议的行为准。除此之外，各行按其第一个导入的次序排列。给出什么建议，视导入通向何处而定：

| 导入 | 东西该放在哪里 |
|---|---|
| 从一个概念通向另一个概念 | 反应，放在同步里；没有含义的名字或值，放在共享文件夹里；有含义的值，留在原处，由同步交过去 |
| 通向同步 | 参与反应的东西，放在同步里，由同步把概念所需的交给它 |
| 从共享文件夹通向概念 | 用得着概念含义的东西，放在该概念的文件夹里；若是反应，放在同步里 |
| 通向根所含的东西 | 根若只是转出，便放在东西本来所在之处，那里的墙同样有效；否则，放在其含义所属的概念里；没有含义的，放在共享文件夹里；若是反应，放在同步里 |

## 将会穿墙的导入

含有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md` 的文件夹，负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>一经认可<sup>[📚](../lexicon.md#认可 "accept")</sup>，便是概念的文件夹。导入若今天还不穿墙，到那时却会穿墙，便记一条附注，检查不因此失败。附注写明有待认可的是哪个概念；若两个都还没有认可，则写 `both`（两者）：

```text
src/refund/mod.rs:3: `crate::delivery::Deliveries` will cross the wall between refund and delivery once the owner accepts both. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

附注的其余部分与穿墙的错误相同：好几个导入也合为一行，各条附注的建议也只写一次。搬动代码，宜趁认可之前，否则一经认可，检查便会失败。

## 文件夹旁边的代码

只有 Rust 和 Python 才有这种情形：在 Clojure 中，这样的文件[本就位于文件夹里](#文件位于何处)。

在已有的项目里，概念的代码起初往往位于其文件夹旁边：`src/order.rs` 在 `src/order/` 旁边，后者含有 `CONCEPT.md`。这样的文件，在负责人把它搬进去之前，算作位于别处。它导入什么都不算穿墙，导入它也不算，只记一条附注：

```text
src/order.rs: the code of order is not in its folder yet: 3 of its imports will cross a wall once it is src/order/mod.rs
```

这个数目，是假定每个概念的代码都已在自己的文件夹里算出来的。在 Python 中，只要 `order/` 还没有 `__init__.py`，它旁边的 `order.py` 便是同样的情形：这时 Python 自己加载的是 `order.py`。`syncs.rs` 或 `shared.rs` 若在其文件夹旁边，也记同样的附注。

概念若仅为提议，其文件夹旁边的代码还不记附注。负责人认可之后才记，检查却不会失败，因为这样的代码仍然位于别处。

所以，不分文件夹的项目，可以逐个概念纳入墙内。

## 计数

```text
14 files and 31 imports read, 2 files in no concept's folder: src/cli.rs, src/main.rs
```

文件数，计的是 git 看得见的 Rust、Python 和 Clojure 源文件，位于设置所写的 `concepts`、`syncs` 和 `shared` 这几个文件夹之下，或[在其中某一个旁边](#文件夹旁边的代码)，例如 `src/syncs.rs`。导入数，只计通向项目之内的。最后一个数目，计的是位于别处的文件：既不在概念的文件夹里，也不在同步的文件夹或共享文件夹里。至多三个，便写出名字；若超过三个，便是代码还等着搬动，只写数目。

## 没有 four-loops 的服务器上的墙

`check` 自己就会施行墙。服务器上若没有 four-loops，Python 项目则另有办法：`four-loops page` 还把墙写成 import-linter 的契约，放在 `.four-loops/walls/import-linter.ini` 里。文件第一行写明该在项目的根运行的命令：`lint-imports .four-loops/walls/import-linter.ini`；包若位于 `src/` 里，前面还有 `PYTHONPATH=src`。

先要有概念，又有契约可写，才写出这个文件；有契约可写，指某个概念的文件夹或共享文件夹含有 `__init__.py`。其他情形什么也不写，已有的文件则保留。

import-linter 所见少于 `check`，应以 `check` 为准。它看不见没有 `__init__.py` 的文件夹，也看不见只能从项目的根找到的导入，如 `src.groceries.order`；一个概念的文件夹若位于另一个概念的文件夹之内，二者之间的契约，它不接受。概念的代码若仍在文件夹旁边，它也同样不禁止谁导入。

## 脱节

`four-loops check` 拿这个文件与 `four-loops page` 会写出的内容相比，若有不同，便记一条附注，检查不因此失败。`four-loops page` 会重写这个文件，每次认可也会重写，但遇到链接便不写入，附注会指出是哪个链接。重写之前，服务器仍按从前的墙来判断；某个包若已改名，则以失败告终，而对 four-loops 只字不提。

<!-- translates ef876bc851312c081accdbe72263290f9e270fa2 -->
