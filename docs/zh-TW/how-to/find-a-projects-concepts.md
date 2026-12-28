# 找出專案的概念

與程式代理人一席談罷，您的專案便有了幾份[詞條](../reference/entry.md)，每個想法一份，都等著您點頭。這一席談約需一小時。專案還沒有詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，便用得著本篇，不論是新開的，還是早已堆滿了程式碼。

三種情形，另有專篇：

- **專案已有詞條，只缺一份**：[新增概念](add-a-concept.md)。
- **專案已有術語表**，例如 `docs/concepts.md`：先讀下文這一席談，再[把術語表變成詞條](turn-a-glossary-into-entries.md)，那裡說明您的情形有何不同。
- **程式碼由不得您依概念<sup>[📚](../lexicon.md#概念 "concept")</sup>編排**，譬如工作中與人共用的專案：[只用詞語](take-the-words-alone.md)。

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
  Agent->>Readers: 每份詞條，僅此而已
  Readers->>Agent: 各自讀出的意思
  You->>T: four-loops accept
  T->>You: 每份詞條，等您答 yes 或 no
```

範例是 `groceries`，一個 Python 小程式，替一家人買菜。程式碼大半出自代理人之手，裡面有哪些想法，還沒有人說過。

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## 開始之前

先在專案根目錄，備好 four-loops 所需的東西。若已有 `four-loops.toml`，這一步便是做過了，請直接開談。您原有的檔案，這道命令一個也不取代：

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

Rust 專案則用 `four-loops init rust`，Clojure 專案用 `four-loops init clojure`。[它給出的內容](../reference/template.md)裡有設定，寫明概念將放在何處；還有這一席談用到的兩個技能：`concept-design` 主持，`cold-reader` 通讀所得的結果。請用 `init` 印出的那一行加入 git，然後提交。

專案若已有程式碼，`init` 還會說明為概念選了哪些資料夾。程式碼放在哪裡，您的專案若自有規矩，請先把這件事定下來，做法見[在分層的專案裡](in-a-project-cut-into-layers.md)。

## 開談

在專案根目錄啟動 Claude Code，鍵入 `/concept-design`。代理人先看專案裡有沒有哪一處寫明了自己的想法。若沒有，它便不再往下讀，轉而問您：

> 往下看之前，先請教一句：這個專案替人做了什麼，用哪五到十個詞說得出來？每個詞一行，寫下詞和用途。若您想先看我的，請直說。

## 憑記憶作答

想到什麼便寫什麼，不要開啟程式碼。您漏掉了什麼，在哪裡猶豫，對代理人都與寫下的一樣有用：

> - basket（購物籃）：我正打算買的東西
> - pantry（儲藏櫃）：家裡已有的東西，免得我重複買
> - checkout（收銀台）：我付款的地方，也是出岔子的地方
> - shopping（採購）：以上全部

先問後讀，為的是讓您先聽見自己的話，而不是程式碼漂移<sup>[📚](../lexicon.md#漂移 "drift")</sup>之後的那些說法。

## 看那張表

代理人讀過文件和程式碼裡的名字，便交來一張表。表中每一列，只須自問一句：倘若程式不再做這件事，您會若有所失嗎？

| 概念 | 用途 | 資料夾 | 收攏了什麼 |
|---|---|---|---|
| Basket（購物籃） | 裝著正打算買的東西，所付即所見 | `src/groceries/basket/` | `cart.py` 的 `Cart` 和 `CartManager`，`offers.py` 的 `TrolleyV2`，`api.py` 的 `ShoppingBagDTO` |
| Order（訂單） | 買什麼、付了多少，一次定下 | `src/groceries/order/` | `checkout.py` 的 `Checkout`，`api.py` 的 `PurchaseStatus` |
| Pantry（儲藏櫃） | 知道家裡已有什麼，免得重複買，也免得漏買 | `src/groceries/pantry/` | `stock.py`，`api.py` 的 `InventoryService` |

- **若並無所失，它就不是概念**。請直說。
- **某一列的意思，您若用自己的話說不出來，也請直說**：代理人須另找更好的說法。

表的下方，代理人說明哪裡沒有依您的說法：

> 您說的 *checkout*，在程式碼裡指的是螢幕上的一個頁面，所以下了單、付了款的，我提議叫 *order*。*Shopping* 不另立詞條：說到它，無非是裝滿購物籃和付款，而這兩件事，兩份詞條都已寫到。

<details><summary>您有測試會列出或計量原始碼檔案</summary>

代理人把提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>寫進表中的資料夾，也就是您的原始碼檔案之間，隨後執行專案自己的檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>。不是程式碼的檔案，這樣的測試可能不肯接受。代理人便讓它依名字略過這幾個檔案，此外一個也不略過，並且告訴您。

</details>

## 一次評斷一個案例

請選合乎您本意的結局<sup>[📚](../lexicon.md#結局 "ending")</sup>。詞條寫得如何，代理人並不問您，只問詞條懸而未決的案例，一次一個，至多七個，都在 Claude 自己的選擇對話方塊裡：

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

您的意思是，凡是有人選過的東西，都不許憑空消失。回答先行記下，到這時您才讀到代理人原本會推薦什麼：

```text
four-loops: Your answer is kept: Three cartons and the loaf: last week's items join those that are there.
The recommendation was: Three cartons and the loaf: last week's items join those that are there.
Its reason: One carton too many is seen and taken out; one that vanished is noticed at breakfast.
To change your answer, say so.
```

代理人隨即把句子寫進提議，再提出下一個案例。別的答法也行得通：

- **用自己的話**，像對同事說話那樣：「加進去吧，多了我自己會拿出來。」代理人替您記下，您的話也一併留存（[回答提問](answer-a-question.md)）。
- **答「都不對」，並說明應當怎樣**。缺了哪個想法，往往就此露面。
- **答「我沒看懂」**。代理人便另找一個更小的案例來。
- **答「今天就到這裡」**。已經定奪的都在提議裡，下次再鍵入 `/concept-design`，便從那裡接著談。

## 在終端機收尾

請讀代理人的最後一則訊息：您的回答改動了什麼，哪些句子出自它手、並非您的話，哪些事只有您能做，都寫在那裡。在此之前，它已借技能 `cold-reader`，請另外四個代理人讀過每份詞條，此外什麼也不給看。兩個說出自己讀到的意思，兩個專找不可能同時為真的句子。凡是程式碼或您自己的話足以定奪的，代理人都已改好；其餘的，也已問過您。

只有您能做的，便是執行檢查最後一行給出的命令；若不只一道，請依次序：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
awaiting the owner: acceptance: Order has a proposal: src/groceries/order/CONCEPT.proposed.als, src/groceries/order/CONCEPT.proposed.md
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 3 await the owner: `cd '/home/me/groceries' && four-loops accept`
```

其中某份詞條若還有待答的提問，您的[回答](answer-a-question.md)仍可能改動文字，所以那一行會先給出回答提問的命令，然後才是這一道。

請親自執行。概念逐個顯示，每顯示一個，便問您 `yes` 還是 `no`：

- **評斷詞條**。詞條排在最後，全文俱在，用的是平常的話。答 `yes`，便是說其中的句子正是您的本意。代理人說明是自己寫的那些，請讀得最仔細：沒有人拿來問過您。
- **詞條上方或許有論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，您不必讀**。論斷用 Alloy 寫成，那是給程式用的語言；每條都複述詞條的一個句子，寫在那個句子下面。論斷上方有一行，說明是否成立。若有一條不成立，什麼也別鍵入，請代理人把案例講給您聽。

最後，執行命令末尾印出的那一行 `git` 命令，您點的頭才留得下來。

## 接下來

- **專案若已有程式碼**，程式碼如今便要搬到概念之下，[一次一個](bring-existing-code-under-its-concepts.md)。
- **若是新專案**，便可交代第一件工作：代理人在 `AGENTS.md` 裡找得到您的用詞。
- **日後若某個想法變了**，請[改變概念的含義](change-what-a-concept-means.md)，或者只為那個概念再次啟動 `/concept-design`。

<!-- translates bb49f38fca578f17e17bb1c1032fdafa53caf0b5 -->
