# 钩子

钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>是命令 `four-loops hook claude`，four-loops 借它在智能体工作时回答 Claude Code。对每个事件，它从标准输入读取一个 JSON 对象，并[在标准输出上给出一个](#回答)，或什么也不给。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/the-hook-dark.svg">
  <img alt="Claude Code 把这些事告知钩子：一次编辑或一条 shell 命令，若只归负责人来做，则拒绝；编辑已完成，钩子便说明新名字里的词在此处的含义；关于一个提问的对话框，钩子在其中向负责人展示案例及其两种结局；负责人所选，回答便保存下来；子智能体 Explore 与 Plan 启动，得到概念的词汇页；一轮结束，就每个仍在的名字询问智能体一次。" src="../diagrams/the-hook-light.svg">
</picture>

## 事件

| `hook_event_name` | 读取的字段 | 回答 |
|---|---|---|
| `PreToolUse` | `tool_name`、`tool_input`、`cwd` | 拒绝，所拒的是[一次编辑](#编辑工具遭到的拒绝)、[一条 shell 命令](#shell-命令遭到的拒绝)或[智能体借以作答的调用](#一轮的结束)；[一个提问](#智能体提出的提问)；或静默 |
| `PostToolUse` | `tool_name`、`tool_input.file_path`、`tool_response.originalFile`、`cwd` | 上下文（[见下文](#编辑工具得知的内容)），或静默 |
| `AskUserQuestion` 的 `PostToolUse` | `tool_input.questions`、`tool_response.answers`、`session_id`、`cwd` | 通知或上下文（[见下文](#智能体提出的提问)），或静默 |
| `SubagentStart` | `agent_type`、`cwd` | 词汇页，给 `Explore` 和 `Plan`（[见下文](#给予子智能体的词汇页)） |
| `Stop` | `session_id`、`cwd` | 请求，它让智能体继续工作（[见下文](#一轮的结束)），或静默 |
| `SubagentStop` | `session_id`、`agent_id`、`cwd` | 同上，给子智能体 |
| 其他任何事件，`SessionStart` 在内 | 无 | 静默 |

项目，是所编辑的文件所属的项目；若是 shell 命令、对话框或子智能体，则为 `cwd` 所属的项目，未给出时取进程自己的文件夹（[项目在哪里](settings.md#项目在哪里)）。`PostToolUse` 还读取 `session_id` 和 `agent_id`，供[纪事](journal.md)之用：纪事<sup>[📚](../lexicon.md#纪事 "journal")</sup>保存所告知的每条提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>。在不属于任何 four-loops 项目的文件夹里，一切回答都是静默。

| 为了 | 除事件之外，钩子还读取 |
|---|---|
| 拒绝一次编辑或一条 shell 命令 | 只有 `four-loops.toml` |
| 告知一个名字的含义 | 除此之外，还有所编辑的文件，以及词条，后者仅在编辑添加了名字时读取 |
| 把一个提问放进对话框，并保存其回答 | 设置、词条和提问 |
| 把词汇页给予子智能体 | 设置，以及含有词汇页的文件 |
| 在一轮结束时询问 | [纪事](journal.md)，以及纪事所指名的文件 |

它从不启动 Java 或 git。

## 编辑工具遭到的拒绝

所论的文件，是 `Edit` 或 `Write` 的 `tool_input.file_path`。`NotebookEdit` 只接受 notebook，而 notebook 绝不会是下列文件之一，钩子对它不置一词。

| 文件 | 决定 |
|---|---|
| `CONCEPT.md` 或 `CONCEPT.als`，位于[设置](settings.md#哪些文件夹是概念的)的文件夹 `concepts` 之下的任何文件夹里，但不包括直接位于该文件夹里的 | 拒绝：原因指名应当代之而写的提议，例如 `src/order/CONCEPT.proposed.md`，以及负责人用来认可它的命令 |
| 文件夹 `.four-loops/` 里的任何东西 | 拒绝：只有 four-loops 在那里写入；原因指名 `four-loops question`，它提出提问，也撤回提问以便重新提出 |
| 其他任何东西：提议、别处的 `CONCEPT.md`、代码 | 不拒绝 |

起决定作用的是文件的名字和位置，不论文件是否存在。链接不予追踪；但链接若以这两个名字之一直接位于文件夹 `concepts` 里，则拒绝，因为它可能通向某份词条<sup>[📚](../lexicon.md#词条 "entry")</sup>。

### 与拒绝规则并行

[`four-loops init`](template.md#claudesettingsjson) 所写的设置，在 Claude Code 自己的拒绝规则里指名了同样的文件：

| | 拒绝规则 | 钩子 |
|---|---|---|
| 未安装 `four-loops` 之处 | 有效 | 不运行 |
| 词条或论断，位于 `concepts` 的直接下一级文件夹里，如 `src/basket/CONCEPT.md` | 守护 | 守护 |
| 位置更深的，如 `src/groceries/basket/CONCEPT.md` | 不守护 | 守护 |
| shell 命令 | Claude Code 看得出其中写入了文件的：重定向、`tee`、`rm`、`mv`、`cp`、`touch` 和 `sed` | [下文所列的](#shell-命令遭到的拒绝) |

对 `Edit` 和 `Write`，Claude Code 在询问任何钩子之前，便先应用这样的规则。因此在这样的项目里，智能体看到的是 Claude Code 自己的话，而不是上述的原因：

```text
File is in a directory that is denied by your permission settings.
```

[词汇页](page.md)告诉它这时该怎么做：把完整的新文字写入同一文件夹里的 `CONCEPT.proposed.md` 或 `CONCEPT.proposed.als`，并请负责人<sup>[📚](../lexicon.md#负责人 "owner")</sup>运行 `four-loops accept <concept>`。钩子自己的原因，在 shell 命令中，以及在设置缺少这些规则的项目里，才会到达智能体。

项目的 `.claude/settings.json`，Claude Code 只在从含有它的那个文件夹启动的会话里读取。会话若从该文件夹之上或之下启动，规则和钩子都不拒绝任何东西，这次编辑要由 `four-loops check` 来发现。

## 编辑工具得知的内容

`Edit` 或 `Write` 可能给源文件添加一个名字。编辑完成后，回答便是[关于该名字的建议](advice.md#关于名字的提醒)：最多三条提醒，针对概念<sup>[📚](../lexicon.md#概念 "concept")</sup>所拥有或避开的词，以及与新类型最相近的词条。它是一段上下文，不决定任何事，智能体在编辑的结果旁边读到它。编辑若遭到拒绝，不论拒绝的是钩子、Claude Code 还是负责人，便什么也不告知：这时 Claude Code 不发送 `PostToolUse`。

所添加的名字，是文件如今含有、此前不含有的名字。此前的文字是 `tool_response.originalFile`。它若为 `null` 或为空，便是文件此前空无一物，文件自身的名字也算添加。对于超过约 10 MB 的文件，Claude Code 也给出 `null`，于是其中的名字全都算作添加。

下列情形，回答为静默：没有 `tool_response.originalFile`；文件[不是项目的源文件](advice.md#读取哪些名字)；文件是测试；文件无法读取；以及没有什么可说。

## shell 命令遭到的拒绝

钩子把工具 `Bash` 的 `command` 读作一条条简单命令，以 `&&`、`||`、`;`、`|`、`&`、圆括号和换行分隔。单引号、双引号和反斜杠都按其作用处理；注释和 heredoc 的主体略去。命令若写入负责人的某个文件，便拒绝：

| 命令 | 负责人的某个文件若是下列之物，则拒绝 |
|---|---|
| 任何命令，带 `>`、`>>`、<code>>&#124;</code>、`&>`、`&>>` 或 `>&` | 重定向所写入的 |
| `tee`、`rm`、`mv`、`touch`、`truncate` | 某个参数 |
| `cp`、`install`、`ln` | 最后一个不是选项的参数 |
| `mv`、`cp`、`install`、`ln`，带 `-t` 或 `--target-directory` | 某个参数，只看其最后一段 |
| `sed` 和 `perl`，带 `-i` 或 `--in-place` | 某个参数 |
| `git checkout`、`git restore`、`git mv`、`git rm` | 某个参数，或 `-C` 或 `--work-tree` 所指名的文件夹；但不带 `--worktree` 的 `git restore --staged` 除外，它让文件保持原样 |

哪些词指名了负责人的文件：

- **完整的路径，即从 `/` 起的**，与[所编辑的文件](#编辑工具遭到的拒绝)一样，以它在自己项目中的位置而论，除非它含有 `*` `?` `[` `{` `$` 之一，这些由 shell 替换。直接位于文件夹 `concepts` 里的 `CONCEPT.md` 或 `CONCEPT.als` 也是如此，这样的文件只有编辑工具可以写：从那里，`mv` 会把它带进某个概念的文件夹。
- **其他任何词**，所指名的文件从哪个文件夹算起，钩子并不知道，如 `cd src/order && echo x > CONCEPT.md`。因此其位置不计：只要它的最后一段是 `CONCEPT.md` 或 `CONCEPT.als`，或它的某一段是 `.four-loops`，它便是负责人的文件。

原因会说明应当改做什么。对于词条或其论断<sup>[📚](../lexicon.md#论断 "claim")</sup>，它指名应写在旁边的提议<sup>[📚](../lexicon.md#提议 "proposal")</sup>，以及由负责人运行的 `four-loops accept`。对于 `.four-loops/` 里的东西，它如上文那样指名 `four-loops question`，并说明如何取得项目的一份副本，以便在其中尝试：先提交，再 `git clone`，它会带来 git 所保存的该文件夹的全部内容。

`four-loops accept`、`four-loops decline` 和 `four-loops journal mark` 也遭到拒绝：它们只归负责人。凡是只作读取的命令，回答都是静默。

一条命令里的词是证据，不是防线。钩子看不到：

- 命令之中的另一条命令，例如 `bash -c` 的参数，或反引号之间的内容；
- 含有词条的文件夹，如 `rm -r src/order`；
- 复制到这种文件夹里的文件，如 `cp draft/CONCEPT.md src/order`，或以完整的路径移到那里的文件，如 `mv /tmp/CONCEPT.md src/order`；
- 脚本。

它所漏掉的，`four-loops check` 会发现：词条不论以什么方式改动，都等候负责人。

## 智能体提出的提问

`AskUserQuestion` 是 Claude 的选择对话框。在对它的一次调用里，某一问的文字若可能是[提问的 id](questions.md#提问的内容)，例如 `order-paid-once`，便是指名 four-loops 的一个提问<sup>[📚](../lexicon.md#提问 "question")</sup>。对话框打开之前（`PreToolUse`），该调用变为只含那一个提问，[用其文件里的话](questions.md#在-claude-的对话框里)：智能体所发送的其他内容一概不留。或者拒绝该调用，原因会说明是下列哪一种：

- 旁边还有别的提问：每一则都放进各自的对话框；
- 项目里没有叫这个名字的提问，原因会指名该项目的文件夹；`four-loops question show` 列出等候负责人的那些；
- 该提问的文件无法解读，或项目无法解读。

后两种还会各自说明，单独一个词便是指名 four-loops 的提问，好让智能体把自己的提问写成句子。

负责人答复之后（`PostToolUse`），[其回答便保存下来](questions.md#在-claude-的对话框里)。负责人若婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>这个对话框，Claude Code 不发送 `PostToolUse`。

调用中若没有任何文字可能是 id，那便是智能体自己的调用，钩子在其前后都不置一词。

## 给予子智能体的词汇页

Claude Code 启动 `Explore` 和 `Plan` 时，不带项目的指令。对这两者，回答是一段文字，原样取自项目的根处的 `AGENTS.md`，或取自[设置所指名的文件](page.md#在另一个文件里)，介于以 `<!-- four-loops:page` 开头的行与 `<!-- /four-loops:page -->` 这一行之间。上下文若超过 10,000 个字符，Claude Code 会将其截断：词汇页<sup>[📚](../lexicon.md#词汇页 "page")</sup>若长于 9,900 个字符，回答便说明到哪个文件里去读。没有该文件，或两个标记<sup>[📚](../lexicon.md#标记 "marker")</sup>不全，回答为静默。

## 一轮的结束

智能体结束一轮（`Stop`），或子智能体结束自己的一轮（`SubagentStop`）时，凡是给过它而仍然有效的提醒，都会[询问](advice.md#一轮结束时)，只此一次：改正名字，或说明名字为何保留。Claude Code 随即让智能体带着这个请求继续工作。对子智能体，请求以 `Then give your whole report again, in the form that you were asked for.`（然后请按所要求的形式，重新给出您的完整报告）结尾，因为只有它的最后一条消息会到达启动它的一方。

**以一次调用给出回答的智能体**，在该调用之前便受到询问（`PreToolUse`，带有其 `session_id` 和 `agent_id`），因为等到它结束时再去留它，回答早已给出。该调用遭到拒绝，原因就是同样的请求，而下一次调用则予放行。这样的调用有两个工具：

- `StructuredOutput`，用于须按某种形式作答的智能体，例如工作流中带有 schema 的智能体，或在 `claude -p --json-schema` 之下的会话；
- `SubagentHandback`，子智能体在自动模式下借它交回报告。

`stop_hook_active` 不予读取：只要有任何一个钩子让智能体继续工作，它便为真，而这说明不了本钩子做过什么。问过什么，由纪事说明：纪事无法写入，或项目没有纪事时，回答为静默，这一轮随即结束。

## 回答

每个回答都以状态 0 退出。

| 回答 | 标准输出 |
|---|---|
| 拒绝 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| 上下文 | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`，它不决定任何事：适用的是 Claude Code 自己的权限 |
| 提问 | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","updatedInput":{"questions":[<the question>]}}}` |
| 通知 | `{"systemMessage":"four-loops: <text for the owner>","hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"four-loops: <text for the agent>"}}` |
| 请求 | `{"decision":"block","reason":"four-loops: <text>"}` |
| 静默 | 什么也没有 |

- **`four-loops.toml` 无法解读时**，不拒绝任何编辑，也不拒绝任何 shell 命令，以便修复它：每一次都放行，并附一行上下文，指明哪里不对。这时一轮以静默结束。
- **输入不是 JSON，或参数为命令所不识**，则以状态 1 退出，原因写入标准错误，标准输出上什么也没有：Claude Code 继续工作。
- **钩子从不以状态 2 退出**，因为 Claude Code 把它当作拒绝。

<!-- translates f3d14c217969baee7e3321398f92d83a88237e37 -->
