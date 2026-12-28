# 更新 `init` 给项目的内容

照此做完，项目便能配合新版的 four-loops，您写下的东西一样也不会丢。您的项目里有些文件是 four-loops 自己写的，换了新版，这些文字可能也要换新。所以每逢新版，每个项目都用得着本篇：有时谁也没有改过什么，`four-loops check` 却失败了，那是它拿词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>与新版要写的相比；检查<sup>[📚](../lexicon.md#检查 "check")</sup>即使通过，也一样用得着。

再次运行 `four-loops init`，各样东西处置如下：

| 东西 | `init` 怎么做 | 您怎么做 |
|---|---|---|
| `AGENTS.md` 里的词汇页、每个概念的文件夹里的 `CLAUDE.md`、墙的配置 | 重写 | 什么也不用做 |
| `.claude/settings.json` | 缺什么补什么 | 看看补了什么 |
| `.claude/` 里的技能及其智能体 | 已有的都留着不动 | 先行删去 |
| 您的词条、论断和代码 | 不碰 | 什么也不用做 |

示例是 `groceries`，一个 Python 项目，几个月前用 `four-loops init python` 设置过。

## 安装新版 four-loops

当初[用哪条命令装的](install-four-loops.md#更新或卸载)，就再运行一遍。若是克隆的仓库：

```console
$ git pull
$ make natives
$ make install
```

若您从未构建过[优化过的求解器](speed-up-alloy.md#构建优化过的原生求解器)，请略去 `make natives`。求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>的源代码有了改动，它才会重新构建；那时若不运行它，`make install` 便会退回 jar 自带的求解器。

## 删去技能，再次运行 `init`

技能及其智能体，您若改过，请先看清 git 是否都已存下。从未提交过的，一删便没有了：

```console
$ git status --short --ignored .claude
```

若打印出什么，请提交。`!!` 开头的行，是 git 忽略的文件：请自行留一份副本。

然后删去技能及其智能体，再运行 `init`，语言仍用当初那一种。有的东西您的项目也许从未有过，例如 `open-questions` 或 `careful-reader.md`，`rm` 会说没有这个文件，其余的照删：

```console
$ rm -r .claude/skills/concept-design .claude/skills/cold-reader .claude/skills/open-questions .claude/skills/reader-of-meaning .claude/agents/careful-reader.md .claude/agents/cold-reader.md .claude/agents/question-reader.md
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
completed: .claude/settings.json
created: .claude/skills/cold-reader/SKILL.md
created: .claude/skills/concept-design/SKILL.md
...
created: .claude/skills/open-questions/SKILL.md
created: .claude/skills/reader-of-meaning/SKILL.md
completed: AGENTS.md
left as it is: CLAUDE.md
...
This line stages what is new here, for you to commit:

git add ...
```

<details><summary>有一份词条已无法解读，<code>init</code> 没写词汇页便停下</summary>

有些写法，旧版一声不响便丢掉了，新版则可能拒绝，例如一个条目里写两个词，`- rack, stand: say shelf`。`check` 会点出那一行；修复与别的改动无异，由智能体提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，由您[认可](change-what-a-concept-means.md)。然后再次运行 `init`。

</details>

## 看看改了什么

请读 `git diff`：

- **您改过的技能里**，您写的话会显示为已删去。想保留的，请放回去。
- **`AGENTS.md` 里**，词汇页怎样说您的概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，一如从前；要每个智能体如何对待这些概念，则可能变了。
- **`.claude/settings.json` 里**，凡新版需要而您的文件缺少的，`init` 都补在原有内容之后。一条规则是新添的，还是您有意去掉的，它分辨不出，所以后一种也会带回来。若您不要，再去掉便是，但 `deny` 之下的那些务必当心：智能体改不了[您的词条](../why/why-only-you-accept.md#什么拦得住智能体什么拦不住)，靠的正是它们。
- **`init` 若为 `AskUserQuestion` 添了一个条目**，从此提问<sup>[📚](../lexicon.md#提问 "question")</sup>便由技能 `open-questions` 送到 Claude 自己的对话框里；此前，您都是在终端或在交谈中[回答](answer-a-question.md)的。

<details><summary>您的项目当初是用最早的 0.2.0 设置的</summary>

`init` 只添不减，所以早先版本写下、而新版已用不着的，它也留着。请手动去掉这些：

- `deny` 之下，文件前面带 `/**/` 的两条规则，此处是 `Edit(**/src/groceries/**/CONCEPT.md)` 和 `Edit(**/src/groceries/**/CONCEPT.als)`。智能体起草提议，要先复制一份，即 `cp CONCEPT.md CONCEPT.proposed.md`，而这两条规则会拒绝这一步。带 `/*/` 的两条是 `init` 添上的，请留着；
- `PreToolUse` 之下，`matcher` 为 `Edit|Write|MultiEdit|NotebookEdit|Bash` 的条目。`init` 添上的那一个，已写明钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>答复的每一种工具，这一个便再无用处。

自这次更新起，智能体编辑之后，便会得知自己所写的名字是什么意思。

</details>

## 提交

运行 `init` 打印的那一行 git 命令，再检查一次，然后提交：

```console
$ four-loops check
...
passed; nothing awaits the owner
$ git commit -m "Bring the project up to date with four-loops"
```

最后新开一个 Claude Code 会话，钩子才会生效。

## 另见

- [模板](../reference/template.md)：`init` 给出的每个文件，以及文件若已存在，怎样处置。

<!-- translates 7a69d28d312608a25b38d49ac510cf1d2be9412d -->
