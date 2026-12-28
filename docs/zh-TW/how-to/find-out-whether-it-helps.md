# 弄清它是否有用

照此做完，您便能依據專案裡實際發生的事，知道 four-loops 的哪些部分在那裡有用，哪些只是佔地方，以及該改什麼。用了幾個星期，手裡卻只有一個印象，這時便用得著本篇。其間 four-loops 一直記著紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>，其中幾行，要請您來評斷。別的專案裡有何發現，見[它帶來什麼](../why/what-it-brings.md)。

範例是 `groceries`，一個 Python 專案，有概念<sup>[📚](../lexicon.md#概念 "concept")</sup>已滿三個星期。

## 閱讀紀事

在終端機執行這道命令，在儲存庫裡的哪個位置都行：

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open
words: 21 asked
claims: 3 broken, 2 holding again; since they broke, 2 had the question answered, 2 the entry accepted
questions: 4 asked, 3 answered, 0 withdrawn, 1 open; 2 of 3 took the recommendation, 1 after seeing it
entries: 2 accepted, 1 declined
walls: 1 crossed, 1 mended
...
72  2026-12-21T16:40:12Z  remark given  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py
74  2026-12-21T16:45:31Z  remark kept  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py
```

- **開頭的每一行，是工具的一個部分**：先是那個部分說了多少次話，後是結果如何。
- **其下是最近二十個事件**，各有編號。提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>的那一行先寫出名字，接著在括號裡寫出它所含的詞，以及對這個詞有話要說的概念。這裡缺了 73 號：它只說明曾就那則提醒問過代理人，清單便把它略去了。

<details><summary>紀事裡沒有提醒，或者許多提醒一直未了</summary>

沒有什麼需要啟動：每當有事發生，每道命令和 Claude Code 的掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>就會添上一行。紀事放在 git 自己的資料夾裡，即 `.git/four-loops/journal.jsonl`，所以它從不提交，別人也都沒有。

但 Claude Code 須在兩個時刻呼叫掛鉤：代理人寫下一個名字之後，以及它那一輪結束之時。由更早的 four-loops 設定的專案，會缺其中一個，或者兩個都缺；它的紀事便沒有提醒，或者始終不知道提醒的下文。請再次執行 `init`，語言仍用您當初給的那個。它補上缺少的，別的一概不改：

```console
$ four-loops init python
...
completed: .claude/settings.json
...
```

請啟動新的 Claude Code 工作階段，掛鉤才會生效。

</details>

## 向每個部分問一句話

所謂提醒，是代理人剛寫下一個名字時，就其中某個詞得到的說明。`remarks:` 那一行統計每則提醒的下文，尚未了結的稱為 *open*（未了結），例如這一輪仍在繼續時：

```mermaid
flowchart TD
  G["given（已給出）：告訴代理人，這個詞在這裡是什麼意思"] --> E{"一輪結束時，那個名字怎樣了？"}
  E -->|"不在了"| M["mended（已改正）"]
  E -->|"還在，代理人也說了原因"| K["kept（已保留）"]
  E -->|"還在，沒有原因"| A["問代理人一次：改名，或說明為何保留"]
  A -->|"它改了名"| M
  A -->|"它說了原因"| K
  A -->|"兩樣都沒做"| U["unanswered（未答覆）"]
```

- **提醒：代理人改正那個名字了嗎**？這裡十五個名字中有七個，已不在提醒當初找到它們的地方。多半是因提醒而改的，但紀事說不出一個名字為何消失：也許是檔案搬動了，也許是別人刪去了名字。保留下來的五個並非失敗：代理人給出了原因，原因是否站得住腳，您在[下文](#讀一讀名字為何保留)便可看到。為某個名字給過原因之後，若又寫下同一個名字，便再計一次保留。*unanswered*（未答覆）若很多，說明代理人沒有聽進去，便結束了一輪。
- **詞語：代理人命名之前，會先問嗎**？詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>要它們這樣做。若這個數字一直是 0，便是沒有問。
- **論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>：Alloy 說了「不」，之後可有什麼改變**？一條論斷被推翻，要您回答了它的提問，或者認可<sup>[📚](../lexicon.md#認可 "accept")</sup>了詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>的新文字，才算有價值。若推翻之後毫無下文，它便只是雜訊，或者仍在等候。
- **提問：您是在選擇，還是只在附和**？若您每次都照推薦來選，而且越來越常在看過推薦之後才改，那麼作決定的就不再是您了。請少要一些提問，多問您更在意的事。
- **牆<sup>[📚](../lexicon.md#牆 "wall")</sup>：穿牆之處修復了嗎**？若一處穿牆出現之後又消失，那便是有個代理人得知了自己的程式碼該放在哪裡。

一個部分若處處是 0，它已讓您付出了代價，即使只是詞彙頁上的一行，而至今什麼也沒有給您。

## 標註幾個事件

從清單裡挑幾則提醒，到檔案裡看看那個名字，再按編號逐一標註。計數說的是提醒之後發生了什麼。提醒對不對，只有您知道，因為錯的提醒，代理人也很可能照辦：

```console
$ four-loops journal mark 72 wrong "The shop sends a cart, and we name it as it does."
72  2026-12-21T16:40:12Z  remark given  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py  wrong: The shop sends a cart, and we name it as it does.
```

寫 `right`（對）或 `wrong`（錯）就夠了；後面的話，是留給幾個星期之後的您看的。標錯了？再標一次便是：以最後一次為準。這件事，代理人不能代勞。

十個標註，勝過一百個毫無標註的事件。標註之後，每個部分的那一行末尾會寫出它們：

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open; you marked 10: 8 right, 2 wrong
...
```

## 讀一讀名字為何保留

請從紀事的檔案裡列出原因，因為 `four-loops journal` 不顯示原因，而且只列到二十個事件為止。檔案的每一行是一個事件，行末的 `said` 便是原因：

```console
$ grep . "$(git rev-parse --git-common-dir)/four-loops/journal.jsonl" | grep -n '"remark kept"'
...
74:{"at":"2026-12-21T16:45:31Z","what":"remark kept",...,"name":"CartItemDTO","word":"cart","concept":"Basket","said":"The shop calls it so."}
```

開頭的數字是事件的編號，標註時用的就是它。把 `"remark kept"` 換成 `"remark given"`，同一道命令便會列出每一則提醒，最早的也在內，各附代理人當時得到的說明。

## 據此行事

- **關於某個詞的提醒一錯再錯**。詞條要避開的，是專案用得著的詞。請代理人提議一份詞條，[去掉這個詞](change-what-a-concept-means.md)，或者加一則說明，寫清楚它何時用得對。
- **名字一再保留，原因總是同一個**，上面的命令看得出來。這個原因應當寫進詞條，每個代理人都會讀到它。
- **論斷被推翻，卻毫無下文**。用 `four-loops check` 看看什麼在等候，然後[回答提問](answer-a-question.md)。
- **某個部分從來沒有用**。那就不要它：概念不必有論斷，詞條也可以一個詞都不避開。

## 另見

- [紀事](../reference/journal.md)：各種事件，以及每個計數究竟包括什麼。
- [命名建議](../reference/advice.md#一輪結束時)：代理人在一輪結束時會被問到什麼。

<!-- translates 4b2867fea7f7f2e96022405b1dfbbafda35e8e8e -->
