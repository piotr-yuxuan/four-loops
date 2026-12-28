# 找出專案的概念

與程式代理人一席談罷，您的專案便有了幾份[詞條](../reference/entry.md)，每個想法一份，都等著您點頭。這一席談約需一小時。專案還沒有詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>時，用得著本篇，不論它是新的，還是早已堆滿了程式碼。

有三種情形，另有專篇：

- **專案已有詞條，只缺一份**：[新增概念](add-a-concept.md)。
- **專案已有術語表**，例如 `docs/concepts.md`：先讀下文這一席談，再[把術語表變成詞條](turn-a-glossary-into-entries.md)，那裡說明您的情形有何不同。
- **您無法依概念<sup>[📚](../lexicon.md#概念 "concept")</sup>編排它的程式碼**，譬如工作中與人共用的專案：[只用詞語](take-the-words-alone.md)。

各司其職如下：

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 代理人
  participant Readers as 另外四個代理人
  participant T as 您的終端機
  You->>Agent: 憑記憶寫下五到十個詞
  Agent->>Agent: 閱讀文件和程式碼
  Agent->>You: 一張概念小表
  loop 至多七個案例
    Agent->>You: 一個案例，兩種結局
    You->>Agent: 應當怎樣
  end
  Agent->>Readers: 每份詞條，別無其他
  Readers->>Agent: 它們讀出的意思
  You->>T: four-loops accept
  T->>You: 每份詞條，等您答 yes 或 no
```

範例是一個 Python 小程式 `groceries`，它替一家人買菜。程式碼大半出自代理人之手，至於它有哪些想法，還沒有人說過。

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## 開始之前

在專案根目錄，把 four-loops 所需的東西交給專案。若已有 `four-loops.toml`，這一步便已做過，請直接開談。這道命令不會取代您的任何檔案：

```console
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
completed: AGENTS.md
...
created: four-loops.toml
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

Rust 專案則用 `four-loops init rust`，Clojure 專案用 `four-loops init clojure`。在[它給出的內容](../reference/template.md)裡，有寫明概念將放在何處的設定，還有這一席談用到的兩個技能：`concept-design` 主持，`cold-reader` 閱讀所得的結果。用 `init` 印出的那一行把它們加入 git，然後提交。

若專案既有程式碼，`init` 還會說明它為概念選了哪些資料夾。若您的專案對程式碼放在哪裡自有規矩，請先把這件事定下來：[在分層的專案裡](in-a-project-cut-into-layers.md)說明了做法。

## 開談

在專案根目錄啟動 Claude Code，鍵入 `/concept-design`。代理人先看專案是否在某處陳述過自己的想法。若沒有，它便不再往下讀，轉而問您：

> 在我繼續往下看之前，請問：哪五到十個詞，說得出這個專案替人做了什麼？每個詞一行，寫下詞和它的用途。若您想先看我的，請直說。

## 憑記憶作答

想到什麼便寫什麼，不要開啟程式碼。您漏掉了什麼，在哪裡猶豫，對代理人都與寫下的一樣有用：

> - basket（購物籃）：我正打算買的東西
> - pantry（儲藏櫃）：家裡已有的東西，免得我重複買
> - checkout（收銀台）：我付款的地方，也是出岔子的地方
> - shopping（採購）：以上全部

它先問後讀，是為了讓您先聽見自己的話，而不是程式碼漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>之後的那些說法。

## 看那張表

代理人讀過文件和程式碼裡的名字，會帶著一張表回來。對表中每一列只問一件事：倘若程式不再做它，您會若有所失嗎？

| 概念 | 用途 | 資料夾 | 它收攏了什麼 |
|---|---|---|---|
| Basket（購物籃） | 裝著某人正打算買的東西，使其所付即所見 | `src/groceries/basket/` | `cart.py` 的 `Cart` 和 `CartManager`，`offers.py` 的 `TrolleyV2`，`api.py` 的 `ShoppingBagDTO` |
| Order（訂單） | 某人買什麼、付了多少，一次定下 | `src/groceries/order/` | `checkout.py` 的 `Checkout`，`api.py` 的 `PurchaseStatus` |
| Pantry（儲藏櫃） | 知道家裡已有什麼，免得重複買，也免得漏買 | `src/groceries/pantry/` | `stock.py`，`api.py` 的 `InventoryService` |

- **若並無所失，它就不是概念**。請說出來。
- **若您無法用自己的話說出某一列的意思，也請說出來**：代理人須另找更好的說法。

表的下方，代理人說明它在哪裡沒有照您的話做：

> 您說了 *checkout*。程式碼用它稱呼螢幕上的一個頁面，所以我提議用 *order* 來指下了單、付了款的東西。*Shopping* 沒有自己的詞條：說到它，無非是裝滿購物籃和付款，而這兩件事，兩份詞條都已寫到。

<details><summary>您有一個測試，會列出或計量原始碼檔案</summary>

代理人把提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>寫進表中的資料夾，也就是您的原始碼檔案之間，隨後執行專案自己的檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>。這樣的測試，可能不接受不是程式碼的檔案。代理人便會讓它按名字略過這幾個檔案，此外一個也不略過，並且告訴您。

</details>

## 一次評斷一個案例

選出合您本意的結局<sup>[📚](../lexicon.md#結局 "ending")</sup>。代理人不問您覺得詞條寫得如何，只問詞條懸而未決的案例，一次一個，至多七個，都在 Claude 自己的選擇對話方塊裡：

```text
Ada puts a carton of milk in her basket. Last week she bought two cartons of milk and a loaf. She presses the button that buys last week's shopping again, then looks at her basket. You choose what becomes of what was there.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Three cartons and the loaf: last week's items join those that are there.
    Nothing that she chose is lost, but she may have to take a carton out.
  Two cartons and the loaf: last week's items take the place of those that are there.
    She has last week's shopping and no more, but the carton that she had chosen is gone.
```

在這裡，您的意思是：凡是有人選過的東西，都不許憑空消失。您的回答已經記下，到這時您才讀到代理人原本會推薦什麼：

```text
four-loops: Your answer is kept: Three cartons and the loaf: last week's items join those that are there.
The recommendation was: Three cartons and the loaf: last week's items join those that are there.
Its reason: One carton too many is seen and taken out; one that vanished is noticed at breakfast.
To change your answer, say so.
```

代理人隨即把句子寫進提議，再提出下一個案例。別的答法也行得通：

- **用自己的話**，像對同事說話那樣：「加進去吧，多了我自己會拿出來。」代理人替您記下，連同您的話（[回答提問](answer-a-question.md)）。
- **答「都不對」，並說明應當怎樣**。缺了哪個想法，往往就此露面。
- **答「我沒看懂」**。代理人回去另找一個更小的案例。
- **答「今天就到這裡」**。已經定奪的都在提議裡，下次再鍵入 `/concept-design`，便從那裡接著談。

## 在終端機收尾

讀代理人的最後一則訊息：它說明您的回答改動了什麼，哪些句子出自它而不是您，以及哪些事只有您能做。在此之前，它已借技能 `cold-reader`，把每份詞條交給另外四個代理人讀過，它們除此之外什麼也看不到。兩個說出自己讀到的意思，兩個尋找不可能同時為真的句子。凡是程式碼或您自己的話足以定奪的，代理人都已改好；其餘的，它已問過您。

只有您能做的，便是檢查最後一行給出的那一道或那幾道命令，請按次序：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
awaiting the owner: acceptance: Order has a proposal: src/groceries/order/CONCEPT.proposed.als, src/groceries/order/CONCEPT.proposed.md
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 3 await the owner: `cd '/home/me/groceries' && four-loops accept`
```

若關於其中某份詞條還有待答的提問，那一行會先給出回答提問的命令，然後才是這一道：您的[回答](answer-a-question.md)仍可能改動文字。

請親自執行它。它逐一顯示各個概念，每次都問您 `yes` 還是 `no`：

- **評斷詞條**。它排在最後，全文俱在，用的是平常的話。您的 `yes` 表示，其中的句子正是您的本意。代理人稱為它自己寫的那些，請讀得最仔細：沒有人就它們問過您。
- **詞條上方或許有論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，您不必讀**。它們用 Alloy 寫成，那是給程式用的語言；每條論斷都寫在它所複述的那個句子下面。論斷上方有一行，說明它們是否成立。若它說某一條不成立，什麼也別鍵入，請代理人把案例講給您聽。

最後，執行命令末尾印出的那一行 `git` 命令，您點的頭才留得下來。

## 接下來

- **專案若既有程式碼**，程式碼如今便要搬到概念之下，[一次一個](bring-existing-code-under-its-concepts.md)。
- **若是新專案**，便可交代第一件工作：代理人在 `AGENTS.md` 裡找得到您的用詞。
- **日後若某個想法變了**，請[改變概念的含義](change-what-a-concept-means.md)，或者只為那個概念再次啟動 `/concept-design`。

<!-- translates bb49f38fca578f17e17bb1c1032fdafa53caf0b5 -->
