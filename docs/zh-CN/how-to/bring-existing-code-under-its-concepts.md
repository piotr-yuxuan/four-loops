# 把已有代码归到概念之下，一次一个

照此做完，每个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的代码都在自己的文件夹里、自己的墙<sup>[📚](../lexicon.md#墙 "wall")</sup>后，而且一路做来，每次提交之后程序都照常运转。项目若是先有代码、后有概念，便用得着本篇。

动手之前，先要办好两件事：

- **词条<sup>[📚](../lexicon.md#词条 "entry")</sup>已经写好，您也认可<sup>[📚](../lexicon.md#认可 "accept")</sup>了**：[找出项目的概念](find-a-projects-concepts.md)。
- **概念的文件夹，放在项目自己的规矩容许之处**。若在您的项目里，想法归一个文件夹，用例归一个，文件或数据库又归一个，请从[在分层的项目里](in-a-project-cut-into-layers.md)开始。

示例是一个 Rust 小 crate，名叫 `groceries`，三个文件平铺着，从中找出了两个概念：*Basket*（购物篮）装着正打算买的东西，*Order*（订单）定下买了什么、用什么付的款。词条放在各自的文件夹里，代码仍在旁边：

```text
src/main.rs
src/basket.rs
src/basket/CONCEPT.md
src/order.rs
src/order/CONCEPT.md
```

停在这个状态，也很稳妥。Rust 照旧读取 `src/order.rs`；墙后尚无代码，也就没有什么穿墙。Python 的次序相同，差别见[末尾的一节](#在-python-里)。Clojure 则什么也不必搬，[墙当即生效](#在-clojure-里)。

一次搬一个文件，想停就停：

```mermaid
flowchart TD
  N["检查为每个待搬的文件给出附注"] --> S["取数字最小的文件"]
  S --> H{"多少个导入将会穿墙？"}
  H -->|"没有"| M["搬动它"]
  H -->|"一两个"| B["搬动它，并在同一次提交里修复"]
  H -->|"更多"| F["先修复，再搬动"]
  M --> C["检查、测试、提交"]
  B --> C
  F --> C
  C -->|"还有文件待搬"| S
```

## 选第一个概念

运行检查<sup>[📚](../lexicon.md#检查 "check")</sup>。每个待搬的文件，它都给出一条附注，写明搬动时须修复多少个导入：

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
note: wall: src/order.rs: the code of order is not in its folder yet: 0 of its imports will cross a wall once it is src/order/mod.rs
...
passed; nothing awaits the owner
```

从数字最小的开始：这里是 *Order*。

- **一个文件若装着好几个想法，须先拆开**，每个想法一个文件，文件名与概念的文件夹相同。
- **不属于任何概念的代码留在原处**，例如 `main.rs`。

<details><summary>什么都还没搬，检查就失败了</summary>

文件夹里可能早已放着模块的一部分，例如 `src/order.rs` 旁边的 `src/order/parts.rs`。词条一到，这一部分便在 *Order* 的墙后了。其中若有导入通向别的概念的文件夹，或通向 `main.rs` 里的东西，检查便会失败：请先修复。

</details>

## 搬动它

用 git 搬动文件，历史才会跟着走；编译时，测试也要带上：

```console
$ git mv src/order.rs src/order/mod.rs
$ cargo check --all-targets
```

`crate::order` 仍通向那里，所以导入它的地方，一处也不必改。文件里以文本写出的路径则须改，例如 `include_str!("../tests/a.sql")`，那是从文件所在的文件夹算起的。别的文件也可能这样提到本文件，多半是在测试里。

接着检查：

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
...
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/basket.rs, src/main.rs
passed; nothing awaits the owner
```

`src/basket.rs` 仍然导入 *Order*，这还算不得错误：它不在任何概念的文件夹里。运行测试，然后提交：

```console
$ git add -A src
$ git commit -m "Move the code of Order into its folder"
```

今天可以停在这里，停一个月也行。*Order* 已在墙后，其余照旧运转。

## 搬下一个，并修复穿墙之处

搬动数字次小的文件，然后检查：

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

正是附注预告过的那两个。*Basket* 自行为订单付了款，又自行写出付款的字样。两件事都该归同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>：[修复穿墙的导入](mend-an-import-that-crosses-a-wall.md)讲的恰是这两处。修复之后，目录成了这样：

```text
src/main.rs
src/basket/CONCEPT.md
src/basket/mod.rs
src/order/CONCEPT.md
src/order/mod.rs
src/syncs/mod.rs
src/syncs/paying_for_it.rs
src/syncs/receipt.rs
```

```console
$ four-loops check
...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

如何提交，看穿墙的数目：

- **只有一两处，就把搬动和修复放进同一次提交**，这样每次提交都通得过检查。
- **若更多，用 git 把文件放回去，趁它还在文件夹旁边，先行修复**，修复单独提交。最后再搬，那次提交不改别的。其间不会有什么失败，附注里的数字则逐次减小。文件的历史也因此保全：搬动过的文件，须有一半左右内容不变，git 才跟得上。

接着到搬完的文件夹里，把通向别的概念的 `crate::` 逐个找出来。那个数字只计文件导入了什么，不计谁导入了它：已经搬好的概念，可能导入另一个尚在文件夹旁边的概念；那一个不搬，检查对此便一言不发。

## 怎样算是完成

有关文件夹的附注一条不剩，`walls:` 那一行的最后一个数字也只计不属于任何概念的文件（此处是 `main.rs`），便算完成。若那个数字居高不下，看看都是哪些文件：其中也许有一个想法[还没有词条](add-a-concept.md)。

## 在 Python 里

把文件移入文件夹，改名 `__init__.py`，再让 four-loops 重写墙的配置。`src/groceries/order.py` 原先就等在 `src/groceries/order/` 旁边：

```console
$ git mv src/groceries/order.py src/groceries/order/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

- **配置与搬动一同提交**：`git add -A src .four-loops`。`four-loops page` 会在[服务器可读的那个文件](run-the-check-in-ci.md#没有-four-loops-时在-ci-中检查墙)里，把新文件夹置于墙后。
- **文件里的相对导入，各添一个点**，因为文件如今深了一层：`from .config import LIMIT` 改为 `from ..config import LIMIT`，`from . import config` 改为 `from .. import config`。绝对导入照旧，例如 `from groceries.config import LIMIT`；凡是导入 `groceries.order` 的，也都照旧。
- **搬动之前，`src/groceries/order/` 里不要放 `__init__.py`**：否则 Python 会加载那个文件夹，而不加载 `order.py`。

## 在 Clojure 里

命名空间 `groceries.order` 从别处都加载不了，所以 `src/groceries/order.clj` 本就算在 `src/groceries/order/` 里。您一认可 *Order* 的词条，墙便对它生效，也没有附注报出还剩多少待搬。所以这里要先修复导入，再行认可；认可之后，什么也不必搬。

- **先把词条都提议出来，一份也别急着认可**。您认可之后会有哪些导入穿墙，检查逐一附注，却不会因此失败。
- **一次认可一个概念**，且要先把[它与先前认可的各概念之间的导入修复](mend-an-import-that-crosses-a-wall.md)。
- **文件若在别处，才须搬动**，例如 `src/groceries/util/orders.clj`：搬进 `src/groceries/order/`，它的 `ns` 和指名它的每个 `require` 也一并改过。

## 另见

- [概念之间的墙](../reference/walls.md#文件夹旁边的代码)：代码在文件夹旁边，算在哪里。
- [在分层的项目里](in-a-project-cut-into-layers.md)：同样的搬动，在一层之内。

<!-- translates 7c8dbb4cfd24678a1500e3ea29a5fb1e135dcd5b -->
