# 給已有概念的專案新增概念

照此做完，您的專案便多了一份您認可<sup>[📚](../lexicon.md#認可 "accept")</sup>的[詞條](../reference/entry.md)，每個代理人都能在 `AGENTS.md` 的詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>裡找到它那一行。專案已有概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，而其中一個想法還沒有詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>時，用得著本篇。若專案一個概念也沒有，請先[找出專案的概念](find-a-projects-concepts.md)；若要改動已有的概念，請看[改變概念的含義](change-what-a-concept-means.md)。

範例是 `groceries`，它已有 *Basket*（購物籃）和 *Order*（訂單）的詞條。您認可它們已有些時日，如今想讓程式知道家裡已經有了什麼。

## 說出想法的名字

在專案根目錄啟動 Claude Code，鍵入命令時，一併說出想法的名字和用途：

> /concept-design Pantry：家裡已有什麼，免得重複買，也免得漏買

專案無須再次執行 `four-loops init`。代理人找得到已有的詞條，所以不會再問您整個專案有哪些詞。它會讀這些詞條，也讀涉及家中存貨的程式碼；從前的代理人或許在那裡留下過 `InventoryService` 或 `StockManager`。

## 評斷案例

在[代理人向您提出的每個案例](find-a-projects-concepts.md#一次評斷一個案例)裡，選出合您本意的結局<sup>[📚](../lexicon.md#結局 "ending")</sup>。案例一次一個，先來的是落在新想法與其他想法邊界<sup>[📚](../lexicon.md#邊界 "edge")</sup>上的：訂單送達時，儲藏櫃是自動收下其中的商品，還是等有人放好了才算？

代理人在新資料夾 `src/groceries/pantry/` 裡寫下一份提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>：`CONCEPT.proposed.md`；若有句子可以拿來檢驗，另有 `CONCEPT.proposed.als`。在 Clojure 裡，*Shopping list* 這類兩個詞的概念，資料夾是 `shopping_list/`，命名空間則是 `groceries.shopping-list`。您的回答改動到哪份詞條，它就在哪份旁邊也寫一份提議。您認可過的詞條，在您開口之前，一份也不會變。

## 在終端機認可

檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>的最後一行給出一道命令，請執行它，一如[初次那一席談的收尾](find-a-projects-concepts.md#在終端機收尾)：

```console
$ four-loops check
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

隨後執行它印出的那一行 `git` 命令。`AGENTS.md` 的詞彙頁裡，*Pantry*（儲藏櫃）那一行原先只有名字，如今說明了它的用途，代理人可以動手寫它的程式碼了。

## 或者自己寫詞條

在新資料夾裡寫一份 `CONCEPT.md`，先執行 `four-loops page`，再執行 `four-loops accept`。[概念的詞條](../reference/entry.md)給出一份完整的，可以照著起頭，並列出必需的各節。

## 另見

- [把既有程式碼歸到概念之下](bring-existing-code-under-its-concepts.md)：專案裡若已有這個新想法的程式碼。
- [什麼將會穿牆](../reference/walls.md#將會穿牆的匯入)：您點頭之前須修復的匯入。

<!-- translates c3ab876c580f77ab521befeab7ace7abf4a646fe -->
