# 这些页面的用词

这些页面说到 four-loops 和它所做的事时，下列每个词只有一个含义。这些词出自 four-loops 八个概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的词条<sup>[📚](../lexicon.md#词条 "entry")</sup>，即其仓库中的 `src/<concept>/CONCEPT.md`。*负责人*<sup>[📚](../lexicon.md#负责人 "owner")</sup>是项目所属的那个人，项目的词是什么意思，只有此人说了算。一个项目自己的词，写在它各份词条的 [*Words to use*（要用的词）和 *Words to avoid*（要避开的词）](entry.md#词)之下，也写在它的[词汇页](page.md)上。

## 要用的词

| 词语 | 在此处的含义 | 概念 |
|---|---|---|
| 认可（accept） | 以负责人的身份，在终端上，对显示出来的一段文本说：*是，这正是我们的意思* | [认可（Acceptance）](acceptance.md) |
| 建议（advice） | 智能体在名字里用到一个词的那一刻，就这个词告知它的话 | [建议（Advice）](advice.md) |
| 回答（answer） | 负责人所选的，即 `1`、`2`、`neither` 或 `not yet`，连同其原话 | [提问（Question）](questions.md) |
| 等候负责人（awaiting） | 负责人尚未认可或尚未回答的，它不使任何检查失败 | [认可（Acceptance）](acceptance.md) |
| 案例（case） | 一个提问所讲的小故事，用人看得见或键入的东西来讲 | [提问（Question）](questions.md) |
| 论断（claim） | 词条中的一个句子，用 Alloy 陈述出来，好让求解器设法推翻它 | [论断（Claim）](claims.md) |
| 概念（concept） | 项目的一个想法，连同它的用途 | [概念（Concept）](entry.md) |
| 反例（counterexample） | 求解器找到的案例，其中某个论断不成立 | [论断（Claim）](claims.md) |
| 结局（ending） | 一个提问的案例可能走向的两种结果之一 | [提问（Question）](questions.md) |
| 词条（entry） | 概念的 `CONCEPT.md` 文件：用负责人的话，说明它是什么意思 | [概念（Concept）](entry.md) |
| 事件（event） | 发生过的一件事，即纪事中的一行 | [纪事（Journal）](journal.md) |
| 文件夹（folder） | 概念在代码中唯一的所在，其词条就在那里 | [墙（Wall）](walls.md) |
| 纪事（journal） | 这件工具做过什么、结果如何，都记录在此 | [纪事（Journal）](journal.md) |
| 标注（mark） | 负责人在纪事的某一行上注明的内容 | [纪事（Journal）](journal.md) |
| 词汇页（page） | `AGENTS.md` 中，或设置另行指定的文件中，夹在两个标记之间的那一部分，把项目的词告知每一个智能体 | [词汇页（Page）](page.md) |
| 提议（proposal） | 词条或其论断的整篇新文本，放在它旁边的一个文件里，直到负责人认可或婉拒 | [认可（Acceptance）](acceptance.md) |
| 提问（question） | 交由负责人决定的一件事，写成一个案例、两种结局 | [提问（Question）](questions.md) |
| 提醒（remark） | 给出的一条建议，一直有效，直到名字改好，或智能体说明名字为何保留 | [建议（Advice）](advice.md) |
| 范围（scope） | 在 Alloy 所搜寻的世界里，每一类东西至多可以放几个 | [论断（Claim）](claims.md) |
| 共享（shared） | 本身没有含义的东西，如名字或路径，任何概念都可以从共享文件夹取用 | [墙（Wall）](walls.md) |
| 同步（synchronization） | 概念之间的反应，即*此处发生这件事，彼处便发生那件事*，放在唯一可以导入各概念的文件夹里 | [墙（Wall）](walls.md) |
| 墙（wall） | 立在两个概念的文件夹之间：任何一方都不得导入另一方 | [墙（Wall）](walls.md) |

## 要避开的词

| 不说 | 要说 | 缘由 |
|---|---|---|
| approve | 认可（accept） | |
| definition file | 词条（entry） | |
| difference，指代码与词条之间的 | 提问（question） | 所问负责人的，是二者哪个对 |
| freeze、lock、open，说的是含义时 | 什么也不说 | 含义或已认可，或在等候负责人；不过，提问可以是待答的（open） |
| home | 文件夹（folder） | |
| index、summary，说的是各概念时 | 词汇页（page） | |
| layer | 什么也不说 | 代码按概念划分 |
| lint、violation | 建议（advice）、提醒（remark） | 建议旨在帮忙，不评判任何人 |
| log、metric | 纪事（journal） | 它保存发生过的事，什么也不度量 |
| model | 概念（concept） | |
| refusal，说的是名字时 | 建议（advice） | 建议从不拒绝；钩子拒绝的是编辑，`accept` 拒绝的是无法解读的文本 |
| rule，说的是 Alloy 中的句子时 | 论断（claim） | 论断是供人推翻的，不是要人遵守的 |
| ruling | 认可（acceptance） | |
| spec、specification | 论断（claim） | |
| ticket | 提问（question） | |

## 词语仍作寻常解之处

- 在[钩子](hook.md)的页面上，*事件*（event）是 Claude Code 的事件，它所等候的*回答*（answer）也是 Claude Code 的。
- *mark* 也可以指文本中的一个符号；提问也可以*标注*（mark）为已落实。
- *层*（layer）是要避开的词，而[分层的项目](../how-to/in-a-project-cut-into-layers.md)正是这样称呼自己的文件夹。

<!-- translates 8f4a1a911d81ec4d82407779e593fd65efb32ed1 -->
