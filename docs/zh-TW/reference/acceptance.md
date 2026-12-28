# 認可

認可<sup>[📚](../lexicon.md#認可 "accept")</sup>，是負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>對展示給自己的一個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的文字，即[它的詞條](entry.md)和[它的論斷](claims.md)，在終端機鍵入的一聲 `yes`。four-loops 記下負責人所認可的內容；此後若有任何改動，便等候負責人，但不會使檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>失敗。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-an-entry-dark.svg">
  <img alt="只寫下 CONCEPT.proposed.md 時，概念僅為提議；寫下 CONCEPT.md 時，從未認可。一聲 yes，二者都成為已認可。此後，有人提議，它便有提議，直到 yes，若檔案仍如所認可，則 no 亦可；或檔案就地改動，它便是認可後有改動，直到 yes；或詞條移除，它便已不在，由一聲 yes 了結。" src="../diagrams/states-of-an-entry-light.svg">
</picture>

- **除*已認可*之外，每種狀態都等候負責人**，[`check` 為每一種都備有一行](#概念的狀況)。
- **誰都可以提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，只有負責人能認可**（[為什麼](../why/why-only-you-accept.md)）。
- **`no` 移除提議**，概念的狀況隨即如其檔案所示。僅為提議的概念，則什麼也不留下。

## 檔案

| 檔案 | 內容 | 由誰寫入 |
|---|---|---|
| `CONCEPT.md`、`CONCEPT.als` | 詞條及其論斷的現狀 | 負責人，或由 `four-loops accept` 依提議寫入 |
| `CONCEPT.proposed.md`、`CONCEPT.proposed.als` | 一份提議，即旁邊那個檔案的完整新文字 | 任何人 |
| `.four-loops/accepted/<name>.toml` | 負責人對一個概念所認可的內容 | `four-loops accept` |

資料夾裡有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md`，便是首次提議一個概念。

一個檔案同時只有一份提議在等候。後來的提議者須接著它寫：若只從詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>寫起，新的文字就會頂替它，負責人便永遠看不到它所求為何。

### 記錄

```toml
# What the owner accepted, written by `four-loops accept` at a terminal. An edit here accepts nothing.
concept = "Order"
on = 2026-12-22
words = "Milk added to a paid order is a new order."

[files]
"CONCEPT.als" = "sha256:..."
"CONCEPT.md" = "sha256:..."
```

- **它的名字**取自概念的名字：標題轉為小寫，每一串字母和數字以外的字元併為一個連字號。*Shopping list* 得 `shopping-list.toml`。兩個概念的標題若得出同一個檔案，便算同名，而同名是錯誤。每個概念一份記錄，因此兩個分支只有在都認可了同一個概念時才會衝突。
- **`words`** 只在負責人附了話時才有。
- **指紋**<sup>[📚](../lexicon.md#指紋 "digest")</sup>是檔案內容的指紋，其中行尾的 `\r\n` 按 `\n` 計。
- **資料夾不作記錄**，因此搬動它無須勞動負責人。
- **即使 git 忽略這些記錄，它們照樣算數**，[提問](questions.md#檔案)也一樣。
- **名字以 `.` 開頭的檔案**，例如編輯器留在那裡的鎖定檔，既不是記錄，也不是提問。
- **名字不是 four-loops 所取的檔案**，例如兩台機器寫了同一份記錄時，在機器之間複製資料夾的程式所留下的副本，算作無法解讀。

## 概念的名字

概念的名字就是其 `CONCEPT.md` 的標題。只有在沒有詞條時，提議的標題才算數。提議若改了標題，一聲 `yes` 便寫下新名字的記錄，並移除舊名字的記錄。

## 概念的狀況

`four-loops check` 為每個等候負責人的概念給出一行，檢查照樣通過：

| 行 | 何時 |
|---|---|
| `awaiting the owner: acceptance: Order was never accepted` | 沒有記錄用它的名字 |
| `awaiting the owner: acceptance: Order is to be accepted again: its record does not read` | 另有一個錯誤也點名這份記錄，並說明原因 |
| `awaiting the owner: acceptance: Order changed since 2026-12-22: src/order/CONCEPT.md` | 某個檔案與其指紋不符，或新出現，或不見了 |
| `awaiting the owner: acceptance: Order has a proposal: src/order/CONCEPT.proposed.md` | 有提議在等候，無論檔案狀況如何 |
| `awaiting the owner: acceptance: Order is gone, accepted on 2026-12-22` | 有記錄，卻沒有詞條或提議用它的名字 |

有提議在等候時，檢查按提議讀取詞條和論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>：有提議的讀提議的文字，沒有提議的讀檔案的現狀。無法解讀的詞條是錯誤，修復之前不等候任何人。

無法解讀的記錄，例如夾著合併衝突符號的，是一個錯誤，錯誤裡會點明修復它的命令。這樣的記錄不認可任何東西：`accept` 會重新展示全文，並重寫記錄。若沒有概念用該檔案的名字，例如它是一份副本，那麼負責人說了 `yes`，這道命令便把它移除。這並不終止任何認可，因為這樣的檔案本來就不認可任何東西。

## accept

`four-loops accept [<concept>]`，供負責人在終端機使用，把等候負責人的內容全部走一遍，一個概念接一個概念，已不在的概念在先。給出名字時只走一個概念，以其標題或資料夾指稱，資料夾只寫最後一段亦可，大小寫不限：`Order`、`order`、`src/order`。資料夾優先於標題，標題優先於資料夾的最後一段。名字若為幾個概念所共有，則拒絕，並列出每個概念的資料夾。

```console
$ four-loops accept

Order, in src/order/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Words to use
- - status
  ## Words to avoid
+ - status: say payment

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
> yes, a status is what the van has
Accepted: Order.

This line keeps it in git, without which no other worktree has it:

git -C '/home/me/groceries' add -- '.four-loops/accepted/order.toml' 'AGENTS.md' 'src/order/CONCEPT.md' && git -C '/home/me/groceries' commit -m 'Accept Order' -- '.four-loops/accepted/order.toml' 'AGENTS.md' 'src/order/CONCEPT.md' 'src/order/CONCEPT.proposed.md'
```

此處沒有什麼等候負責人時，它會說明，並列出儲存庫中其他每個有內容等候負責人的工作樹，附上在那裡該執行的命令。負責人若指名了一個概念，它只就那一個作答，`Nothing of Pantry awaits you here.`（此處沒有 Pantry 的內容等候您），因為可能還有別的概念在等候。

### 它展示什麼

對每個概念，依此次序：

1. 概念、它的資料夾，以及總共有幾個。
2. 其論斷，以將要認可的文字而論，是否成立：`With the proposal, its claims hold: no case was found against them. They quote 2 of its sentences.`（按提議，它的論斷成立：沒有找到與之相反的案例。它們引用了其中 2 個句子）；沒有提議時則為 `As it stands, ...`（按現狀……）。這個數字，是文字中由某個 `check` 引用的句子數，全句或部分引用均算，每句只計一次：其餘的句子未曾試過。若有論斷被推翻，它會指名是哪些，以及檢查發現了什麼：`its sentences may not all hold together (PaidOnce)`（它的句子也許不能同時成立）。論斷被推翻，或沒有 Alloy 可用來檢驗它們，都不妨礙負責人認可。
3. 概念為何等候負責人。若有關於它的待答的[提問](questions.md)，便有一行指名第一個，須先行回答：`A question about it is open, one-pantry: answer it first, since your answer may change this text.`（關於它有一個待答的提問，即 one-pantry：請先回答它，因為您的回答可能改變這段文字）。負責人仍可照樣認可。
4. 負責人所認可的內容：

   | 所涉 | 展示給負責人的 |
   |---|---|
   | 一份提議，而其檔案仍如上次所認可 | 有改動的行：去掉的行前標 `-`，新增的行前標 `+`；每組改動置於所屬節的標題之下，在論斷裡則置於上方最近的、沒有縮排的那一行之下 |
   | 同上，但這些行中有節的標題或圍欄程式碼區塊的符號，或在論斷裡含有大括號或註解符號 `/*`、`*/` | 先是有改動的行，再是檔案的全文，因為上方的行一改，留下的行含義也可能隨之不同；新檔案不在此列，例如第一批論斷，其所有的行都已在其中 |
   | 已不在的概念 | 僅此一點 |
   | [無法解讀的記錄](#概念的狀況)，且沒有概念用它的名字 | 原因，然後是 `No concept bears its name, and it accepts nothing.`（沒有概念用它的名字，它也不認可任何東西） |
   | 其他任何情形 | 每個檔案的全文 |

   論斷排在詞條文字的上方，自有標題，說明它們是寫給求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>的，負責人不必讀。提議若只改動論斷，標題便不這樣說。
5. 在負責人鍵入的那一行的正上方，再說一次，因為文字可能佔滿好幾個畫面：先是第二項所說的內容，但「論斷成立」不再重複；然後是 `The lines above the text say more.`（文字上方的幾行說得更詳細），以及關於待答的提問的那一行。

### 負責人鍵入什麼

每段文字之後，它接收一行，由其第一個詞決定，大小寫不限。空格或 `,` `.` `:` `;` `!` 之一即為該詞的結尾：

| 行 | 作用 |
|---|---|
| `yes`，其後有無附言均可 | 認可所展示的內容。每份提議取代其對應的檔案，指紋連同日期和附言一併記錄。對於已不在的概念，則終止其認可：`Ended: the acceptance of Run.`（已終止：對 Run 的認可）。對於無法解讀、且沒有概念用其名字的記錄，只移除那一個檔案：`Removed: .four-loops/accepted/run-1.toml.`（已移除該檔案） |
| `no`，有無理由均可 | 移除提議，並把理由原樣印出來；專案中沒有檔案儲存這理由，但[紀事](journal.md)會。沒有提議在等候時，不改動任何檔案，文字仍等候負責人。 |
| 其他任何內容，空行在內 | 什麼也不改，轉到下一個概念。`not yet`、`no-one asked` 和 `yes?` 既不是 `yes`，也不是 `no`。 |
| 輸入的結尾，即 Ctrl-D | 什麼也不改，並結束這一趟。此前所認可的保留不變，給 git 的那一行照樣給出。若此概念之後還有別的在等候，提示會說明。 |

一行所回答的，是其上方展示的文字：提示出現之前鍵入或貼上的內容一概丟棄。

展示給負責人的是什麼，認可的便是什麼：若概念的某個檔案在負責人閱讀期間有了改動，則既不認可也不婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>任何東西，並告知負責人。

### 概念何時不呈給負責人

遇到下列情形，只印出原因，不展示文字：

- 它的詞條無法解讀；
- Alloy [拒絕它的論斷](claims.md#檢查結果的寫法)，例如無法解析的論斷，或論斷裡有單獨的歸位字元；
- 提議給它的名字屬於另一個概念，或屬於一個已不在的概念，而負責人尚未終止後者的認可。兩份同名的提議，負責人先認可的那一份得到這個名字，另一份隨即遭到拒絕。

`four-loops decline` 仍可移除這樣的提議。

### 認可之後

所認可的詞條若含有負責人在[一則回答](questions.md)裡選定的句子，該回答便標為已落實。

每次認可之後，由詞條生成的內容都會重寫，與 [`four-loops page`](commands.md#page) 所做的相同。若無法重寫，例如另一份詞條無法解讀，它會說明，而認可依然有效。

### 給 git 的那一行

`accept` 以一行命令結尾，把所認可的內容和隨之寫下的內容存入 git，不論暫存了什麼。提交之前，其他工作樹都沒有這些內容。

- **提交訊息**。涉及幾個概念時，提交的標題寫明數目，正文列出名字。因無法解讀而移除的記錄不算概念：提交會寫 `Remove a record that does not read`（移除一份無法解讀的記錄），僅此一事時寫在標題裡，否則寫在正文裡。
- **這一行會帶上詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>所指名的內容**。重寫的內容說到專案的每個概念；詞彙頁到了哪裡，而它所指名的詞條沒有到，`check` 便會在哪裡失敗。因此，凡是上一次提交尚未包含的其他概念，這一行都加上其詞條和論斷；僅為提議的概念，則加上其提議。這不認可任何東西：這樣的概念照舊等候負責人，只是如今在每個工作樹裡都如此。提交的正文會指名它，如 `Add what the page names too: Refund`（一併加入詞彙頁所指名的內容：Refund）。此外這一行不含別的：既沒有改動詞條的提議，也沒有提交之後又編輯過的詞條。
- **凡是 git 忽略且未追蹤的內容，這一行都略去**，因為 git 會拒絕它。這時上方有一句話列出這些檔案，因為其他工作樹和複製（clone）下來的儲存庫都不會有它們：`Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md: no other worktree and no clone will have it.`（git 忽略這些檔案：其他工作樹和複製下來的儲存庫都不會有）。若所寫的內容全在 git 忽略之列，便只有這句話，沒有那一行。
- **這一趟因錯誤而中止**，那一行也照樣給出。
- **合併、重定基底（rebase）或揀選（cherry-pick）尚未完成時**，這一行把上述內容全部加進去，但不提交：由結束該操作的那次提交來儲存。若 git 沒有這樣的提交要做，例如停在 `break` 的重定基底，則由負責人提交所加入的內容，這一行的上方有一句話說明。

### 以跳脫形式顯示的內容

凡是終端機會遵從的字元、不顯示任何東西的字元，或會重排一行次序的字元，都顯示為 `\u{1b}` 這樣的形式，在此處如此，在 `check` 和各種拒絕所印出的一切裡也如此：除換行字元和定位字元（tab）之外的每個控制字元；不顯示任何東西的字元，即 Unicode 列為 `Default_Ignorable_Code_Point` 的，例如軟連字號、變體選擇字元和標籤字元；方向符號，U+202A 至 U+202E 以及 U+2066 至 U+2069；分隔字元 U+2028 和 U+2029；註釋符號，U+FFF9 至 U+FFFB。

所展示的一行就是文字的一行，只以 `\n` 結尾。緊靠其前的歸位字元是 Windows 的習慣，不改變什麼：只在這一點上不同的提議，顯示 `(no line changes)`（沒有改動的行）。在其他任何位置，歸位字元都留在行內，顯示為 `\u{d}`。Alloy 在那裡也會斷行，把負責人以為是註解餘下部分的內容當真照辦：含有這種歸位字元的論斷[會遭到拒絕](claims.md#檔案)。

## decline

`four-loops decline <concept>`，供負責人在終端機使用，立即移除一個概念的提議；git 若追蹤過該提議，則印出把這件事存入 git 的那一行。該概念若僅為提議，[詞彙頁](page.md#僅為提議的概念的一行)便去掉它的那一行，與答 `no` 之後相同：由詞條生成的內容隨即重寫，與認可之後相同。沒有提議在等候時，它什麼也不改，並說明概念的狀況。

## 結束狀態

| 狀態 | 何時 |
|---|---|
| 0 | 無論負責人鍵入什麼；以及沒有什麼等候負責人時。 |
| 1 | 標準輸入不是終端機：什麼也不展示，什麼也不改。或者，某個概念無法呈給負責人，或在負責人閱讀期間有了改動。 |
| 2 | 專案中沒有用這個名字或在這個資料夾裡的概念，或有好幾個，或者根本沒有專案。 |

<!-- translates 6df8d952e102e6df1fd25451ae2a04bfa48c7229 -->
