# 帶人進入專案

照此做完，一個從未見過這個專案的人，還沒讀多少程式碼，便說得出其中每個想法的用途，也說得出一處改動該放在哪裡。請留出一個上午。本篇寫給這樣的人：負責一個有[詞條](../reference/entry.md)的專案，想請別人參與，或者接手。[代理人](#代理人)用不著這些：它自己會讀詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>。

```mermaid
sequenceDiagram
  actor You as 您
  actor Them as 新人
  participant Entries as 詞條
  You->>Entries: 整理詞條：four-loops check
  Them->>Entries: 逐份閱讀，半小時
  Them->>You: 用自己的話複述每個用途
  You->>Them: 每個想法的邊界上，兩個案例
  Them->>You: 由哪個想法回答，隨後怎樣
  Them->>Entries: 把絆住自己的地方寫成提議
```

## 1. 整理詞條

一段已經不算數的文字，只會教給新人錯誤的東西：

```console
$ four-loops check
...
passed; nothing awaits the owner
```

若有什麼在等候您，先認可<sup>[📚](../lexicon.md#認可 "accept")</sup>或婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>。詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>也可能不知不覺便與程式碼不符了：請就每一份自問，程式是否仍然這樣做；若已不然，便[改變概念的含義](change-what-a-concept-means.md)。

## 2. 請對方依此次序閱讀

1. **詞彙頁**，在 `AGENTS.md` 裡：每個想法一行，一分鐘便看盡整個專案。
2. **每份詞條**，即 `CONCEPT.md`，從別的詞條提到的那些讀起。八份合計約 1,400 個英文單字。
3. **各個同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，專案有牆<sup>[📚](../lexicon.md#牆 "wall")</sup>時才有，只看檔名。在 `src/groceries/syncs/` 裡，名為 `paying_empties_it.py` 的檔案說的是：訂單付了款，購物籃便清空。

請對方記下每個須靠猜的詞，眼下先別開啟其他程式碼。

## 3. 請對方複述

就每個想法，請對方不看原文，說出倘若沒有它，程式便不再能替人做什麼。留心聽兩件事：

| 您聽到的 | 它說明什麼 |
|---|---|
| 用途，換了說法 | 對方懂了 |
| 程式存了什麼：「訂單就是一筆帶日期的記錄」 | 對方讀了 *State*（狀態），漏了 *Purpose*（用途）：把它的故事，即 *Operational principle*（運作原理），講給對方聽 |
| 一件確實如此、卻沒有詞條提到的事 | 詞條缺了它：記下來，留給第 5 步 |

## 4. 拿案例來問

讀過總覺得是懂了，拿案例一問，便見分曉。每個想法取兩個，一個在其內，一個恰在其外，都從詞條的 *What it is not*（它不是什麼）一節裡找。以替人買菜的那個程式為例：

> Ada 付款時網路斷了，於是她又按了一次按鈕。晚上，她問自己付了多少。她會讀到什麼，由哪個想法來回答？

> Ada 的購物籃裡有一盒牛奶，她又把上星期買過的再買一遍，其中也有牛奶。她會看到幾盒，由哪個想法來決定？

<details><summary>該期待怎樣的回答</summary>

- 第一個由 *Order*（訂單）回答：付款一次，因為一張訂單只付一次錢。「由 *Basket*（購物籃）回答」是常見的錯，寫出 `CartTransaction` 的，正是這個錯。
- 第二個由 *Basket* 回答：兩盒，因為上星期的商品會併入籃中已有的。

</details>

若回答錯了，而詞條確實說過，便一起讀那個句子。若兩種回答都說得通，您便找到了一件專案從未決定過的事：把它寫成[提問](answer-a-question.md)。

## 5. 留下絆住對方的地方

您早已視而不見的，新人看得見，但也只在頭一兩天。請對方把每一處絆腳寫成提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，放在詞條旁邊，即 `CONCEPT.proposed.md`。然後由您認可，或者不認可：

```console
$ four-loops accept
```

技能 `/cold-reader` 隨時可以向陌生的代理人問同樣的事。

## 6. 給對方第一處改動

選一處牽涉兩個想法的改動，在對方開啟編輯器之前先問：每一部分該放進哪個資料夾，兩者之間又該寫什麼？對方可以用兩道命令自行查驗：

```console
$ four-loops ask result
$ four-loops check
```

第一道說出一個詞在這裡是什麼意思，有哪些名字用了它。第二道說出是否有匯入從一個想法穿到了另一個。

## 移交專案

- **為用詞負責的人換了，而沒有哪個檔案會自動說出是誰**。認可的記錄裡有日期和您的話；名字在帶來這份記錄的提交裡。請寫明如今是誰，寫在 `AGENTS.md` 裡；若[只用詞語](take-the-words-alone.md)，便寫在詞條旁邊的 `README.md` 裡。
- **請新的負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>走一遍第 2 步到第 4 步，再親手改一個句子**，多小都行，並且認可它。從未親手鍵入過 `yes` 的人，總會把這些文字當作您的。
- **待答的提問<sup>[📚](../lexicon.md#提問 "question")</sup>，留著不答**。那是您沒有作出的決定：`four-loops question show` 會把它們列出來，不附推薦。

## 代理人

- **工作階段一開始，它便讀詞彙頁**，前提是它讀 `AGENTS.md`，或者讀一份匯入了它的 `CLAUDE.md`。
- **在 Claude Code 裡，它會得到整份詞條**，只要它開啟某個想法資料夾裡的檔案時，用的是編輯器內建的工具，而不是 shell；它的子代理人 `Explore` 和 `Plan` 不讀專案的指示，詞彙頁由[掛鉤](../reference/hook.md)交給它們。若只用詞語，這兩樣都沒有。
- **別的代理人**，一句話便可交代：*閱讀 `AGENTS.md`，為任何東西命名之前，先執行 `four-loops ask <word>`*。

<!-- translates 9fd8281f0f9a1738de0342ab1d4af2be405b7513 -->
