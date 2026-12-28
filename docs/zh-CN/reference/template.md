# 模板

`four-loops init rust`、`four-loops init python` 和 `four-loops init clojure` 把 four-loops 所需的一切给予当前文件夹，它从此成为项目的根。项目可以是新的，也可以已有多年的代码。

`init` 不替换任何东西。缺少的文件，它便创建；有四个文件，它知道怎样补全，便补全；其他文件一律保持原样。它可以再次运行：第二次运行，什么也不改变；four-loops 更新之后再运行，则给出所缺的（[更新项目](../how-to/update-what-init-gave.md)）。它写出的文本是 four-loops 自己的，适用 EUPL v1.2。

## 新项目，或已有代码的项目

一个项目若没有 `four-loops.toml`，git 在其中也看不见任何 Rust、Python 或 Clojure 源文件，看不见 `Cargo.toml`、`pyproject.toml`、`setup.py`、`deps.edn`、`bb.edn` 和 `shadow-cljs.edn` 这些清单文件中的任何一个，便是新项目。只含有 README、许可证或 `.git` 的文件夹，是新的。

- 新项目得到的，是一个能构建、测试也通过的项目，内有一个示例概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Order*（订单）。它若在 cargo 的工作区之下，要等[工作区列入它](#它打印什么)之后才能构建。
- 已有代码的项目，既得不到示例，也得不到构建示例的文件：它的词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>上若有 *Order*，会误导那里的每一个智能体。改由技能 `concept-design` 找出它自己的概念。

## 文件

路径从项目的根算起。`<concepts>` 是[设置](settings.md)中同名的那个文件夹。

| 文件 | 给予 | 若已存在 |
|---|---|---|
| `four-loops.toml` | 每个项目 | 保留，并读取：以下各项使用其中的 `concepts` |
| `.claude/settings.json` | 每个项目 | [补全](#claudesettingsjson) |
| `.claude/skills/concept-design/`、`.claude/skills/cold-reader/`、`.claude/skills/open-questions/`、`.claude/skills/reader-of-meaning/` | 每个项目 | 其中每个文件都保留 |
| `.claude/agents/careful-reader.md`、`.claude/agents/cold-reader.md`、`.claude/agents/question-reader.md` | 每个项目 | 每个都保留 |
| `AGENTS.md` | 每个项目，内有[词汇页](page.md)；新建的，词汇页上方还有几行 | 补全：词汇页写在原处，原先没有的，写在末尾；在新项目里，词汇页之前还有几行，指明 *Order* 是示例，并说明每次提交之前要运行什么 |
| `CLAUDE.md` | 每个项目：`@AGENTS.md` 这一行；设置若为词汇页指定了[另一个文件](page.md#在另一个文件里)，则不给，而给出那个文件，以代替 `AGENTS.md` | 补全：在末尾加上那一行，除非已有 |
| `<concepts>/<concept>/CLAUDE.md`，以及 Python 项目的 `.four-loops/walls/` | 与 [`four-loops page`](commands.md#page) 所写的一样 | 与 `four-loops page` 的做法一样 |
| `docs/index.md`，以及 `docs/tutorials/`、`docs/how-to/`、`docs/reference/` 和 `docs/explanation/` 中各一个 `index.md` | 没有 `docs/` 文件夹的项目 | 整个文件夹保留 |
| `<concepts>/order/CONCEPT.md`、`<concepts>/order/CONCEPT.als` | 新项目 | 保留 |
| `Makefile`、`.gitignore` | 新项目 | 保留 |
| `Cargo.toml`、`src/lib.rs`、`src/order/mod.rs`、`src/syncs/mod.rs`、`src/shared/mod.rs`、`tests/order.rs` | 新的 Rust 项目 | 保留 |
| `pyproject.toml`、`src/<package>/__init__.py`，其下 `order/`、`syncs/` 和 `shared/` 的 `__init__.py`，`tests/test_order.py` | 新的 Python 项目 | 保留 |
| `deps.edn`、`src/<package>/order/core.clj`、`test/<package>/order_test.clj`、`test/<package>/tests.clj` | 新的 Clojure 项目 | 保留 |

即使后来的 four-loops 带来不同的技能，已有的技能也保留：要得到某个技能的新文本，请先删去它，再运行一次 `init`。

在 Clojure 中，`make test` 运行 `clojure -M:test`：`test/` 之下，凡名字以 `_test` 结尾的 `.clj` 或 `.cljc` 文件，`tests.clj` 逐一加载，再运行其中找到的全部测试。所用的是您机器上的 `clojure`，`deps.edn` 不写 Clojure 的版本。`init` 什么也不下载；您的机器若还没有 Clojure 本身，`clojure` 命令会在首次运行时下载。

### 名字

新项目的名字，就是其文件夹的名字，改为小写，其中每一串 ASCII 字母和数字以外的字符，变成一个 `-`，在包的名字里则变成一个 `_`。名字若会以数字开头，前面加上 `project`：`2026 Groceries` 得到 `project-2026-groceries` 和 `project_2026_groceries`。不含任何这类字母或数字的名字，变成 `project`。

在 Clojure 中，文件夹的名字用 `_`，命名空间的名字用 `-`：`src/project_2026_groceries/order/core.clj` 里是 `project-2026-groceries.order.core`。

语言留给自己用的名字，前面也加上 `project`，否则新项目便无法构建，或会遮住语言的一部分，使项目自己的代码看不见它：

- 在 Rust 中，是关键字，或 `alloc`、`core`、`proc_macro`、`std` 和 `test` 之一：文件夹 `test` 得到 `project-test`；
- 在 Python 中，是关键字，或 Python 3.14 标准库的模块：文件夹 `calendar` 得到 `project-calendar`，包则为 `project_calendar`；
- 在 Clojure 中，是 `clojure`、`cljs` 和 `java` 之一：文件夹 `java` 得到 `project-java`。

### four-loops.toml

| 项目 | `concepts` |
|---|---|
| Rust | `src`；已有代码的项目若没有这个文件夹，`init` 会说明要设置哪三个路径 |
| Python，新项目 | `src/<package>` |
| Python，`src/` 里有一个包 | 那个包，例如 `src/groceries` |
| Python，那里没有包，或有好几个 | `src`，`init` 并说明要设置哪三个路径 |
| Clojure，新项目 | `src/<package>` |
| Clojure，`src/` 里只有一个文件夹有代码 | 那个文件夹；它若只含一个文件夹，此外除与该文件夹同名的源文件外别无源文件，便取里面那个，依此类推：`src/groceries`，或 `src/com/groceries` |
| Clojure，那里没有这样的文件夹，或有好几个 | `src`，`init` 并说明要设置哪三个路径 |

`syncs` 和 `shared` 是 `concepts` 中同名的文件夹。

### .claude/settings.json

| 键 | 内容 |
|---|---|
| `permissions.allow` | 智能体无须询问便可运行、且不决定任何事的命令：`four-loops check`、`page`、`ask`、`keep`，以及 `question ask`、`show` 和 `answer` |
| `permissions.deny` | 只有负责人才做的事：`Edit(**/<concepts>/*/CONCEPT.md)`、`Edit(**/<concepts>/*/CONCEPT.als)`、`Edit(**/.four-loops/**)`、`Bash(four-loops accept*)`、`Bash(four-loops decline*)`、`Bash(four-loops journal mark*)` |
| `hooks.PreToolUse` | [钩子](hook.md)，即 `four-loops hook claude`，用于 `Edit`、`Write`、`Bash`、`StructuredOutput` 和 `SubagentHandback`；另有单独一项，用于 `AskUserQuestion` |
| `hooks.PostToolUse` | 同一条命令，用于 `Edit` 和 `Write`；另有单独一项，用于 `AskUserQuestion` |
| `hooks.SubagentStart` | 同一条命令，用于 `Explore` 和 `Plan` |
| `hooks.Stop`、`hooks.SubagentStop` | 同一条命令，没有匹配器 |

每条规则的代价，或它省去的麻烦：

- **允许的命令**，要等负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>向 Claude Code 表明信任该文件夹之后，才生效。
  - 若没有 `question ask`，Claude Code 会向负责人显示那条命令，其中就有推荐，而推荐本该在回答之后才看到。
  - 若没有 `keep`，智能体[在一轮结束时](advice.md#一轮结束时)给出的每个理由，都得由负责人批准。
- **拒绝规则以 `**/` 开头**，因此也涵盖位于项目之内的工作树。
- **针对词条<sup>[📚](../lexicon.md#词条 "entry")</sup>及其论断<sup>[📚](../lexicon.md#论断 "claim")</sup>的规则，写的是 `concepts` 之下的一级文件夹**，而不是任意深度。位于更深处的词条，只有[钩子](hook.md#与拒绝规则并行)守护。规则若适用于任意深度，便会拒绝 `cp src/order/CONCEPT.md src/order/CONCEPT.proposed.md`，而智能体正是这样着手写提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>的：Claude Code 还会核对 `src/order/CONCEPT.proposed.md/CONCEPT.md` 是否可以写入，以防目标是一个文件夹。
- **仍有旧规则的项目**，即在文件之前写着 `/**/` 的，会一直保留旧规则，直到有人删去。

已有的文件，这样补全：

- **原有的一切都保留**，各键次序不变，所缺的加在其后。
- **规则的文本已有**，这条规则就算已有。
- **钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>的一项算是已有**，条件是：在其事件之下，运行 `four-loops hook claude` 的各项，匹配器合起来写出了这一项的每个工具；或者其中有一项适用于一切工具，即没有匹配器，或匹配器为 `*` 或 `.*`。否则便添加一项，已有的都不改动。`AskUserQuestion` 单独成一项，好让在有它之前就已设置的项目只得到这一项，而不会得到与已有各项重叠的一项。
- **文件重新写出**时，缩进为两个空格；什么也不缺的文件，根本不写。

## 示例

*Order* 是一个完整的概念，供人阅读和抄用，等负责人认可<sup>[📚](../lexicon.md#认可 "accept")</sup>了自己的一个概念之后便删去：一份词条，四个论断，它的代码，以及代码的测试。论断都通过，而负责人还没有认可它，因此第一次运行 `four-loops check` 时，它说：

```console
$ four-loops check
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in 209 ms
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/lib.rs
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`make check` 运行项目的测试，即 `cargo test` 或 Python 的 `unittest`；装有 four-loops 的地方，随后再运行 `four-loops check`。没有装的地方，例如 CI，它会说明这一点，并且通过。`AGENTS.md` 叫智能体每次提交之前都运行它；在原本就有 `Makefile` 的项目里，其中可能没有这个目标，它便改为写出测试和 `four-loops check`。

## 它打印什么

每个文件一行，按路径排序：

```text
created: four-loops.toml
completed: AGENTS.md
left as it is: .claude/skills/cold-reader/SKILL.md
```

然后是以下各项，有话可说时才打印：

- git 忽略的文件，各附上忽略它的那条规则：没有哪个工作树或克隆会有它们；
- 暂存文件用的一行，供负责人提交：凡是上述清单中的文件，git 还没有照现状保存的，都在其列，从前某次 `init` 所创建的也算；仓库里若没有别的东西等着加入，git 又不忽略这些文件中的任何一个，这一行便是 `git add -A`，否则便是逐一写出这些文件的 `git add`，git 忽略的除外；没有仓库时，它以 `git init &&` 开头；
- 第一次运行时，项目若已有代码，或其 `Makefile` 保持了原样，便是该加进项目自己的检查<sup>[📚](../lexicon.md#检查 "check")</sup>里的一行：

  ```bash
  if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
  ```

- 新的 Rust 项目若在 cargo 的工作区之下，便是该加进那个工作区的 `members` 的路径，除非其 `members` 或 `exclude` 已经涵盖它：工作区若对其下的某个 crate 一无所知，cargo 就不构建那个 crate。`init` 不改动自己文件夹之外的任何文件；
- 在已有代码的项目里，第一次运行时，是 `init` 所选的文件夹，因为项目自己的规则可能要求用别的，[分层的项目](../how-to/in-a-project-cut-into-layers.md)便是如此：

  ```text
  Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
  ```

- 若看不出代码在哪个文件夹里，则代之以 `four-loops.toml` 中要设置的三个路径，以这类项目可能有的文件夹为例：在 Rust 中是 `src/groceries`，若 `src/` 里什么也没有，则是 `crates/groceries/src`；在 Python 中是 `groceries`；在 Clojure 中总是 `src/groceries`；
- 第一次运行时，是下一步：开始一个新的 Claude Code 会话，因为已在运行的会话还没有钩子；以及技能 `concept-design`；
- 文件夹若不是其 git 仓库的根，便说明该从哪里开始：`Claude Code reads .claude/settings.json only in a session that starts in <folder>`（只有在该文件夹里开始的会话，Claude Code 才读取这份设置）。在别的会话里，[什么也不会拒绝](hook.md#与拒绝规则并行)。

## 它不做什么

`init` 做完它能做的一切，然后在标准错误上写出没能做到的，并以状态 1 退出：

- **绝不经由链接写入**，也不替换链接，因为链接所指的内容可能也供别的项目使用。本身是链接的文件或文件夹保持原样，若缺了什么，便指出来。有两种情形什么也不需要：`CLAUDE.md` 指向 `AGENTS.md`；`AGENTS.md` 指向项目内的另一个文件，词汇页便写在那个文件里；
- `.claude/settings.json` 若不是 JSON，或其中该是列表的不是列表，则保持原样；
- 新项目要么整个给出，要么完全不给。只给新项目的文件，若有一个无法创建，例如已有一个文件名为 `tests` 时的 `tests/order.rs`，`init` 便删去它刚刚创建的每个文件，也不补全任何文件：若留下一半，下次运行便会把这个项目当作已有代码的；
- 有词条无法解读，或词汇页的标记<sup>[📚](../lexicon.md#标记 "marker")</sup>不成一对，或 `concepts` 所写的不是文件夹时，不写词汇页。

`four-loops.toml` 若存在而无法解读，`init` 什么也不写，并[以状态 2 退出](commands.md#退出状态)。

<!-- translates 764972bad09754ab066b09be76e6148732026a78 -->
