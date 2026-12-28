# 钩子

钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>即命令 `four-loops hook claude`：智能体工作时，four-loops 便由它回答 Claude Code。每来一个事件，它从标准输入读取一个 JSON 对象，再[向标准输出写一个](#回答)，或什么也不写。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/the-hook-dark.svg">
  <img alt="Claude Code 把这些事告知钩子：编辑或 shell 命令，若只归负责人来做，便拒绝；编辑已完成，随即说明新名字里的词在此处的含义；就某个提问打开对话框，钩子在其中给负责人看案例和两种结局；负责人选定，回答便保存下来；子智能体 Explore 和 Plan 启动，各得一份概念的词汇页；一轮结束，每个仍在的名字，各问智能体一次。" src="../diagrams/the-hook-light.svg">
</picture>

## 事件

| `hook_event_name` | 读取的字段 | 回答 |
|---|---|---|
| `PreToolUse` | `tool_name`、`tool_input`、`cwd` | 拒绝[编辑](#拒绝哪些编辑)、[shell 命令](#拒绝哪些-shell-命令)或[智能体借以作答的调用](#一轮的结束)；[提问](#智能体发起的提问)；或静默 |
| `PostToolUse` | `tool_name`、`tool_input.file_path`、`tool_response.originalFile`、`cwd` | 上下文（[见下文](#编辑之后告知什么)），或静默 |
| `AskUserQuestion` 的 `PostToolUse` | `tool_input.questions`、`tool_response.answers`、`session_id`、`cwd` | 通知或上下文（[见下文](#智能体发起的提问)），或静默 |
| `SubagentStart` | `agent_type`、`cwd` | 词汇页，给 `Explore` 和 `Plan`（[见下文](#交给子智能体的词汇页)） |
| `Stop` | `session_id`、`cwd` | 请求，让智能体继续工作（[见下文](#一轮的结束)），或静默 |
| `SubagentStop` | `session_id`、`agent_id`、`cwd` | 同上，给子智能体 |
| 其他任何事件，`SessionStart` 在内 | 无 | 静默 |

所谓项目，编辑时指文件所属的项目；遇到 shell 命令、对话框或子智能体，则指 `cwd` 所属的项目，未给出 `cwd` 时，以进程自己的文件夹为准（[项目在哪里](settings.md#项目在哪里)）。`PostToolUse` 还读取 `session_id` 和 `agent_id`，供[纪事](journal.md)之用：凡告知过的提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>，纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>逐条保存。文件夹若不属于任何 four-loops 项目，回答一律是静默。

| 所做的事 | 事件之外，钩子还读取 |
|---|---|
| 拒绝编辑或 shell 命令 | 只有 `four-loops.toml` |
| 告知名字的含义 | 同上，另加所编辑的文件；仅当编辑添加了名字时，再加词条 |
| 把提问放进对话框，并保存回答 | 设置、词条和提问 |
| 把词汇页交给子智能体 | 设置，以及载有词汇页的文件 |
| 一轮结束时询问 | [纪事](journal.md)，以及其中提到的文件 |

钩子从不启动 Java，也从不启动 git。

## 拒绝哪些编辑

此处的文件，指 `Edit` 或 `Write` 的 `tool_input.file_path`。`NotebookEdit` 只接受 notebook，下列文件则没有一个是 notebook，钩子因此对它不置一词。

| 文件 | 决定 |
|---|---|
| [设置](settings.md#哪些文件夹是概念的)中的文件夹 `concepts` 之下，任何一级子文件夹里的 `CONCEPT.md` 或 `CONCEPT.als`；直接放在 `concepts` 里的不算 | 拒绝：原因写明应当另写哪份提议，例如 `src/order/CONCEPT.proposed.md`，以及负责人用什么命令认可它 |
| 文件夹 `.four-loops/` 里的一切 | 拒绝：那里只由 four-loops 写入；原因会提到 `four-loops question`，提问由它提出，也由它撤回，以便重新提出 |
| 其余一切：提议、别处的 `CONCEPT.md`、代码 | 不拒绝 |

拒绝与否，只看文件的名字和位置，不问文件是否存在。链接不予追踪；但直接放在文件夹 `concepts` 里、又用了这两个名字之一的链接，可能通向某份词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，故予拒绝。

### 与拒绝规则并行

[`four-loops init`](template.md#claudesettingsjson) 写下的设置，把同样的文件也列进了 Claude Code 自己的拒绝规则：

| | 拒绝规则 | 钩子 |
|---|---|---|
| 没有安装 `four-loops` 时 | 有效 | 不运行 |
| 放在 `concepts` 直接下一级文件夹里的词条或论断，如 `src/basket/CONCEPT.md` | 守护 | 守护 |
| 放得更深的，如 `src/groceries/basket/CONCEPT.md` | 不守护 | 守护 |
| shell 命令 | Claude Code 看得出写了文件的那些：重定向、`tee`、`rm`、`mv`、`cp`、`touch` 和 `sed` | [下文所列的](#拒绝哪些-shell-命令) |

遇到 `Edit` 和 `Write`，Claude Code 先按这些规则办，然后才询问钩子。所以在这样的项目里，智能体看到的不是上述原因，而是 Claude Code 自己的话：

```text
File is in a directory that is denied by your permission settings.
```

这时该怎么办，[词汇页](page.md)会告诉它：把整篇新文本写进同一文件夹里的 `CONCEPT.proposed.md` 或 `CONCEPT.proposed.als`，再请负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>运行 `four-loops accept <concept>`。钩子自己的原因，智能体只在两种情形下看得到：拒绝的是 shell 命令，或项目的设置缺少这些规则。

项目的 `.claude/settings.json`，只有会话从它所在的那个文件夹启动时，Claude Code 才会读取。会话若从上级或下级文件夹启动，规则和钩子便什么也不拒绝，这样的编辑要靠 `four-loops check` 发现。

## 编辑之后告知什么

`Edit` 或 `Write` 可能给源文件添上新名字。编辑一完成，回答便是[关于该名字的建议](advice.md#关于名字的提醒)：至多三条提醒，针对概念<sup>[📚](../lexicon.md#概念 "concept")</sup>所拥有或避开的词；以及与新类型最相近的词条。这是一段上下文，不决定任何事，智能体读编辑结果时一并读到。编辑若遭拒绝，不论拒绝的是钩子、Claude Code 还是负责人，Claude Code 都不发送 `PostToolUse`，钩子也就什么都不告知。

文件里如今有、此前没有的名字，便算新添的。此前的文本，就是 `tool_response.originalFile`；它若是 `null` 或为空，即文件此前空无一物，文件自身的名字也算新添。文件超过约 10 MB，Claude Code 给出的也是 `null`，其中的名字便全算新添。

遇下列情形，回答为静默：没有 `tool_response.originalFile`；文件[不是项目的源文件](advice.md#读取哪些名字)；文件是测试；文件无法读取；无话可说。

## 拒绝哪些 shell 命令

工具 `Bash` 的 `command`，钩子以 `&&`、`||`、`;`、`|`、`&`、圆括号和换行为界，拆成一条条简单命令来读。单引号、双引号和反斜杠都按其作用处理；注释和 heredoc 的正文略去。命令若要写负责人的文件，便予拒绝：

| 命令 | 以下若是负责人的文件，则拒绝 |
|---|---|
| 任何命令，带 `>`、`>>`、<code>>&#124;</code>、`&>`、`&>>` 或 `>&` | 重定向所写的文件 |
| `tee`、`rm`、`mv`、`touch`、`truncate` | 任一参数 |
| `cp`、`install`、`ln` | 最后一个不是选项的参数 |
| `mv`、`cp`、`install`、`ln`，带 `-t` 或 `--target-directory` | 任一参数，只看最后一段 |
| `sed` 和 `perl`，带 `-i` 或 `--in-place` | 任一参数 |
| `git checkout`、`git restore`、`git mv`、`git rm` | 任一参数，或 `-C`、`--work-tree` 所指的文件夹；`git restore --staged` 若不带 `--worktree`，并不改动文件，故除外 |

怎样的词，指的是负责人的文件：

- **完整的路径，即以 `/` 开头的**，同[所编辑的文件](#拒绝哪些编辑)一样，按它在自己项目里的位置判断；路径中若有 `*` `?` `[` `{` `$` 之一，则不照此判断，因为这些要由 shell 替换。直接放在文件夹 `concepts` 里的 `CONCEPT.md` 或 `CONCEPT.als` 也算，只有编辑工具可以写：一条 `mv`，就能把它从那里带进某个概念的文件夹。
- **其余的词**，该从哪个文件夹算起，钩子并不知道，如 `cd src/order && echo x > CONCEPT.md`。所以不问位置：最后一段是 `CONCEPT.md` 或 `CONCEPT.als`，或者其中某一段是 `.four-loops`，便是负责人的文件。

原因会说明应当改做什么。若是词条或其论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，便写明该在旁边另写的提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，以及由负责人运行的 `four-loops accept`。若是 `.four-loops/` 里的东西，便如上文所说，提到 `four-loops question`，并说明怎样取得项目的副本来做尝试：先提交，再 `git clone`，该文件夹中由 git 保存的一切，都会一并带来。

`four-loops accept`、`four-loops decline` 和 `four-loops journal mark` 也遭拒绝：这些只归负责人。只读不写的命令，回答一律是静默。

命令里的词只是证据，不是防线。下列各项，钩子看不到：

- 套在命令里的命令，例如 `bash -c` 的参数，或反引号之间的内容；
- 含有词条的文件夹，如 `rm -r src/order`；
- 复制进这种文件夹的文件，如 `cp draft/CONCEPT.md src/order`，或以完整路径移进去的文件，如 `mv /tmp/CONCEPT.md src/order`；
- 脚本。

钩子漏掉的，`four-loops check` 会发现：词条不论怎样改动，都要等候负责人。

## 智能体发起的提问

`AskUserQuestion` 是 Claude 的选择对话框。调用它时，某一问的文本若可能是[提问的 id](questions.md#提问的内容)，例如 `order-paid-once`，指的便是 four-loops 的提问<sup>[📚](../lexicon.md#提问 "question")</sup>。对话框打开之前（`PreToolUse`），钩子把这次调用改成只含那一个提问，[用的是提问文件里的话](questions.md#在-claude-的对话框里)：智能体发来的其余内容，一概不留。钩子也可能拒绝这次调用，原因会说明是下列哪一种：

- 同时还有别的提问：每个提问须各用一个对话框；
- 项目里没有叫这个名字的提问，原因会写明是哪个项目文件夹；等候负责人的提问，由 `four-loops question show` 列出；
- 该提问的文件无法解读，或项目无法解读。

后两种还会各自说明：单写一个词，指的便是 four-loops 的提问；智能体自己的提问，要写成句子。

负责人答复后（`PostToolUse`），[回答便保存下来](questions.md#在-claude-的对话框里)。负责人若婉拒对话框，Claude Code 不发送 `PostToolUse`。

调用中若没有哪段文本可能是 id，那便是智能体自己的调用，前前后后，钩子都不置一词。

## 交给子智能体的词汇页

Claude Code 启动 `Explore` 和 `Plan` 时，不带项目的指令。给这两者的回答，取自项目根目录的 `AGENTS.md`，或[设置所指定的文件](page.md#在另一个文件里)：从以 `<!-- four-loops:page` 开头的那一行，到 `<!-- /four-loops:page -->` 那一行，其间的文本原样照录。上下文超过 10,000 个字符，Claude Code 便会截断；所以词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>若长于 9,900 个字符，回答便改为说明该到哪个文件里去读。文件不存在，或两个标记<sup>[📚](../lexicon.md#标记 "marker")</sup>不全，回答为静默。

## 一轮的结束

智能体结束一轮（`Stop`），或子智能体结束自己的一轮（`SubagentStop`）时，凡是给过它而仍然有效的提醒，钩子都要[询问](advice.md#一轮结束时)，只此一次：改正名字，或说明名字为何保留。Claude Code 随即让智能体带着这个请求继续工作。子智能体只有最后一条消息会送到启动它的一方，所以给它的请求以 `Then give your whole report again, in the form that you were asked for.`（然后请按所要求的形式，把完整的报告重新交一遍）结尾。

**以一次调用交出回答的智能体**，等它结束时再留它，回答早已交出；所以钩子在这次调用之前便询问（`PreToolUse`，带有其 `session_id` 和 `agent_id`）。这次调用遭到拒绝，原因便是同样的请求；下一次调用则予放行。这样的工具有两个：

- `StructuredOutput`，用于须按规定形式作答的智能体，例如工作流中带有 schema 的智能体，或以 `claude -p --json-schema` 运行的会话；
- `SubagentHandback`，子智能体在自动模式下借它交回报告。

钩子不读取 `stop_hook_active`：不论哪个钩子让智能体继续工作，它都为真，从中看不出本钩子做过什么。问过什么，要看纪事：纪事无法写入，或项目没有纪事，回答便是静默，这一轮随即结束。

## 回答

不论哪种回答，退出状态都是 0。

| 回答 | 标准输出 |
|---|---|
| 拒绝 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| 上下文 | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`，不决定任何事：权限仍以 Claude Code 自己的为准 |
| 提问 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","updatedInput":{"questions":[<the question>]}}}` |
| 通知 | `{"systemMessage":"four-loops: <text for the owner>","hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"four-loops: <text for the agent>"}}` |
| 请求 | `{"decision":"block","reason":"four-loops: <text>"}` |
| 静默 | 什么也没有 |

- **`four-loops.toml` 无法解读时**，编辑和 shell 命令一概放行，好让人把它改正；每次都附一行上下文，指明哪里不对。这时，一轮结束，回答是静默。
- **输入不是 JSON，或命令不认得所给的参数**，则以状态 1 退出，原因写到标准错误，标准输出为空：Claude Code 照常继续。
- **钩子从不以状态 2 退出**：Claude Code 会把它当作拒绝。

<!-- translates f3d14c217969baee7e3321398f92d83a88237e37 -->
