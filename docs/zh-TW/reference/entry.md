# 概念的詞條

詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>用負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>的話，說明專案中一個想法的用途。它是概念<sup>[📚](../lexicon.md#概念 "concept")</sup>資料夾裡的檔案 `CONCEPT.md`，該資料夾位於[設定](settings.md)中 `concepts` 所指名的資料夾之下，深淺不限。它是尋常的 Markdown，置於固定的節標題之下，因此人可以手寫，程式可以讀取。沒有前置資料（front matter）。

誰都可以[提議](acceptance.md)一份詞條，或提議改動它；只有負責人能認可<sup>[📚](../lexicon.md#認可 "accept")</sup>。four-loops 由它為代理人生成什麼，[概念的詞彙頁](page.md)中有圖；它有什麼用途，見[一個想法，一個名字](../why/one-idea-one-name.md)。

這是一份完整的詞條：

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what was paid for it, and when.
An order is paid once.

## State

- For each order: its items, when it was placed and, once it is paid, its payment.

## Actions

- place (items): a new order for these items waits to be paid.
- pay (order, payment): the order is paid, with this payment.

## Words to use

- order
- payment

## Words to avoid

- purchase: say order
- transaction: say payment
- status: say payment, once the order is paid

## What it is not

What somebody is still choosing, nor the delivery of what they bought.

## Done here and nowhere else

Deciding whether an order is paid.
```

## 名字和各節

標題，即第一個有內容的行，是概念的名字。同一專案的兩個概念絕不同名，大小寫不論。

| 節 | 內容 | |
|---|---|---|
| Purpose（用途） | 概念用來做什麼 | 必需 |
| Operational principle（運作原理） | 展示它如何起作用的故事 | 必需 |
| State（狀態） | 它記住什麼 | 必需 |
| Actions（動作） | 它可能發生什麼 | 必需 |
| Words to use（要用的詞） | 每個清單項目一個詞或片語，有助理解時附上它在此處的含義 | 可以省略 |
| Words to avoid（要避開的詞） | 每個清單項目一個詞或片語，附上改說什麼 | 可以省略 |
| What it is not（它不是什麼） | 讀者可能把它誤認作什麼 | 必需 |
| Done here and nowhere else（只在此處做的事） | 其他概念都不做的事 | 必需 |
| Generic over（通用於） | 概念若作用於某些項目，是哪些項目 | 可以省略 |

各節次序不限。每節只出現一次，且有內容。節標題照上表的英文書寫，置於 `##` 之後，大小寫也須一致。其他任何標題一概不認，不論層級：節沒有自己的小節。某行若只有一個節的名字而別無他物，便不是上方那一節的文字，而是寫錯的節標題，例如 `**State**` 或 `##State`。在清單項目裡，如 `* state`，以及在圍欄程式碼區塊裡，它則是文字。

## 詞

清單項目在行首以 `- ` 或 `* ` 開頭，並延續到其後縮排的各行。其中的強調符號和程式碼符號會去掉。清單項目沒有自己的子項目。

每個清單項目給出一個詞或一個片語，到其第一個半形冒號為止：字母、數字和空格，詞的內部還可以有連字號、撇號、點或底線。它可以放在雙引號之間。其他任何符號一概拒絕，因為永遠不會找到含有它的名字；檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>所發現的結果會指名第一個這樣的符號。像 *I/O* 這樣的詞，照名字裡的寫法來寫，即 `- io`；兩個詞，如 *result, status*，便是兩個清單項目：

```console
error: entry: src/order/CONCEPT.md:29: "result, status" holds "," where no name can: write it as a name would, or give each word its own bullet, with what to say of it after a colon
```

**要用的詞**，採用下列形式之一：

| 清單項目 | 含義 |
|---|---|
| `- order` | 用 *order* |
| `- payment: what was paid for an order, which is final` | 用 *payment*，它在此處的含義是第一個冒號之後的全部內容 |

**要避開的詞**，採用下列形式之一：

| 清單項目 | 含義 |
|---|---|
| `- purchase: say order` | 改說 *order* |
| `- status: say payment, once the order is paid` | 改說 *payment*，並附說明，即第一個半形逗號之後的內容 |
| `- rule: a claim is to be broken, not obeyed` | 沒有什麼替代它，這裡寫的是避開它的原因 |
| `- layer` | 沒有什麼替代它，也沒有什麼要補充 |

## 句子

一個句子的各詞若在詞條中依次相連、完整無缺、大小寫相同，該句子便在詞條之中。換行、強調符號和程式碼符號一概不計。因此 `An order is paid once`（一張訂單只付一次錢）在上面的詞條之中，`After an order is placed`（下單之後）也在，而 `paid once on` 不在。

## 詞條有什麼不對

[`four-loops check`](commands.md#check) 讀取每一份詞條，把其中不對之處一次全部給出，各附行號：

| 不對之處 | 所給的行 |
|---|---|
| 文字沒有標題，或標題為空 | 第一行 |
| 第一節之前有文字 | 該文字所在的行 |
| 某個節標題不在上列之中 | 該節標題所在的行 |
| 某一節出現兩次 | 第二次出現的行 |
| 某一節沒有內容 | 其節標題所在的行 |
| 缺少某個必需的節 | 標題所在的行 |
| 某行只有一個節的名字，卻不是節標題 | 該行 |
| 在列出詞的節裡，某行不在任何清單項目中，或在一個清單項目之內另起一個清單項目 | 該行 |
| 某個清單項目無法解讀：沒有詞，有名字不會含有的符號，或冒號、逗號之後空無一物 | 該清單項目所在的行 |

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:1: no section "What it is not"
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
claims: none
walls: 4 files and 6 imports read, 1 file in no concept's folder: src/main.rs
failed: 2 errors
```

## 首次提議的概念

資料夾裡有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md`，也是一個概念的資料夾。它的詞條按提議檢查，它的論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup> `CONCEPT.proposed.als` 也是如此。負責人[認可](acceptance.md)之後，它便成為詞條。

<!-- translates 07f067d8adc8bc935c9d9136e986ac0771f1b63c -->
