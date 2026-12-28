# 詞彙頁

代理人動筆之前，詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>先把專案的詞告知每一個代理人。詞彙頁寫在專案根目錄的 `AGENTS.md` 裡，工作階段一開始，程式代理人便讀這個檔案；也可以寫在[另一個檔案](#在另一個檔案裡)裡。`four-loops page` 依據各份[詞條](entry.md)寫成詞彙頁，同時寫出另外兩樣東西：

```mermaid
flowchart LR
  entry["每個概念的<br/>CONCEPT.md"]
  entry -->|"寫成一行"| page["詞彙頁，<br/>在 AGENTS.md 裡"]
  entry -->|"整份匯入"| folder["CLAUDE.md，<br/>在詞條旁邊"]
  entry -->|"依資料夾"| walls["牆，供<br/>import-linter 使用"]
  page --> every["每個代理人，<br/>一啟動便讀到"]
  folder --> there["在那裡開啟<br/>檔案的代理人"]
  walls --> server["沒有 four-loops<br/>的伺服器"]
```

[供 import-linter 使用的牆](walls.md#沒有-four-loops-的伺服器上的牆)只用於 Python 專案。

`four-loops check` 逐樣核對，看是否與 `four-loops page` 所要寫的相同。詞彙頁從不手動編輯。[沒有牆的專案](#沒有牆的專案的詞彙頁)只有詞彙頁這一樣。

| 想知道 | 閱讀 |
|---|---|
| 詞彙頁在哪個檔案裡、哪兩個標記之間 | [詞彙頁的位置](#詞彙頁的位置) |
| 它吩咐代理人做什麼 | [開頭](#開頭)，以及[沒有牆的專案的詞彙頁](#沒有牆的專案的詞彙頁) |
| 它怎樣介紹概念 | [概念的一行](#概念的一行)，以及[尚在提議的概念，那一行怎麼寫](#尚在提議的概念那一行怎麼寫) |
| 概念資料夾裡的 `CLAUDE.md` 寫些什麼 | [概念資料夾裡的 CLAUDE.md](#概念資料夾裡的-claudemd) |
| `check` 何時判為脫節 | [脫節](#脫節) |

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
| 含有一對標記 | 在原處寫入詞彙頁，連標記在內；其餘內容，一個位元組也不動 |
| 不含標記 | 在末尾加上詞彙頁，前面空一行 |
| 不存在 | 新建該檔案，只寫詞彙頁 |
| 是連結，指向專案內的另一個檔案 | 在那個檔案裡照此辦理，連結保留 |
| 是連結，指向專案之外，或無所指 | 連結所指的內容，別的專案可能也在讀，所以什麼也不寫；`check` 報錯，直到連結換成檔案為止 |
| 只有一個標記，缺了另一個，或標記不止一對 | 什麼也不寫，並指出放錯位置的標記在哪一行；`check` 報錯 |

### 在另一個檔案裡

[設定](settings.md)可以為詞彙頁另行指定檔案，例如 `page = "CLAUDE.local.md"`：這個檔案 Claude Code 會讀，各人則不把它交給 git。上表對 `AGENTS.md` 所說的一切，這時都適用於那個檔案。four-loops 把詞彙頁寫在那裡，`AGENTS.md` 裡什麼也不寫；[`init`](template.md) 也不會在 `CLAUDE.md` 裡匯入它：誰指定了這個檔案，誰就負責讓代理人讀到它。

從前的詞彙頁若在 `AGENTS.md` 裡留有殘文，代理人照舊會讀，卻再沒有誰來重寫，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>因此報錯：

```text
error: page: AGENTS.md still holds a page, while four-loops.toml names CLAUDE.local.md for it: take out all that stands from one marker to the other, which agents go on reading
```

檢查只在 `AGENTS.md` 裡找這種殘文。設定從前指定過的檔案裡若還留著詞彙頁，要由您自己刪去。

### 什麼時候不寫

只要有一份 `CONCEPT.md` 無法解讀，`four-loops page` 就什麼也不寫，只說明錯在哪裡。這時 `check` 照樣比對各行和各資料夾的檔案，唯獨略過那個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的一行和它資料夾裡的檔案。

## 開頭

詞彙頁一開頭，便說明代理人該如何對待這些詞：

- 每個詞，都依它在這裡的含義使用；
- 往程式碼裡添東西之前，先找出已含有這個想法的概念；
- 用一個詞給型別或函式命名之前，先[問它是什麼意思](advice.md#詢問)；
- 守住[牆](walls.md)；
- 要改詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，只提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，不逕自動手；已有提議的，接著往下寫；
- 每次提交之前，執行 `four-loops check`。

其中寫到的兩個資料夾，一個放同步<sup>[📚](../lexicon.md#同步 "synchronization")</sup>，一個放共用的值，都取自[設定](settings.md)。最後一句 `The concepts, each with its folder:`（各概念，連同其資料夾），後面至少跟著一行時才會出現。

## 沒有牆的專案的詞彙頁

[設定](settings.md)若沒有為牆<sup>[📚](../lexicon.md#牆 "wall")</sup>指定資料夾，詞條旁邊便沒有程式碼，詞彙頁也就不提程式碼該放在哪裡；只歸某個概念做、別的概念都不做的事，寫在 `Done by it alone:`（只由它來做）之後。詞條若放在 `docs/words/` 之下，詞彙頁的全文便是這樣：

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

那個 `README.md` 是專案自己的檔案，four-loops 不寫：[指南](../how-to/take-the-words-alone.md)裡有一份可供抄用；若是缺了，`check` 會以附註指出。沒有代理人在詞條的資料夾裡工作，所以詞條旁邊也不寫 `CLAUDE.md`。

## 概念的一行

開頭之後，每個有 `CONCEPT.md` 的概念各佔一行，依資料夾排序：

```markdown
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: transaction (say payment), purchase (say order), status (say payment, once the order is paid). Done only there: deciding whether an order is paid.
```

| 部分 | 取自 |
|---|---|
| 名字 | 詞條的標題 |
| 資料夾 | 詞條所在之處，從專案根目錄算起 |
| 用途 | *Purpose* 的第一個句子：句點、問號或驚嘆號之後是空格或文末，句子便到此為止；`e.g.` 和 `i.e.` 的句點不算 |
| `Avoid:` | *Words to avoid*，次序照舊；沒有則略去 |
| `Done only there:` | *Done here and nowhere else*，全文 |

各段文字都併入一行，首字母改為小寫；第一個單字裡若另有大寫字母，例如 `SQL`，則不改。

要避開的詞之後，用括號寫明該改說什麼，再寫附帶的說明，詞條給出哪樣便寫哪樣：`purchase (say order)`、`status (say payment, once the order is paid)`、`rule (a claim is to be broken, not obeyed)`，或者只有 `layer`。

## 尚在提議的概念，那一行怎麼寫

概念的資料夾裡若有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md`，這個概念便排在其他所有概念之後，彼此也依資料夾排序。這一行寫出名字和資料夾，免得提議等候期間，有人給這個想法另取名字，或另找地方：

```markdown
- **Refund** (`src/refund/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.
```

提議的文字還不是負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>的話，所以這一行不提它說了什麼。提議在，這一行才在：請把詞彙頁連同其中寫到的提議一併提交，[`accept` 給出的那一行](acceptance.md#accept)便是這樣做的；刪去提議之後，請執行 `four-loops page`。複製（clone）下來的儲存庫若有詞彙頁而沒有那份提議，`check` 便報錯。提議若是改動已有的詞條，認可<sup>[📚](../lexicon.md#認可 "accept")</sup>之前，詞彙頁毫無變化。

## 概念資料夾裡的 CLAUDE.md

每個概念資料夾裡的 `CLAUDE.md` 都匯入詞條，代理人一在那裡開啟檔案，便得到詞條的全文；僅為提議的概念還沒有這個檔案。若沒有 `CLAUDE.md`，`four-loops page` 便寫一份，共兩行：一行註解，說明是誰寫的；一行匯入：

```markdown
<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in CONCEPT.md. -->
@CONCEPT.md
```

`CLAUDE.md` 若是人寫的，原文保留。其中只要有一行是 `@CONCEPT.md`，別無他物，便算相符；缺了這一行，`four-loops page` 會在末尾補上。

`CLAUDE.md` 若是連結，或上面有哪一層資料夾是連結，便絕不替換，也絕不改寫連結所指的內容。這時若缺了那一行，`four-loops page` 什麼也不寫，`check` 則報錯並指出那個連結，直到它換成檔案或資料夾為止：

```text
error: page: src/order/CLAUDE.md is a link, and it lacks what four-loops needs there. Put a file or a folder in its place
```

## 脫節

`four-loops check` 逐行比對詞彙頁：

- 開頭、標記和各行的次序，必須與 `four-loops page` 所要寫的相同；
- 每個概念的一行也須如此：內容有出入，整行缺失，或概念已經不在而這一行還留著，都是脫節。

```text
error: page: AGENTS.md is out of step with the entries: run `four-loops page`, then commit what it writes
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
```

git 若忽略該檔案，這兩行便都不說提交的事。

詞條若在等候負責人，不論是新寫的、僅為提議、就地改動過，還是已經不在，該概念的一行和資料夾裡的檔案都可能脫節。這樣的檔案無論多少，合為一則附註，檢查並不因此失敗；但提議若無法解讀，[還談不上等候誰](acceptance.md#概念的狀況)。其餘的脫節都是錯誤，由 `four-loops page` 修復。保存下來的只有已認可文字的指紋<sup>[📚](../lexicon.md#指紋 "digest")</sup>，所以概念在等候時，手動改過的一行與等候中的一行，無從分辨。

`check` 只要有一行指出某個連結，不論其他各行說什麼，這些檔案 `four-loops page` 一個也不寫，直到連結換成檔案或資料夾為止。

<!-- translates 68d73d39d2d1a3d027b6dde0632c7d080192d654 -->
