# 帶人進入專案

照此做完，從未見過這個專案的人，程式碼還沒讀多少，便說得出每個想法有何用途，一處改動該放在哪裡。請留出一個上午。您若負責一個有[詞條](../reference/entry.md)的專案，想請人參與，或者請人接手，本篇便是為您寫的。[代理人](#代理人)用不著這些：它自己會讀詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>。

```mermaid
sequenceDiagram
  actor You as 您
  actor Them as 新人
  participant Entries as 詞條
  You->>Entries: 整理詞條：four-loops check
  Them->>Entries: 逐份閱讀，半小時
  Them->>You: 用自己的話複述每個用途
  You->>Them: 每個想法，問兩個邊界案例
  Them->>You: 由哪個想法回答，隨後怎樣
  Them->>Entries: 把絆住自己的地方寫成提議
```

## 1. 整理詞條

文字若已不算數，只會把新人教錯：

```console
$ four-loops check
...
passed; nothing awaits the owner
```

若有什麼在等您，先認可<sup>[📚](../lexicon.md#認可 "accept")</sup>或婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>。詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>與程式碼也可能早已不符，卻無人察覺：請逐份自問，程式如今還這樣做嗎？若已不然，便[改變概念的含義](change-what-a-concept-means.md)。

## 2. 請對方依此次序閱讀

1. **詞彙頁**，在 `AGENTS.md` 裡：每個想法一行，一分鐘便看盡整個專案。
2. **每份詞條**，即 `CONCEPT.md`，從別的詞條提到的那些讀起。八份合計約 1,400 個英文單字。
3. **各個同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，專案有牆<sup>[📚](../lexicon.md#牆 "wall")</sup>時才有，只看檔名。在 `src/groceries/syncs/` 裡，名為 `paying_empties_it.py` 的檔案說的是：訂單付了款，購物籃便清空。

請對方把靠猜的詞一一記下，別的程式碼暫且不要開啟。

## 3. 請對方複述

請對方不看原文，把想法逐個說來：倘若沒有它，程式便不能再替人做什麼？留心聽三件事：

| 聽到什麼 | 說明什麼 |
|---|---|
| 用途，只是換了說法 | 對方懂了 |
| 程式存了什麼：「訂單就是一筆帶日期的記錄」 | 對方讀了 *State*（狀態），漏了 *Purpose*（用途）：把這個想法怎樣運作，即 *Operational principle*（運作原理）一節，講給對方聽 |
| 確有其事，卻沒有哪份詞條提到 | 詞條漏寫了：記下來，留給第 5 步 |

## 4. 拿案例來問

讀過總覺得是懂了，拿案例一問，便見分曉。每個想法取兩個，一個在界內，一個恰在界外，都從詞條的 *What it is not*（它不是什麼）一節裡找。以替人買菜的那個程式為例：

> Ada 付款時網路斷了，便又按了一次按鈕。晚上她來查付了多少錢，會讀到什麼，由哪個想法來回答？

> Ada 的購物籃裡有一盒牛奶，她又把上星期買的照樣再買一遍，其中也有牛奶。她會看到幾盒，由哪個想法來決定？

<details><summary>怎樣才算答對</summary>

- 第一個由 *Order*（訂單）回答：只付了一次，因為一張訂單只付一次錢。「由 *Basket*（購物籃）回答」是常見的錯，寫出 `CartTransaction` 的，正是這個錯。
- 第二個由 *Basket* 回答：兩盒，因為上星期的商品會併入籃中已有的。

</details>

若是答錯了，而詞條裡明明寫著，便一同把那個句子讀一遍。若兩種回答都說得通，便是碰上了專案從未決定過的事：把它寫成[提問](answer-a-question.md)。

## 5. 留下絆住對方的地方

您早已視而不見的，新人看得見，但也只在頭一兩天。請對方每絆住一處，便寫成一份提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，放在詞條旁邊，即 `CONCEPT.proposed.md`。認可與否，由您決定：

```console
$ four-loops accept
```

想拿同樣的事去問陌生的代理人，隨時可用技能 `/cold-reader`。

## 6. 給對方第一處改動

選一處牽涉兩個想法的改動，趁對方還沒開啟編輯器，先問：每一部分該放進哪個資料夾，兩者之間又該寫什麼？對方可以用兩道命令自行查驗：

```console
$ four-loops ask result
$ four-loops check
```

第一道查一個詞在這裡是什麼意思，哪些名字用了它；第二道查有沒有匯入從一個想法穿到另一個。

## 移交專案

- **用詞換了人負責，卻沒有哪個檔案會自己說出是誰**。認可的記錄裡有日期和您的話，名字則在帶來這份記錄的提交裡。如今由誰負責，請寫在 `AGENTS.md` 裡；若[只用詞語](take-the-words-alone.md)，便寫在詞條旁邊的 `README.md` 裡。
- **請新的負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>走一遍第 2 步到第 4 步，再親手改一個句子**，改得再小也行，改完便認可。從未親手鍵入過 `yes` 的人，總會把這些文字當作您的。
- **待答的提問<sup>[📚](../lexicon.md#提問 "question")</sup>，留著不答**。那些都是您沒有決定的事：`four-loops question show` 會一一列出，不附推薦。

## 代理人

- **工作階段一開始，它便讀詞彙頁**，前提是它讀 `AGENTS.md`，或者讀匯入了 `AGENTS.md` 的 `CLAUDE.md`。
- **在 Claude Code 裡，它一開啟某個想法資料夾裡的檔案，便得到整份詞條**，但須用編輯器內建的工具，經由 shell 開啟則沒有；它的子代理人 `Explore` 和 `Plan` 不讀專案的指示，由[掛鉤](../reference/hook.md)把詞彙頁交給它們。若只用詞語，這兩樣都沒有。
- **別的代理人**，一句話便可交代：*閱讀 `AGENTS.md`，為任何東西命名之前，先執行 `four-loops ask <word>`*。

<!-- translates b9b64e8aaaef7f207e02904eaf579aa150308b87 -->
