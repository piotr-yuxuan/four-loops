# 模板

`four-loops init rust`、`four-loops init python` 和 `four-loops init clojure` 为当前文件夹备齐 four-loops 所需的一切，这个文件夹从此便是项目的根。项目可以是新的，也可以已有多年的代码。

`init` 什么也不替换：缺少的文件，便创建；有四个文件，它知道怎样补全，便补全；其余文件一律保持原样。`init` 可以再次运行：第二次运行，什么也不改；four-loops 更新之后再运行，则补上所缺的（[更新项目](../how-to/update-what-init-gave.md)）。所写的文本是 four-loops 自己的，适用 EUPL v1.2。

## 新项目，或已有代码的项目

项目里若没有 `four-loops.toml`，git 在其中既看不见 Rust、Python 或 Clojure 的源文件，也看不见 `Cargo.toml`、`pyproject.toml`、`setup.py`、`deps.edn`、`bb.edn` 或 `shadow-cljs.edn` 这些清单文件，便是新项目。文件夹里只有 README、许可证或 `.git` 的，也算新项目。

- 新项目得到一整套能构建、测试也通过的文件，内有一个示例概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Order*（订单）。项目若在 cargo 的工作区之下，则要[工作区把它列入](#打印什么)之后才能构建。
- 已有代码的项目，不给示例，也不给构建示例的文件：词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>上若有 *Order*，会误导那里的每一个智能体。项目自己的概念，改由技能 `concept-design` 来找。

## 文件

路径从项目的根算起。`<concepts>` 是[设置](settings.md)中同名的那个文件夹。

| 文件 | 给谁 | 若已存在 |
|---|---|---|
| `four-loops.toml` | 每个项目 | 保留，并读取：以下各项使用其中的 `concepts` |
| `.claude/settings.json` | 每个项目 | [补全](#claudesettingsjson) |
| `.claude/skills/concept-design/`、`.claude/skills/cold-reader/`、`.claude/skills/open-questions/`、`.claude/skills/reader-of-meaning/` | 每个项目 | 其中每个文件都保留 |
| `.claude/agents/careful-reader.md`、`.claude/agents/cold-reader.md`、`.claude/agents/question-reader.md` | 每个项目 | 每个都保留 |
| `AGENTS.md` | 每个项目，内有[词汇页](page.md)；新建的，词汇页上方还有几行 | 补全：词汇页写在原处，原先没有的，写在末尾；在新项目里，词汇页之前还有几行，指明 *Order* 是示例，并说明每次提交之前要运行什么 |
| `CLAUDE.md` | 每个项目：`@AGENTS.md` 这一行；设置若为词汇页指定了[另一个文件](page.md#在另一个文件里)，则不给，`AGENTS.md` 也由那个文件代替 | 补全：还没有那一行的，加在末尾 |
| `<concepts>/<concept>/CLAUDE.md`，以及 Python 项目的 `.four-loops/walls/` | 与 [`four-loops page`](commands.md#page) 所写的一样 | 与 `four-loops page` 的做法一样 |
| `docs/index.md`，以及 `docs/tutorials/`、`docs/how-to/`、`docs/reference/` 和 `docs/explanation/` 中各一个 `index.md` | 没有 `docs/` 文件夹的项目 | 整个文件夹保留 |
| `<concepts>/order/CONCEPT.md`、`<concepts>/order/CONCEPT.als` | 新项目 | 保留 |
| `Makefile`、`.gitignore` | 新项目 | 保留 |
| `Cargo.toml`、`src/lib.rs`、`src/order/mod.rs`、`src/syncs/mod.rs`、`src/shared/mod.rs`、`tests/order.rs` | 新的 Rust 项目 | 保留 |
| `pyproject.toml`、`src/<package>/__init__.py`，其下 `order/`、`syncs/` 和 `shared/` 的 `__init__.py`，`tests/test_order.py` | 新的 Python 项目 | 保留 |
| `deps.edn`、`src/<package>/order/core.clj`、`test/<package>/order_test.clj`、`test/<package>/tests.clj` | 新的 Clojure 项目 | 保留 |

日后的 four-loops 即使带来别的技能，已有的也都保留：要换成新文本，请先删去那个技能，再运行一次 `init`。

在 Clojure 中，`make test` 运行 `clojure -M:test`：`test/` 之下，凡名字以 `_test` 结尾的 `.clj` 或 `.cljc` 文件，`tests.clj` 逐一加载，再运行其中找到的全部测试。所用的是您机器上的 `clojure`，`deps.edn` 不写 Clojure 的版本。`init` 什么也不下载；您的机器若还没有 Clojure 本身，`clojure` 命令会在首次运行时下载。

### 名字

新项目的名字取自文件夹的名字，改为小写；ASCII 字母和数字以外的字符，无论连着几个，都换成一个 `-`，在包的名字里则换成一个 `_`。如此得到的名字若以数字开头，前面便加上 `project`：`2026 Groceries` 得到 `project-2026-groceries` 和 `project_2026_groceries`。名字里若没有这样的字母或数字，便叫 `project`。

在 Clojure 中，文件夹的名字用 `_`，命名空间的名字用 `-`：`src/project_2026_groceries/order/core.clj` 里是 `project-2026-groceries.order.core`。

名字若是语言留给自己用的，前面也加上 `project`；不然，新项目便无法构建，或者会遮住语言的某一部分，使自己的代码看不见：

- Rust 留用的，是各个关键字，以及 `alloc`、`core`、`proc_macro`、`std` 和 `test`：文件夹 `test` 得到 `project-test`；
- Python 留用的，是各个关键字，以及 Python 3.14 标准库的各个模块：文件夹 `calendar` 得到 `project-calendar`，包则为 `project_calendar`；
- Clojure 留用的，是 `clojure`、`cljs` 和 `java`：文件夹 `java` 得到 `project-java`。

### four-loops.toml

| 项目 | `concepts` |
|---|---|
| Rust | `src`；已有代码的项目若没有这个文件夹，`init` 会说明要设置哪三个路径 |
| Python，新项目 | `src/<package>` |
| Python，`src/` 里只有一个包 | 那个包，例如 `src/groceries` |
| Python，那里没有包，或有好几个 | `src`；`init` 会说明要设置哪三个路径 |
| Clojure，新项目 | `src/<package>` |
| Clojure，`src/` 里只有一个文件夹有代码 | 那个文件夹；其中若只有一个下级文件夹，且除了与下级同名的源文件，别无源文件，便改取下级，依此类推：`src/groceries`，或 `src/com/groceries` |
| Clojure，那里没有这样的文件夹，或有好几个 | `src`；`init` 会说明要设置哪三个路径 |

`syncs` 和 `shared` 是 `concepts` 中同名的文件夹。

### .claude/settings.json

| 键 | 内容 |
|---|---|
| `permissions.allow` | 智能体无须询问便可运行的命令，都不决定任何事：`four-loops check`、`page`、`ask`、`keep`，以及 `question ask`、`show` 和 `answer` |
| `permissions.deny` | 只有负责人才做的事：`Edit(**/<concepts>/*/CONCEPT.md)`、`Edit(**/<concepts>/*/CONCEPT.als)`、`Edit(**/.four-loops/**)`、`Bash(four-loops accept*)`、`Bash(four-loops decline*)`、`Bash(four-loops journal mark*)` |
| `hooks.PreToolUse` | [钩子](hook.md)，即 `four-loops hook claude`，用于 `Edit`、`Write`、`Bash`、`StructuredOutput` 和 `SubagentHandback`；另有单独一项，用于 `AskUserQuestion` |
| `hooks.PostToolUse` | 同一条命令，用于 `Edit` 和 `Write`；另有单独一项，用于 `AskUserQuestion` |
| `hooks.SubagentStart` | 同一条命令，用于 `Explore` 和 `Plan` |
| `hooks.Stop`、`hooks.SubagentStop` | 同一条命令，不设匹配器 |

每条规则有何代价，或省去什么：

- **允许的命令**，要等负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>向 Claude Code 表明信任该文件夹之后，才生效。
  - 若没有 `question ask`，Claude Code 会向负责人显示那条命令，其中就写着推荐，而推荐本该等负责人回答之后才看到。
  - 若没有 `keep`，智能体[在一轮结束时](advice.md#一轮结束时)给出的每个理由，都得由负责人批准。
- **拒绝规则以 `**/` 开头**，所以项目之内的工作树也管得到。
- **针对词条<sup>[📚](../lexicon.md#词条 "entry")</sup>及其论断<sup>[📚](../lexicon.md#论断 "claim")</sup>的规则，只写到 `concepts` 之下的一级文件夹**，并非不论深浅。更深处的词条，只有[钩子](hook.md#与拒绝规则并行)守护。规则若不论深浅，便会拒绝 `cp src/order/CONCEPT.md src/order/CONCEPT.proposed.md`，而智能体正是这样着手写提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>的：目标或许是文件夹，所以 Claude Code 还会核对 `src/order/CONCEPT.proposed.md/CONCEPT.md` 是否可以写入。
- **项目里若还有旧规则**，即文件之前写着 `/**/` 的，便一直保留，直到有人删去。

已有的文件，这样补全：

- **原有的一切都保留**，各键次序不变，所缺的加在其后。
- **规则的文本已有**，这条规则就算已有。
- **钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>的某一项，满足下列条件之一便算已有**：同一事件之下，运行 `four-loops hook claude` 的各项，匹配器合起来写出了这一项的每个工具；或者其中有一项适用于一切工具，即不设匹配器，或匹配器为 `*` 或 `.*`。否则便添上一项，已有的一概不改。`AskUserQuestion` 单独成一项，好让在它之前就已设置的项目只添这一项，不致与已有各项重叠。
- **文件重新写出**时，缩进为两个空格；什么也不缺的文件，根本不写。

## 示例

*Order* 是一个完整的概念，供人阅读和抄用，等负责人认可<sup>[📚](../lexicon.md#认可 "accept")</sup>了自己的一个概念，便该删去。其中有一份词条，四个论断，概念的代码，以及代码的测试。论断都通过，但负责人还没有认可，所以第一次运行 `four-loops check`，见到的是：

```console
$ four-loops check
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in 209 ms
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/lib.rs
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`make check` 先运行项目的测试，即 `cargo test` 或 Python 的 `unittest`；若装有 four-loops，再运行 `four-loops check`。若没有装，例如在 CI 里，便说明一声，照样通过。`AGENTS.md` 吩咐智能体每次提交之前运行 `make check`；项目若原本就有 `Makefile`，其中可能没有这个目标，`AGENTS.md` 便改为写出测试和 `four-loops check`。

## 打印什么

每个文件一行，按路径排序：

```text
created: four-loops.toml
completed: AGENTS.md
left as it is: .claude/skills/cold-reader/SKILL.md
```

然后是以下各项，有话可说时才打印：

- git 忽略的文件，各附上忽略它的那条规则：别的工作树和克隆里都不会有；
- 暂存文件用的一行，供负责人提交：上述清单中的文件，凡 git 还没有照现状保存的，都在其列，从前某次 `init` 所创建的也算；仓库里若没有别的东西等着加入，这些文件 git 又一个也不忽略，这一行便是 `git add -A`，否则便是逐一写出这些文件的 `git add`，git 忽略的除外；还没有仓库的，以 `git init &&` 开头；
- 第一次运行时，若项目已有代码，或 `Makefile` 保持了原样，则有一行，该加进项目自己的检查<sup>[📚](../lexicon.md#检查 "check")</sup>里：

  ```bash
  if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
  ```

- 新的 Rust 项目若在 cargo 的工作区之下，工作区的 `members` 和 `exclude` 又都没有涵盖它，则有一条路径，该加进那个 `members`：工作区之下的 crate，工作区若一无所知，cargo 就不构建。`init` 不改动自己文件夹之外的任何文件；
- 已有代码的项目，第一次运行时，列出 `init` 所选的文件夹，因为项目自己的规则可能另有要求，[分层的项目](../how-to/in-a-project-cut-into-layers.md)便是如此：

  ```text
  Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
  ```

- 若看不出代码在哪个文件夹里，则改为列出 `four-loops.toml` 中要设置的三个路径，以这类项目可能有的文件夹为例：`src/groceries`；`src/` 里若什么也没有，Rust 用 `crates/groceries/src`，Python 用 `groceries`；Clojure 则总是用 `src/groceries`；
- 第一次运行时，指出下一步：已在运行的会话还没有钩子，所以要开始一个新的 Claude Code 会话；再就是技能 `concept-design`；
- 当前文件夹若不是 git 仓库的根，便说明该从哪里开始：`Claude Code reads .claude/settings.json only in a session that starts in <folder>`（只有在该文件夹里开始的会话，Claude Code 才读取这份设置）。在别的会话里，[什么也不会拒绝](hook.md#与拒绝规则并行)。

## 不做什么

`init` 先做完能做的一切，再把没能做到的写到标准错误，并以状态 1 退出：

- **绝不经由链接写入**，也不替换链接：链接所指的内容，别的项目可能也在用。文件或文件夹本身若是链接，便保持原样；若缺了什么，便指出来。有两种情形什么也不缺：`CLAUDE.md` 指向 `AGENTS.md`；`AGENTS.md` 指向项目内的另一个文件，词汇页便写在那个文件里；
- `.claude/settings.json` 若不是 JSON，或其中该是列表的不是列表，则保持原样；
- 新项目要么整个给出，要么完全不给。只给新项目的文件，只要有一个无法创建，例如已有文件名叫 `tests`，便创建不了 `tests/order.rs`，`init` 就把刚刚创建的文件悉数删去，也不补全任何文件：若留下一半，下次运行便会把这个项目当作已有代码的；
- 有词条无法解读，或词汇页的标记<sup>[📚](../lexicon.md#标记 "marker")</sup>不成一对，或 `concepts` 所写的不是文件夹时，不写词汇页。

`four-loops.toml` 若存在而无法解读，`init` 什么也不写，并[以状态 2 退出](commands.md#退出状态)。

<!-- translates 764972bad09754ab066b09be76e6148732026a78 -->
