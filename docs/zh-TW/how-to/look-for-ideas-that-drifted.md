# 尋找漂移的想法

照此做完，您便知道專案的程式碼在哪裡背離了詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>的含義，而名字上全看不出來：一個想法兩個名字，兩個想法共用一個名字，或者某個想法哪份詞條也沒有寫到。詞條已有定論的，當即修復；至多五個提問，留待您來回答。本篇只在有事時用得著：

- 某樣東西之外，又添了同類的第二樣，譬如自用的購物籃之外，又有了兩人共用的；
- 遷移剛剛結束，其間新舊程式碼曾並存過；
- 您讀著程式碼或程式的訊息，已認不出詞條裡的那些想法。

不要養成習慣：若當作例行公事，這樣通讀一遍所得無幾，不過是些輔助函式和重複的行。若只想知道哪些名字用了某個詞，`four-loops ask <word>` 立時可答。four-loops 只讀 Rust、Python 和 Clojure 裡的名字，所以程式碼須用其中一種寫成；程式碼要與詞條對照，所以專案還須有詞條。若還沒有，請先[找出專案的概念](find-a-projects-concepts.md)。

範例是 `groceries`，原本只有一個購物籃，最近才可以兩人共用。代理人唯恐弄壞原有的 `Basket`，便在旁邊另寫了 `BasketV2`：沒有哪個詞用錯，也沒有誰穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>，可是同一個想法，如今有了兩個型別。

## 啟動

提交您的工作，在專案根目錄啟動 Claude Code，鍵入：

```text
/reader-of-meaning
```

專案若設定得早，那時還沒有這個技能，Claude Code 便不認識，`four-loops init` 會[補上](update-what-init-gave.md)。

工作階段自會做下去，您不必守著。一個代理人尋找，另一個專駁前者的發現：

```mermaid
flowchart TD
  L["一個代理人讀詞條和所有名字，列出發現"] --> A{"另一個代理人逐一反駁。站得住腳嗎？"}
  A -->|"否"| D["捨去"]
  A -->|"是"| E{"詞條是否已說明哪個對？"}
  E -->|"是"| M["工作階段修復程式碼"]
  E -->|"否"| Q["向您提問，至多五個"]
```

<details><summary>兩個代理人讀什麼，代價幾何</summary>

第一個先讀全部詞條，再讀頂層名字的清單；這份清單，您也可以自己印出來：

```console
$ four-loops ask
...
src/groceries/basket/__init__.py:12 class Basket Basket
src/groceries/order/shared_shopping.py:9 class BasketV2 Order
...
```

程式碼它輕易不打開，只看名字可疑之處，以及有所決定的型別。第二個拿到這些發現，依據程式碼來反駁。專案越大，代價越高，究竟多少，至今尚未測量。

</details>

## 看看修好了什麼

提交之前，請讀 `git diff`。哪些是沒有問您便修復的，工作階段會告訴您；唯有詞條已經說明哪個對，它才這樣做。若要改的不只寥寥數行，它便只說該做什麼。

## 回答

工作階段點出的提問，請在 Claude 自己的對話方塊裡逐個回答，何時回答都隨您。每個提問都是一個小案例，有兩種結局<sup>[📚](../lexicon.md#結局 "ending")</sup>。也可能一個都沒有，那也很好：

```text
/open-questions
```

如何作答，如何改在終端機作答，都見[回答提問](answer-a-question.md)。回答若改動詞條，詞條便等候您的認可<sup>[📚](../lexicon.md#認可 "accept")</sup>；若只涉及程式碼，便由代理人照您所說改好。

## 另見

- [命名建議](../reference/advice.md)：代理人用到一個詞，會讀到什麼說明；還有全部名字的清單。
- [改變概念的含義](change-what-a-concept-means.md)：若回答改動了詞條。

<!-- translates ffcd6bfa2bbc4de5610951bef807779a7a8ac682 -->
