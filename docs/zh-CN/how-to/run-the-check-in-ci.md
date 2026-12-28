# 在 CI 中和每次提交之前运行检查

照此做完，`four-loops check` 便成了项目自身检查<sup>[📚](../lexicon.md#检查 "check")</sup>的一部分：在您的机器上，每次提交之前都运行；在持续集成（CI）里也运行，只是那里未必装有 four-loops。项目有了词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，一旦有智能体或别人来提交代码，便用得着本篇，好让穿墙<sup>[📚](../lexicon.md#墙 "wall")</sup>的导入，或与词条脱节的词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>，到此为止。

CI 能评断什么，要看那里装了什么：

```mermaid
flowchart TD
  F{"CI 里装了 four-loops 吗？"} -->|"是"| J{"也装了 Java 和 Alloy 吗？"}
  J -->|"是"| A["评断词条、墙和论断"]
  J -->|"否"| U["评断词条和墙。若有论断而别无错误，便是未决：状态 3"]
  F -->|"否"| L{"哪种语言？"}
  L -->|"Python"| I["由 import-linter 评断墙"]
  L -->|"Rust 或 Clojure"| N["CI 什么也不评断，由您的机器来"]
```

## 加入项目自身的检查

项目总有一条命令，用来检查一切，请在其中添上一行。若是新项目，`four-loops init` 给的 `Makefile` 里已经写好；若已有代码，它便把这一行打印出来。以 `make` 为例：

```make
check:
	@if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
```

从此在您的机器上，`make check` 末尾便有各个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的判定：

```console
$ make check
claims: 11 of 11 checks passed in ...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

有的机器没有 four-loops，例如 CI 的，或只寄来一个补丁的人所用的；在那里，它会照实说明，然后通过：

```console
$ make check
four-loops is not installed: entries and walls not checked
```

<details><summary>您的项目要求每个文件都有一行许可证声明</summary>

在 `four-loops.toml` 最上方，写成注释：`# SPDX-License-Identifier: MIT`。要求有这一行的那项检查，请把 `.four-loops/` 排除在外：那里只由 four-loops 写入，加上这一行也留不住。

</details>

## 哪些情形算构建失败

让脚本读退出状态，不要读文字：

| 状态 | 含义 | 构建 |
|---|---|---|
| 0 | 通过，即便有什么在等候负责人 | 继续 |
| 1 | 有错误须修复 | 失败 |
| 2 | 检查无法运行：这个文件夹及其上层没有 `four-loops.toml`，或者设置无法解读 | 失败 |
| 3 | 未决：有论断，却没有 Alloy 来检验，或者时间不够 | 由您选定 |

- **词条还在等候点头，构建绝不会因此失败**。负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>尽管睡，智能体照样可以把活做完。
- **若只想放过未决的论断**<sup>[📚](../lexicon.md#论断 "claim")</sup>，别的一概不放过，而 CI 装了 four-loops，却没有 Java 和 Alloy，请写 `four-loops check || [ $? -eq 3 ]`。

## 没有 four-loops 时在 CI 中检查墙

若是 Python，让 CI 安装 [import-linter](https://import-linter.readthedocs.io)，按 `four-loops page` 写在 `.four-loops/walls/` 里的文件运行；此处的包放在 `src/` 里：

```console
$ pip install import-linter
$ PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini
...
Contracts: 8 kept, 0 broken.
```

- **提交之前运行 `four-loops page`，再把那个文件与其余的一同提交**。那个文件若已脱节，`check` 只是附注一句，CI 却会依照从前的墙来评断。
- **import-linter 看到的比 `four-loops check` [略少一些](../reference/walls.md#没有-four-loops-的服务器上的墙)**；在您的机器上，仍以后者为准。

Rust 和 Clojure 没有这样的文件：要在 CI 中检查墙，请在那里装上 four-loops。

## 每次提交之前检查

把钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>写进 `.githooks/pre-commit`，这个文件随项目保存：

```sh
#!/bin/sh
# Before each commit: the concepts' entries, claims and walls, where four-loops is installed.
if command -v four-loops >/dev/null; then
    four-loops check
else
    echo "four-loops is not installed: entries and walls not checked"
fi
```

然后设为可执行，再告诉 git 到哪里去找。每克隆一份仓库，都须把第二行运行一次：

```console
$ chmod +x .githooks/pre-commit
$ git config core.hooksPath .githooks
```

从此 git 到那个文件夹里去找所有钩子，不再看 `.git/hooks/`：您原有的钩子，请搬过去。穿墙的导入，再也进不了提交：

```console
$ git commit -am "Pay from the basket"
error: wall: src/basket/mod.rs:3: `crate::order::Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

- **若没有论断改动过，便不启动 Alloy，用不了一秒**。
- **读的是文件夹里现有的文件，而不是暂存的版本**：文件若有错误，即便没有放进这次提交，也会把提交拦下。

## 另见

- [命令](../reference/commands.md#退出状态)：退出状态的完整说明。
- [修复穿墙的导入](mend-an-import-that-crosses-a-wall.md)。
- [给 Alloy 提速](speed-up-alloy.md)：若论断一改动，检验便慢。

<!-- translates 0ab9b692895d4db75cdb07ebc92daf10e45dce49 -->
