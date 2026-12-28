# 概念之间的墙

每个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>有一个文件夹，任何概念的文件夹都不导入另一个概念的文件夹。墙<sup>[📚](../lexicon.md#墙 "wall")</sup>就是这条规则，由 `four-loops check` 施行于项目的 Rust（`.rs`）、Python（`.py`）和 Clojure（`.clj`、`.cljc`、`.cljs` 和 `.bb`）源文件的导入。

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

位于别处的，可以导入以上所有各处；以上各处也可以导入它，只有 crate 或包的[根](#谁可以导入谁)所含的东西例外：以上三者之中，只有同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>可以导入它。

| 想知道 | 阅读 |
|---|---|
| 一个文件位于其中哪一处 | [文件位于何处](#文件位于何处) |
| 一个导入是否允许，完整的规则 | [谁可以导入谁](#谁可以导入谁) |
| 哪些导入找得到，哪些找不到 | [读取什么](#读取什么) |
| `check` 的一条错误或附注说的是什么 | [穿墙的错误说什么](#穿墙的错误说什么)、[将会穿墙的导入](#将会穿墙的导入)、[文件夹旁边的代码](#文件夹旁边的代码)、[计数](#计数) |
| 服务器怎样施行墙 | [没有 four-loops 的服务器上的墙](#没有-four-loops-的服务器上的墙)、[脱节](#脱节) |

## 文件位于何处

[设置](settings.md)指定同步的文件夹和共享值的文件夹。[两者都没有指定](settings.md#只有词语没有墙)时，项目没有墙，以下各节都不适用于它。概念的文件夹，就是含有 `CONCEPT.md` 的文件夹。一个文件只位于一处，即以下各项中最先符合的一项：

1. 它上方最近的概念的文件夹；
2. 同步的文件夹；
3. 共享文件夹；
4. 别处。

所以，`src/groceries/` 和 `src/groceries/basket/` 若都是概念的文件夹，`src/groceries/basket/page.rs` 便位于 *basket*（购物篮），两者之间的导入，不论哪个方向，都是穿墙。仅为提议的概念，周围还没有墙，检查<sup>[📚](../lexicon.md#检查 "check")</sup>会[告知将来的墙](#将会穿墙的导入)。

在 Clojure 中，文件也算位于它旁边那个同名的文件夹里：`src/groceries/order.clj` 位于 `src/groceries/order/`，因为命名空间 `groceries.order` 只能从那里加载。什么也不必搬动。`syncs.clj` 和 `shared.clj` 也是如此。

一个概念只有一个文件夹。Clojure 的概念，代码若分在 `src/clj/groceries/order/` 和 `src/cljs/groceries/order/` 两处，墙内便只有含 `CONCEPT.md` 的那个文件夹里的东西。请把 `.clj`、`.cljc` 和 `.cljs` 并排放在同一个源文件夹之下。

## 谁可以导入谁

| 文件位于 | 另一个概念 | 同步 | 共享文件夹 | 别处 | 根所含的东西 |
|---|---|---|---|---|---|
| 概念的文件夹 | 穿墙 | 穿墙 | 可以 | 可以 | 穿墙 |
| 共享文件夹 | 穿墙 | 穿墙 | 可以 | 可以 | 穿墙 |
| 同步 | 可以 | 可以 | 可以 | 可以 | 可以 |
| 别处，例如 `main.rs` | 可以 | 可以 | 可以 | 可以 | 可以 |

**根**，是 crate 的 `lib.rs` 或 `main.rs`，或最上层的包的 `__init__.py`。它自身所含的东西，不论是自有的还是转出的，都由 `crate::Payment` 或 `from groceries import Payment` 取得。整个根也算在内，因为其他一切都经由它进来：`use crate::*`、`use crate as root`、`extern crate self as root`、`import groceries`、`from groceries import *`。

在 Clojure 中没有什么是根，因为每个命名空间都以自己的全名取得：`src/groceries.clj` 和 `src/groceries/core.clj` 位于别处，与 `src/cli.rs` 一样。

测试代码与其他代码一视同仁。

## 读取什么

**Rust**：以 `crate`、`self` 或 `super` 开头的路径，不论在 `use` 的树里、在类型和表达式里，还是在宏的词法单元之间，`$crate` 也在内；以及 `extern crate self as <name>`。

- crate 的根，在文件上方最近的、含有 `lib.rs` 或 `main.rs` 的文件夹里。上方没有这种文件夹的文件不属于任何 crate，也就没有导入。
- 路径沿着文件往下走，即 `name.rs` 或 `name/mod.rs`，名字有多深便走多深。它通向最后找到的文件：`crate::order::session::Session` 通向 `src/order/session.rs`。不通向任何文件的路径，指的是根所含的东西。
- 连同主体一起写在文件里的模块，例如 `mod tests { ... }`，对 `super` 而言多算一级，在宏的词法单元之间也一样。
- `use` 的树所引入的每个名字，各算一个导入，其行就是该名字开始的那一行。

**Python**：`import` 和 `from ... import`，不论写在哪里，相对导入和 `TYPE_CHECKING` 之下的导入也在内。

- 绝对导入，从文件上方最近的、不含 `__init__.py` 的 `src/` 找起；没有这样的文件夹，便从文件所属的最上层的包的上一级文件夹找起。第一个名字在那里找不到的，从项目的根找起，如 `from src.groceries.order import Payment`；第一个名字在那里也找不到的，属于别的库，略去不计。
- 模块通向它的 `__init__.py`，没有则通向它的文件，再没有则通向它的文件夹，文件夹若含有 Python 源文件，或含有编译为模块的 Rust 源文件，可以不含 `__init__.py`。
- 写在 `import` 之后，或写在 `from` 与 `import` 之间的，是模块。git 看不见的模块，例如自动生成的 `_version.py` 或编译出来的 `.so`，就位于其路径所说之处。写在 `from groceries import` 之后的名字，若不是 git 看得见的模块，便是 `groceries` 所含的名字。

**Clojure**：凡通向项目某个命名空间的名字，不论写在文件的哪里。

- 命名空间凭源文件的 `ns` 找到，即 git 在项目中看得见的源文件里位于顶层的 `ns`，不论文件在哪个源文件夹里。`-` 与 `_` 视为同一个字符。若有几个文件声明同一个命名空间，以路径开头与导入它的文件相同的文件夹最多的那个为准，再相同则取路径排在最前的。没有文件声明的命名空间，属于别的库，略去不计。
- `ns` 中 `:require`、`:use`、`:require-macros` 和 `:use-macros` 所指名的，以及 `(require '...)` 和 `(use '...)` 所指名的，都是命名空间，用 `:as-alias` 时也一样。写在前缀之后的，如 `[groceries [order :as order] basket]`，每个名字各算一个导入。
- 在其他任何地方，含有点的符号都算：没有 `require` 的 `groceries.order/pay`、`#'groceries.order/pay`、被引用的符号，或宏的主体里的符号。斜线之前的是命名空间。
- 以含有点的命名空间全名写成的关键字算在内，如 `:groceries.order/paid`；映射 `#:groceries.order{...}` 和 `:keys` 里的名字也算。`::order/paid` 是用别名写的，读取的是该别名的 `require`。
- 类，是最后一段以大写字母开头的名字，如 `groceries.order.Payment`、`groceries.order.Payment.` 或 `groceries.order.Payment/create`，以及 `(:import (groceries.order Payment Order))` 或 `(import ...)` 所指名的每一个。git 若看得见路径以其名字结尾的 Java 源文件，类便通向那个文件；否则通向最后一段之前的命名空间。`$` 之后的部分略去。
- 读取器条件式的每个分支都读，如同分支就写在条件式的位置上。

写在 `(comment ...)` 里或 `#_` 之后的，不算导入。项目中名为 `comment` 或 `import` 的方法是代码，要读：写在另一个形式之内的 `(comment [this text] ...)` 视为方法，只要向量里没有含点的名字。名为 `import` 的函数所得的参数，也同样要读。

**不读取**以下各项，不论哪种语言：

- 由另一个文件转出的名字：导入通向何处，以它首先通向的地方为准；
- 程序运行时才作的导入（`importlib`），或凭文本所作的导入（`include!`、`#[path = "..."]`）；
- 以已在作用域内的名字开头的路径，例如以子模块的名字开头的 `basket::Basket`；
- 在 Python 中，经由已导入的模块取得的属性，例如 `import groceries.basket` 之后的 `groceries.order.Payment`；
- 各自独立的 crate 和包：每个概念自成一个 crate 的做法，墙并不知道；
- 在 Clojure 中，由命名空间转出的名字，`(def pay order/pay)`；凭路径加载的文件，`(load "order/session")`；由文本造出的名字，`(symbol "groceries.order" "pay")`；
- 在 Clojure 中，命名空间只有一个词的关键字或符号，`:order/paid` 或 `order/pay`：无从分辨它与别名或普通的键；
- 在 Clojure 中，项目里名为 `comment` 的函数所得的参数；
- 在 Clojure 中，git 看不见的命名空间，例如自动生成的；以及 `gen-class` 另行命名、与其命名空间不同名的类；
- Java 源文件的导入、以字符串引入的 JavaScript 模块，以及 EDN 文件。

无法解析的文件，能读出多少便读多少。注释或字符串里的路径不算导入，`pub(in crate::order)` 也不算，它什么也没有导入。

## 穿墙的错误说什么

从一处穿墙通向另一处的所有导入，合为一行，并说明这样的东西该放在哪里：

```text
src/basket/checkout.rs:3: `crate::order::Payment` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

从一处通向另一处的导入若有好几个，这一行先给出数目，再逐一写出；在文件的同一行里出现两次的，只写一次。一个导入的文件和行若与前一个不同，便写在它前面；文件相同时，只写行，如 `:7`：

```text
src/basket/checkout.rs:3: 3 imports cross the wall between basket and order: `crate::order::Payment`, :7 `crate::order::Order`, src/basket/told.rs:2 `crate::order::Payment`.
```

关于东西该放在哪里，建议相同的各行排在一起，由其中第一行写出建议：没有写出建议的一行，例如上面这一行，以它上方最近的、写有建议的那一行为准。除此之外，各行按其第一个导入的次序排列。给出什么建议，取决于导入通向何处：

| 导入 | 东西该放在哪里 |
|---|---|
| 从一个概念通向另一个概念 | 反应，放在同步里；没有含义的名字或值，放在共享文件夹里；有含义的值，留在原处，由同步交过去 |
| 通向同步 | 参与反应的东西，放在同步里，由同步把概念所需的交给它 |
| 从共享文件夹通向概念 | 需要概念的含义的东西，放在该概念的文件夹里；若是反应，放在同步里 |
| 通向根所含的东西 | 根若只是把它转出，便放在它本来所在之处，在那里墙同样有效；否则，放在它的含义所属的概念里；没有含义的，放在共享文件夹里；若是反应，放在同步里 |

## 将会穿墙的导入

含有 `CONCEPT.proposed.md` 而没有 `CONCEPT.md` 的文件夹，负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>一经认可<sup>[📚](../lexicon.md#认可 "accept")</sup>，便是概念的文件夹。今天还不穿墙、到那时将会穿墙的导入，得到一条附注，不使检查失败。附注写出有待认可的概念；两个都还没有认可时，则写 `both`（两者）：

```text
src/refund/mod.rs:3: `crate::delivery::Deliveries` will cross the wall between refund and delivery once the owner accepts both. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

附注的其余部分与穿墙的错误相同，好几个导入也合为一行，建议在各条附注中也像在各条错误中那样只写一次。这正是在认可之前搬动代码的时机，否则认可会使检查失败。

## 文件夹旁边的代码

只有 Rust 和 Python 才有这种情形：在 Clojure 中，这样的文件[本就位于文件夹里](#文件位于何处)。

在已有的项目里，概念的代码起初往往位于其文件夹旁边：`src/order.rs` 在 `src/order/` 旁边，后者含有 `CONCEPT.md`。这样的文件算作位于别处，直到负责人把它搬进去。它导入什么都不是穿墙，通向它的导入也不是，它只得到一条附注：

```text
src/order.rs: the code of order is not in its folder yet: 3 of its imports will cross a wall once it is src/order/mod.rs
```

计算这个数目时，假定每个概念的代码都已经在自己的文件夹里。在 Python 中，`order/` 旁边的 `order.py` 也是同样的情形，只要 `order/` 还没有 `__init__.py`：这时 Python 自己加载的是 `order.py`。文件夹旁边的 `syncs.rs` 或 `shared.rs`，得到同样的附注。

仅为提议的概念，其文件夹旁边的代码还得不到附注。负责人的认可会带来附注，却不使任何检查失败，因为这样的代码仍然位于别处。

于是，一个不分文件夹的项目，可以一次一个概念地纳入墙内。

## 计数

```text
14 files and 31 imports read, 2 files in no concept's folder: src/cli.rs, src/main.rs
```

所计的文件，是 git 看得见的 Rust、Python 和 Clojure 源文件，位于设置所写的文件夹 `concepts`、`syncs` 和 `shared` 之下，或[在其中某一个旁边](#文件夹旁边的代码)，例如 `src/syncs.rs`。所计的导入，是通向项目之内的导入。最后一个数目，是位于别处的文件的数目：既不在概念的文件夹里，也不在同步的文件夹或共享文件夹里。至多写出其中三个的名字；若超过三个，便是代码还等着搬动，只给出数目。

## 没有 four-loops 的服务器上的墙

`check` 自己就会施行墙。为了没有 four-loops 的服务器，`four-loops page` 在 Python 项目里还把墙写成 import-linter 的契约，放在 `.four-loops/walls/import-linter.ini` 里。其第一行给出从项目的根运行的命令：`lint-imports .four-loops/walls/import-linter.ini`；包若位于 `src/` 里，前面还有 `PYTHONPATH=src`。

有了概念，而且文件里会有契约时，才写出这个文件；会有契约，是指某个概念的文件夹或共享文件夹含有 `__init__.py`。其他情形什么也不写，已有的文件则保留。

import-linter 所见少于 `check`，后者才是裁判。它看不见没有 `__init__.py` 的文件夹，也看不见只能从项目的根找到的导入，如 `src.groceries.order`；一个概念的文件夹若位于另一个概念的文件夹之内，二者之间的契约，它不接受。代码仍在文件夹旁边的概念，在那里也不禁止任何人导入。

## 脱节

`four-loops check` 把这个文件与 `four-loops page` 会写出的内容相比，不同便是一条附注，不使检查失败。`four-loops page` 会重写这个文件，每次认可也会重写，但都不经由链接写入，这时附注会指出那个链接。在重写之前，服务器仍按从前的墙来判断；某个包若改了名字，则会失败，而对 four-loops 只字不提。

<!-- translates ef876bc851312c081accdbe72263290f9e270fa2 -->
