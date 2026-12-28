# 回答提问

照此做完，您的回答便已记下，您也知道智能体会拿它怎么办。智能体发现一份词条<sup>[📚](../lexicon.md#词条 "entry")</sup>有两种读法时，用得着本篇：它不替您选，而是把一个小案例连同两种结局<sup>[📚](../lexicon.md#结局 "ending")</sup>送到您面前。若等着您点头的是一段文字，并没有提问<sup>[📚](../lexicon.md#提问 "question")</sup>，请看[改变概念的含义](change-what-a-concept-means.md)。

示例出自一个不大的程序 `groceries`，它替您买菜。每个购物篮里可以选一件商品作礼物，由店里包装。有个智能体发现，*Basket*（购物篮）的词条没有说，作礼物的那件商品取出之后，礼物怎么办。

## 看看什么在等候

运行检查<sup>[📚](../lexicon.md#检查 "check")</sup>。它点出每个待答的提问，照样通过：

```console
$ four-loops check
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`
```

请在阅读带有这个提问的提交之前作答：提问的文件里，智能体偏向哪个结局，写得明明白白。

然后选择在哪里回答：

| 在哪里 | 何时 | 您做什么 |
|---|---|---|
| [在 Claude 的对话框里](#在-claude-的对话框里回答) | 您使用 Claude Code | 选一行 |
| [在终端](#在终端回答) | 您不想为此动用智能体 | 键入一个数字 |
| [在交谈中](#在交谈中回答) | 您正与智能体说着话 | 用自己的话说出来 |

## 在 Claude 的对话框里回答

在项目根目录启动 Claude Code，键入：

```text
/open-questions
```

或者问 Claude 有什么在等您。它为每个提问打开一个对话框，一个接一个。框中文字一律取自提问的文件，Claude 自己怎么理解都不作数：

```text
Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the chocolates out of the basket. She goes to the checkout. You choose what becomes of a gift whose item has been taken out.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Nothing is wrapped, until she chooses another gift.
    She pays for nothing that she took out, but she has one more thing to do.
  The chocolates are still the gift, and she pays to have them wrapped.
    She has nothing to do, but she pays to wrap what she will not get.
```

**选出合您本意的结局**。假如您就是 Ada，希望在屏幕上看到什么？`Not now` 排在最前，是因为桌面应用打开对话框时已选中第一行：在您选定一个结局或键入 `neither` 之前，什么都不会记下。选定之后，会有一则通知说明已经记下，到这时才告诉您智能体原本会选哪个：

```text
four-loops: Your answer is kept: Nothing is wrapped, until she chooses another gift.
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
```

应用可能把这则通知折叠成一行，所以 Claude 会在最后一条消息里，就您答过的每一个重述一遍。倘若那条理由让您改了主意，告诉 Claude，它会重新打开对话框。

若您不想在两者之中选一个：

- **两个结局都不对**：键入 `neither`，后面写明应当怎样，例如 `neither, ask her when she takes it out`（都不对，她取出时问她）。它会连同您的话一起记下。
- **想给某个结局添几句话，或者想问点什么**：直接键入，例如 `the first, she took them out`（第一个，她已经取出来了）。对话框一概不记：由 Claude 来读，若足以定夺这个提问，它便替您记下，与[在交谈中](#在交谈中回答)一样。若您先前已亲自答过，而非经由智能体，它便改为重新打开对话框，由您来选。
- **没看懂案例**：直说便是。Claude 会换一个更小的案例再问。
- **这个案例今天无关紧要**：选 `Not now`。提问仍待回答，什么也不妨碍。
- **今天够了**：关掉对话框。Claude 就此打住，其余的提问等着就是。

<details><summary>对话框写着 <code>four-loops did not put this question</code></summary>

它的钩子<sup>[📚](../lexicon.md#钩子 "hook")</sup>在这个会话里没有运行，您选什么都不会记下。请在项目根目录启动 Claude Code，或者[把项目更新到新版](update-what-init-gave.md)，或者在终端回答。

</details>

## 在终端回答

在您自己的终端里运行检查给出的命令。`four-loops question show` 打印等候您的每个提问，各附名字和命令：

```console
$ cd '/home/me/groceries' && four-loops question answer gift-taken-out

About Basket, from claim GiftIsItsOwn, asked on 2026-12-22.

Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the
chocolates out of the basket. She goes to the checkout. You choose what becomes of a gift whose item has been
taken out.

1. Nothing is wrapped, until she chooses another gift. She pays for nothing that she took out, but she has one more
thing to do.
   The entry would then say: "A basket whose gift is taken out has no gift, until another is chosen."

2. The chocolates are still the gift, and she pays to have them wrapped. She has nothing to do, but she pays to wrap
what she will not get.
   The entry would then say: "The gift in a basket stays when its item is taken out."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, she took them out

Your answer is kept. The recommendation was 1: Somebody who takes an item out of the basket expects not to pay for it in any way.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
>
```

此处各结局有编号，您的话写在编号之后。每个结局下面那一句，是 *Basket* 的词条从此会写的话。若那条理由让您改了主意，再键入另一个回答，否则按 Enter。`not yet` 让提问继续等着；在第一个提示符处只按 Enter，什么都不会变。

<details><summary>检查的最后一行给出两条命令</summary>

还有一份词条也在等候。请按次序运行：关于那份词条的提问先于 `four-loops accept`，因为您的回答可能改动您将要认可<sup>[📚](../lexicon.md#认可 "accept")</sup>的文字。即便您答的是 `not yet`，也照样接着运行第二条。

</details>

## 在交谈中回答

告诉智能体：“One. She took them out.”（选一。她已经把它们取出来了。）它替您记下，连同您的话，并告诉您它以为您选的是哪个结局、原先推荐的是哪个、理由何在：

```console
$ four-loops question answer gift-taken-out --choice 1 --words "She took them out."
Tell the owner this in your last message:

Your answer is kept: Nothing is wrapped, until she chooses another gift. Your words: "She took them out."
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
...
```

若它会错了意，或者那条理由让您改了主意，说出来便是，当时说、日后说都行。它不会为此等着，而是接着问下一个提问。

<details><summary>检查说某个提问 <code>was answered through an agent</code></summary>

若您的回答引出一句话，您认可时自会看到，别无他事。若引不出，譬如答了 `neither`，便再没有别处会让您看到这个以您的名义给出的回答。所以检查请您确认：

```console
awaiting the owner: question: gift-taken-out was answered through an agent
```

`/open-questions` 会重新提出那个提问，并附上已记下的回答：选同一个结局，或键入 `neither`，您的话会随之保留。或者在终端运行 `four-loops question answer gift-taken-out`，再答一次。

</details>

## 让回答落到实处

告诉智能体继续，或告诉它您已作答。回答本身不改动任何词条，接下来怎样，取决于您选了什么：

```mermaid
flowchart TD
  Q["您回答提问"] -->|"某个结局"| S{"这个结局给词条添句子吗？"}
  Q -->|"neither"| W["您自己的话说明接下来怎样"]
  S -->|"是"| P["智能体把句子写进词条的提议"]
  S -->|"否"| C["智能体改动代码或论断"]
  P --> A["您在原处读到它，然后认可"]
```

命令会说明是其中哪一种；若是在对话框里答的，则由 Claude 告诉您：

```console
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  A basket whose gift is taken out has no gift, until another is chosen.

`four-loops check` keeps a note until an entry holds it.
```

[认可提议](change-what-a-concept-means.md)时，您会再读一遍那句话。您的回答随那次认可一同提交。

## 另见

- [提问](../reference/questions.md)：文件、各种回答，以及如何撤回一个提问。
- [提出论断](state-a-claim.md)：这个提问的由来。

<!-- translates 7a62ff96a0101baaa9e808be103529203e4e9596 -->
