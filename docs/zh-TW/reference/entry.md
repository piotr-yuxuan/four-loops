# 概念的詞條

詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>用負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>的話，說明專案中的一個想法作何用途。它就是概念<sup>[📚](../lexicon.md#概念 "concept")</sup>資料夾裡的 `CONCEPT.md` 檔案；概念的資料夾放在[設定](settings.md)中 `concepts` 所指定的資料夾之下，深淺不限。詞條用尋常的 Markdown 寫成，分列於固定的節標題之下，人可以手寫，程式也可以讀取。不設前置資料（front matter）。

誰都可以[提議](acceptance.md)新詞條，也可以提議改動已有的詞條；能認可<sup>[📚](../lexicon.md#認可 "accept")</sup>的，只有負責人。four-loops 依據詞條為代理人產生什麼，[概念的詞彙頁](page.md)中有圖；詞條有什麼用，見[一個想法，一個名字](../why/one-idea-one-name.md)。

下面是一份完整的詞條：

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

第一個有內容的行是標題，也就是概念的名字。同一專案裡，沒有兩個概念同名；只有大小寫不同，也算同名。

| 節 | 內容 | |
|---|---|---|
| Purpose（用途） | 概念用來做什麼 | 必需 |
| Operational principle（運作原理） | 講它如何運作的故事 | 必需 |
| State（狀態） | 它記住什麼 | 必需 |
| Actions（動作） | 它可能發生什麼 | 必需 |
| Words to use（要用的詞） | 每個清單項目寫一個詞或片語，有助於理解的，附上它在此處的含義 | 可以省略 |
| Words to avoid（要避開的詞） | 每個清單項目寫一個詞或片語，附上該改說什麼 | 可以省略 |
| What it is not（它不是什麼） | 讀者可能把它誤認作什麼 | 必需 |
| Done here and nowhere else（只在此處做的事） | 其他概念都不做的事 | 必需 |
| Generic over（通用於） | 概念若作用於某些項目，寫明是哪些項目 | 可以省略 |

各節次序不限，每節只出現一次，且有內容。節標題照上表的英文書寫，放在 `##` 之後，大小寫也須相同。其他標題，不論哪一層，一概不認：節之下不再分節。一行若只寫著某個節的名字，別無他物，便不算上面那一節的文字，而是寫錯了的節標題，例如 `**State**` 或 `##State`；寫在清單項目裡，如 `* state`，或寫在圍欄程式碼區塊裡，則算文字。

## 詞

清單項目以行首的 `- ` 或 `* ` 開頭，其後縮排的各行也屬於它。其中的強調符號和程式碼符號一概去掉。清單項目之下，不再有清單項目。

每個清單項目寫一個詞或一個片語，到第一個半形冒號為止：用字母、數字和空格，詞的內部還可以有連字號、撇號、點或底線，外面可以加雙引號。其他符號，沒有哪個名字會含有，所以一概拒絕；檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>會指出第一個這樣的符號。像 *I/O* 這樣的詞，照名字裡的寫法，寫作 `- io`；兩個詞，如 *result, status*，便分作兩個清單項目：

```console
error: entry: src/order/CONCEPT.md:29: "result, status" holds "," where no name can: write it as a name would, or give each word its own bullet, with what to say of it after a colon
```

**要用的詞**，寫法有二：

| 清單項目 | 含義 |
|---|---|
| `- order` | 用 *order* |
| `- payment: what was paid for an order, which is final` | 用 *payment*；第一個冒號之後的全部內容，便是它在此處的含義 |

**要避開的詞**，寫法有四：

| 清單項目 | 含義 |
|---|---|
| `- purchase: say order` | 改說 *order* |
| `- status: say payment, once the order is paid` | 改說 *payment*，並附說明，即第一個半形逗號之後的內容 |
| `- rule: a claim is to be broken, not obeyed` | 沒有可替代的詞，寫的是避開它的原因 |
| `- layer` | 沒有可替代的詞，也沒有要補充的話 |

## 句子

句中各詞若在詞條裡依次相連，個個完整，大小寫相同，這個句子便算在詞條之中。換行、強調符號和程式碼符號一概不計。因此，上面的詞條裡有 `An order is paid once`（一張訂單只付一次錢），也有 `After an order is placed`（下單之後），卻沒有 `paid once on`。

## 詞條有什麼不對

[`four-loops check`](commands.md#check) 讀取每一份詞條，把其中的不對之處一次全部列出，各附行號：

| 不對之處 | 所列的行 |
|---|---|
| 全文沒有標題，或標題為空 | 第一行 |
| 第一節之前有文字 | 該文字所在的行 |
| 某個節標題不在上列之中 | 該節標題所在的行 |
| 某一節出現兩次 | 第二次出現的行 |
| 某一節沒有內容 | 該節標題所在的行 |
| 缺少某個必需的節 | 標題所在的行 |
| 某行只寫著節的名字，卻不是節標題 | 該行 |
| 列出詞的節裡，某行不屬於任何清單項目，或在清單項目之內又另起清單項目 | 該行 |
| 某個清單項目無法解讀：沒有詞，含有名字裡不會有的符號，或冒號、逗號之後空無一物 | 該清單項目所在的行 |

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:1: no section "What it is not"
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
claims: none
walls: 4 files and 6 imports read, 1 file in no concept's folder: src/main.rs
failed: 2 errors
```

## 首次提議的概念

資料夾裡若有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md`，也算概念的資料夾。詞條照提議的文字檢查，論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup> `CONCEPT.proposed.als` 也是如此。負責人[認可](acceptance.md)之後，提議便成為詞條。

<!-- translates 07f067d8adc8bc935c9d9136e986ac0771f1b63c -->
