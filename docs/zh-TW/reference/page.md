# 詞彙頁

代理人動筆之前，詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>先把專案的詞告知每一個代理人。它在專案根目錄的 `AGENTS.md` 裡，程式代理人在工作階段開始時會讀這個檔案；也可以在[另一個檔案](#在另一個檔案裡)裡。`four-loops page` 依據各份[詞條](entry.md)寫出它，同時寫出另外兩樣東西：

```mermaid
flowchart LR
  entry["每個概念的<br/>CONCEPT.md"]
  entry -->|"寫成一行"| page["詞彙頁，<br/>在 AGENTS.md 裡"]
  entry -->|"整份匯入"| folder["CLAUDE.md，<br/>在詞條旁邊"]
  entry -->|"依其資料夾"| walls["牆，供<br/>import-linter 使用"]
  page --> every["每個代理人，<br/>一啟動便讀到"]
  folder --> there["在那裡開啟<br/>檔案的代理人"]
  walls --> server["沒有 four-loops<br/>的伺服器"]
```

[供 import-linter 使用的牆](walls.md#沒有-four-loops-的伺服器上的牆)只用於 Python 專案。

`four-loops check` 把每一樣與 `four-loops page` 會寫出的內容相比。誰也不手動編輯詞彙頁。[沒有牆的專案](#沒有牆的專案的詞彙頁)只得到詞彙頁一樣。

| 想知道 | 閱讀 |
|---|---|
| 詞彙頁在哪個檔案裡、哪兩個標記之間 | [詞彙頁的位置](#詞彙頁的位置) |
| 它吩咐代理人做什麼 | [開頭](#開頭)，以及[沒有牆的專案的詞彙頁](#沒有牆的專案的詞彙頁) |
| 它怎樣說一個概念 | [概念的一行](#概念的一行)，以及[僅為提議的概念的一行](#僅為提議的概念的一行) |
| 概念資料夾裡的 `CLAUDE.md` 有什麼內容 | [資料夾的檔案](#資料夾的檔案) |
| `check` 何時認為它們脫節 | [脫節](#脫節) |

## 詞彙頁的位置

詞彙頁夾在兩個標記<sup>[📚](../lexicon.md#標記 "marker")</sup>之間，每個標記獨佔一行：

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
...
<!-- /four-loops:page -->
```

開頭的標記，是以 `<!-- four-loops:page` 起頭的一行，後面寫什麼都可以。結尾的標記，就是 `<!-- /four-loops:page -->` 這一行。

| `AGENTS.md` | `four-loops page` 做什麼 |
|---|---|
| 含有一對標記 | 在原處寫入詞彙頁，連標記在內；其餘每個位元組都保持原樣 |
| 不含標記 | 在末尾加上詞彙頁，前面空一行 |
| 不存在 | 建立它，其中只有詞彙頁 |
| 是連結，指向專案內的另一個檔案 | 在那個檔案裡照此辦理，連結保留 |
| 是連結，指向專案之外，或指向不存在之處 | 什麼也不寫，因為連結所指的內容，別的專案可能也在讀；`check` 報錯，直到有一個檔案取代連結 |
| 只有一個標記而缺另一個，或有不止一對 | 什麼也不寫，並指出位置不當的標記在哪一行；`check` 報錯 |

### 在另一個檔案裡

[設定](settings.md)可以為詞彙頁指定另一個檔案，例如 `page = "CLAUDE.local.md"`：Claude Code 會讀它，各人則自行把它留在 git 之外。上表就 `AGENTS.md` 所說的一切，這時便適用於那個檔案。four-loops 把詞彙頁寫在那裡，在 `AGENTS.md` 裡什麼也不寫；[`init`](template.md) 也不在 `CLAUDE.md` 裡加上對它的匯入：誰指定了這個檔案，誰就負責讓代理人讀到它。

從前的詞彙頁留在 `AGENTS.md` 裡的內容，會使檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>報錯，因為代理人仍會繼續讀它，卻再也沒有什麼會重寫它：

```text
error: page: AGENTS.md still holds a page, while four-loops.toml names CLAUDE.local.md for it: take out all that stands from one marker to the other, which agents go on reading
```

檢查只在 `AGENTS.md` 裡尋找這種內容。設定從前指定過的檔案裡若還留有詞彙頁，要由您自己刪去。

### 何時什麼也不寫

只要有一份 `CONCEPT.md` 無法解讀，`four-loops page` 就什麼也不寫，並說明它錯在哪裡。這時 `check` 仍比對其他各行，唯獨不比對那個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的一行；也仍比對各資料夾的檔案，唯獨不比對它的。

## 開頭

詞彙頁一開頭，便說明代理人該如何對待這些詞：

- 每個詞，都依它在這裡的含義使用；
- 往程式碼裡添東西之前，先找已經裝著這個想法的概念；
- 用一個詞給型別或函式命名之前，先[問它是什麼意思](advice.md#詢問)；
- 守住[牆](walls.md)；
- 要改動詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，就提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，不可逕自改動；已有提議的，接著它往下寫；
- 每次提交之前，執行 `four-loops check`。

其中寫出的資料夾，即同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>的資料夾和共用值的資料夾，取自[設定](settings.md)。最後一句 `The concepts, each with its folder:`（各概念，連同其資料夾），只有後面跟著至少一行時才會出現。

## 沒有牆的專案的詞彙頁

[設定](settings.md)若沒有為牆<sup>[📚](../lexicon.md#牆 "wall")</sup>指定資料夾，詞條旁邊便沒有程式碼。詞彙頁於是不提程式碼該放在哪裡；只由某個概念來做、別的概念都不做的事，寫在 `Done by it alone:`（只由它來做）之後。一個專案的詞條若在 `docs/words/` 之下，整個詞彙頁便是這樣：

```markdown
<!-- four-loops:page: written by `four-loops page` from the CONCEPT.md files; edit those, not this -->
## The words of this project

Each word below names one idea of this project. Its entry, the `CONCEPT.md` in the folder named beside it, says
what it means.

- Use each word for what it means here, in names, comments and conversation. For a word to avoid, say what
  stands beside it.
- Before you name a type or a function after one of them, or change what it does, read its entry.
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
- Where `four-loops` is installed, `four-loops ask <word>` says what a word means here and which names hold it.
- Only whoever answers for the words, whom `docs/words/README.md` names, changes an entry. To propose a change, write
  the whole new text to `CONCEPT.proposed.md` in the same folder, and tell them. Where such a file is there
  already, go on from it.

The words, each with the folder of its entry:

- **Pantry** (`docs/words/pantry/`): know what is at home, so that nothing is bought twice. Avoid: stock (say pantry). Done by it alone: deciding what is at home.
<!-- /four-loops:page -->
```

four-loops 不寫那個 `README.md`，它是專案自己的檔案：[指南](../how-to/take-the-words-alone.md)給出一份供您抄用，缺了它，`check` 會以附註指出。詞條旁邊也不寫 `CLAUDE.md`，因為沒有代理人在那個資料夾裡工作。

## 概念的一行

開頭之後，每個有 `CONCEPT.md` 的概念各佔一行，依資料夾排序：

```markdown
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: transaction (say payment), purchase (say order), status (say payment, once the order is paid). Done only there: deciding whether an order is paid.
```

| 部分 | 來自 |
|---|---|
| 名字 | 詞條的標題 |
| 資料夾 | 詞條所在之處，從專案的根算起 |
| 用途 | *Purpose* 的第一個句子，到第一個後面是空格或文末的句點、問號或驚嘆號為止，但 `e.g.` 或 `i.e.` 的句點不算 |
| `Avoid:` | *Words to avoid*，按其次序；沒有時略去 |
| `Done only there:` | *Done here and nowhere else*，全文 |

各段文字都寫在一行之內。其首字母改為小寫，除非第一個單字裡另有大寫字母，例如 `SQL`。

要避開的詞之後，用括號寫明該改說什麼，再寫附帶的說明，詞條給出哪樣便寫哪樣：`purchase (say order)`、`status (say payment, once the order is paid)`、`rule (a claim is to be broken, not obeyed)`，或者只有 `layer`。

## 僅為提議的概念的一行

資料夾裡有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md` 的概念，排在所有其他概念之後，也依資料夾排序。它的一行給出名字和資料夾，好讓提議等候期間，沒有人給這個想法另取一個名字，或另找一個地方：

```markdown
- **Refund** (`src/refund/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.
```

這一行不提那段文字說了什麼，因為那還不是負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>的話。提議在，這一行才在：請把詞彙頁連同它所寫出的提議一併提交，[`accept` 給出的那一行](acceptance.md#accept)便是這樣做的；刪去一份提議之後，請執行 `four-loops page`。某份複製（clone）下來的儲存庫若有詞彙頁而沒有那份提議，`check` 便報錯。改動已有詞條的提議，在認可<sup>[📚](../lexicon.md#認可 "accept")</sup>之前，不會使詞彙頁有任何改變。

## 資料夾的檔案

每個概念資料夾裡的 `CLAUDE.md` 都匯入詞條，代理人在那裡開啟檔案時，便得到詞條的全文；僅為提議的概念還沒有這個檔案。沒有這個檔案時，`four-loops page` 寫出一份，共兩行，一行是註解，說明由誰所寫，一行是匯入：

```markdown
<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in CONCEPT.md. -->
@CONCEPT.md
```

`CLAUDE.md` 若是人寫的，其文字保留。其中只要有一行恰為 `@CONCEPT.md`，別無他物，它便是相符的；缺了這一行，`four-loops page` 會在末尾加上。

`CLAUDE.md` 若是連結，或位於本身是連結的資料夾之下，則絕不替換，連結所指的內容也絕不寫入。它若缺了那一行，`four-loops page` 什麼也不寫，`check` 則報錯並指出那個連結，直到有一個檔案或資料夾取代它：

```text
error: page: src/order/CLAUDE.md is a link, and it lacks what four-loops needs there. Put a file or a folder in its place
```

## 脫節

`four-loops check` 逐行比對詞彙頁：

- 開頭、標記和各行的次序，必須與 `four-loops page` 會寫出的相同；
- 每個概念的一行也必須相同：與之不同，或者缺了，或者概念已經不在而這一行還留著，都是脫節。

```text
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
```

git 若忽略該檔案，這兩行便都不提提交。

詞條在等候負責人的概念，不論它是新的、僅為提議、就地改動過，還是已經不在，都可能使自己的一行和資料夾的檔案脫節。所有這樣的檔案合為一則附註，不使檢查失敗；但提議無法解讀的概念，[還談不上等候誰](acceptance.md#概念的狀況)。其他任何脫節都是錯誤，由 `four-loops page` 修復。概念在等候時，手動改過的一行與等候中的一行，無從分辨，因為儲存下來的只有已認可文字的指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>。

`check` 只要有一行指出某個連結，`four-loops page` 就不寫這些檔案中的任何一個，不論其他各行說什麼，直到有一個檔案或資料夾取代連結。

<!-- translates 68d73d39d2d1a3d027b6dde0632c7d080192d654 -->
