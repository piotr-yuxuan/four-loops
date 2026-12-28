# 認可

負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>看過展示出來的概念<sup>[📚](../lexicon.md#概念 "concept")</sup>文字，即[詞條](entry.md)和[論斷](claims.md)，在終端機鍵入 `yes`，便是認可<sup>[📚](../lexicon.md#認可 "accept")</sup>。four-loops 記下所認可的內容；此後若有任何改動，便等候負責人，檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>卻不因此失敗。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-an-entry-dark.svg">
  <img alt="只寫下 CONCEPT.proposed.md，概念便僅為提議；寫下 CONCEPT.md，便是從未認可。一聲 yes，兩者都成為已認可。此後，有人另作提議，便是有提議，直到 yes；檔案若仍如認可時那樣，no 也行。有人就地改動檔案，便是認可後有改動，直到 yes。詞條移除，便是已不在，由一聲 yes 了結。" src="../diagrams/states-of-an-entry-light.svg">
</picture>

- **除*已認可*之外，每種狀態都等候負責人**，[`check` 各有一行說明](#概念的狀況)。
- **誰都可以提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，只有負責人能認可**（[為什麼](../why/why-only-you-accept.md)）。
- **`no` 移除提議**，概念的狀況便以現有檔案為準。概念若僅為提議，則什麼也不留下。

## 檔案

| 檔案 | 內容 | 由誰寫入 |
|---|---|---|
| `CONCEPT.md`、`CONCEPT.als` | 詞條及其論斷的現狀 | 負責人，或由 `four-loops accept` 依提議寫入 |
| `CONCEPT.proposed.md`、`CONCEPT.proposed.als` | 提議，即旁邊那個檔案的完整新文字 | 任何人 |
| `.four-loops/accepted/<name>.toml` | 某個概念中，負責人所認可的內容 | `four-loops accept` |

資料夾裡有 `CONCEPT.proposed.md` 而沒有 `CONCEPT.md`，便是首次提議一個概念。

一個檔案同時只有一份提議在等候。後來的提議者須接著它寫：若只從詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>寫起，新的文字便頂替了它，負責人就永遠看不到它提的是什麼。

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

- **記錄的名字**取自概念的名字：標題轉為小寫，字母和數字以外的字元，每一串併為一個連字號。*Shopping list* 得 `shopping-list.toml`。兩個概念的標題若得出同一個檔案，便算同名，而同名是錯誤。每個概念一份記錄，所以兩個分支唯有都認可了同一個概念，才會衝突。
- **`words`**，負責人附了話才有。
- **指紋**<sup>[📚](../lexicon.md#指紋 "digest")</sup>取自檔案內容，行尾的 `\r\n` 以 `\n` 計。
- **資料夾不作記錄**，所以搬動它無須勞動負責人。
- **git 即使忽略這些記錄，記錄照樣算數**，[提問](questions.md#檔案)也一樣。
- **名字以 `.` 開頭的檔案**，例如編輯器留下的鎖定檔，既不是記錄，也不是提問。
- **名字不是 four-loops 所取的檔案**，算作無法解讀，例如兩台機器寫了同一份記錄，在機器之間複製資料夾的程式所留下的副本。

## 概念的名字

概念的名字就是其 `CONCEPT.md` 的標題。沒有詞條，提議的標題才算數。提議若改了標題，答一次 `yes`，便寫下新名字的記錄，並移除舊名字的記錄。

## 概念的狀況

凡等候負責人的概念，`four-loops check` 各記一行，檢查照樣通過：

| 行 | 何時 |
|---|---|
| `awaiting the owner: acceptance: Order was never accepted` | 沒有以它為名的記錄 |
| `awaiting the owner: acceptance: Order is to be accepted again: its record does not read` | 另有錯誤也指名這份記錄，並說明原因 |
| `awaiting the owner: acceptance: Order changed since 2026-12-22: src/order/CONCEPT.md` | 某個檔案與其指紋不符，或新出現，或不見了 |
| `awaiting the owner: acceptance: Order has a proposal: src/order/CONCEPT.proposed.md` | 有提議在等候，無論檔案狀況如何 |
| `awaiting the owner: acceptance: Order is gone, accepted on 2026-12-22` | 有記錄，卻沒有以它為名的詞條或提議 |

若有提議在等候，檢查依提議讀取詞條和論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>：有提議的讀提議的文字，沒有提議的讀檔案的現狀。詞條無法解讀，是錯誤，修復之前不等候任何人。

記錄無法解讀，例如夾著合併衝突符號，是錯誤，並指明用來修復的命令。這樣的記錄不算認可：`accept` 會重新展示全文，並重寫記錄。若沒有概念以該檔案為名，例如它只是副本，負責人答了 `yes`，這道命令便把它移除。認可並不因此終止，這樣的檔案本來就不算認可。

## accept

`four-loops accept [<concept>]` 供負責人在終端機使用，把等候負責人的內容逐個概念過一遍，已不在的概念在先。寫了名字，便只過那一個概念：標題或資料夾均可作名字，資料夾只寫最後一段亦可，大小寫不限，如 `Order`、`order`、`src/order`。資料夾優先於標題，標題優先於資料夾的最後一段。名字若為幾個概念所共有，則遭拒絕，並列出各自的資料夾。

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

此處若沒有什麼等候負責人，它便照此說明，並列出儲存庫中另有內容等候負責人的各個工作樹，附上該在那裡執行的命令。負責人若指名了概念，它只就那一個作答：`Nothing of Pantry awaits you here.`（此處沒有 Pantry 的內容等候您），因為別的概念也許還在等候。

### 它展示什麼

每個概念都依下列次序展示：

1. 概念、它的資料夾，以及總共有幾個。
2. 依將要認可的文字，論斷是否成立：`With the proposal, its claims hold: no case was found against them. They quote 2 of its sentences.`（依提議，論斷成立：沒有找到與之相反的案例。論斷引用了其中 2 個句子）；沒有提議，則為 `As it stands, ...`（依現狀……）。數字指文字中有 `check` 引用的句子數，引全句或引部分均算，每句只計一次：其餘的句子未曾試過。若有論斷被推翻，便指名是哪些，並寫明檢查的結果：`its sentences may not all hold together (PaidOnce)`（它的句子也許不能同時成立）。論斷被推翻也好，沒有 Alloy 可用來檢驗也好，都不妨礙負責人認可。
3. 概念為何等候負責人。若有相關的[提問](questions.md)待答，便有一行指名第一個，須先行回答：`A question about it is open, one-pantry: answer it first, since your answer may change this text.`（有一個相關的提問待答，即 one-pantry：請先作答，您的回答可能改變這段文字）。負責人仍可照樣認可。
4. 負責人所認可的內容：

   | 所涉 | 展示給負責人的 |
   |---|---|
   | 提議，其檔案仍如上次所認可 | 有改動的行：去掉的行前標 `-`，新增的行前標 `+`；每組改動置於所屬節的標題之下，在論斷裡則置於上方最近一個沒有縮排的行之下 |
   | 同上，但這些行中有節的標題或圍欄程式碼區塊的符號，或在論斷裡含有大括號或註解符號 `/*`、`*/` | 先列有改動的行，再列檔案全文：上方的行一改，留下的行含義也可能隨之不同；新檔案不在此列，例如第一批論斷，各行都已列出 |
   | 已不在的概念 | 只說明它已不在 |
   | [無法解讀的記錄](#概念的狀況)，且沒有概念以它為名 | 原因，然後是 `No concept bears its name, and it accepts nothing.`（沒有概念以它為名，它也不算認可） |
   | 其他任何情形 | 每個檔案的全文 |

   論斷排在詞條文字的上方，自有標題，說明這是寫給求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>的，負責人不必讀。提議若只改動論斷，標題便不這樣說。
5. 文字可能佔滿好幾個畫面，所以緊靠負責人鍵入的那一行上方，再說一次：先是第二項所說的內容，只是「論斷成立」不再重複；然後是 `The lines above the text say more.`（文字上方的幾行說得更詳細），以及提問待答的那一行。

### 負責人鍵入什麼

每段文字之後讀取一行，以第一個詞為準，大小寫不限。遇到空格，或 `,` `.` `:` `;` `!` 之一，這個詞便到此為止：

| 行 | 作用 |
|---|---|
| `yes`，其後有無附言均可 | 認可所展示的內容。每份提議取代對應的檔案，指紋連同日期和附言一併記錄。概念若已不在，則終止對它的認可：`Ended: the acceptance of Run.`（已終止：對 Run 的認可）。記錄若無法解讀，又沒有概念以它為名，則只移除那一個檔案：`Removed: .four-loops/accepted/run-1.toml.`（已移除該檔案） |
| `no`，有無理由均可 | 移除提議，並把理由原樣印出來；理由不存入專案的任何檔案，只記入[紀事](journal.md)。若沒有提議在等候，則不改動任何檔案，文字仍等候負責人。 |
| 其他任何內容，空行在內 | 什麼也不改，轉到下一個概念。`not yet`、`no-one asked` 和 `yes?` 既不是 `yes`，也不是 `no`。 |
| 輸入結束，即 Ctrl-D | 什麼也不改，這一趟就此結束。此前所認可的照舊保留，給 git 的那一行照樣給出。後面若還有概念在等候，提示會說明。 |

鍵入的一行，回答的是其上方展示的文字：提示出現之前鍵入或貼上的一概丟棄。

展示給負責人的是什麼，認可的便是什麼：負責人閱讀期間，概念的檔案若有改動，則既不算認可，也不算婉拒<sup>[📚](../lexicon.md#婉拒 "decline")</sup>，並告知負責人。

### 概念何時不呈給負責人

遇到下列情形，只印出原因，不展示文字：

- 它的詞條無法解讀；
- Alloy [拒絕它的論斷](claims.md#檢查結果的寫法)，例如無法解析的論斷，或論斷裡有單獨的歸位字元；
- 提議給它取的名字已屬另一個概念，或屬於一個已不在的概念，而負責人尚未終止對後者的認可。兩份提議若同名，負責人先認可哪一份，名字便歸哪一份，另一份隨即遭拒絕。

`four-loops decline` 仍可移除這樣的提議。

### 認可之後

所認可的詞條若含有負責人在[一則回答](questions.md)裡選定的句子，該回答便標為已落實。

每次認可之後，由詞條生成的內容都會重寫，與 [`four-loops page`](commands.md#page) 所做的相同。若無法重寫，例如另一份詞條無法解讀，便會說明，認可依然有效。

### 給 git 的那一行

`accept` 最後給出一行命令，把所認可的內容和隨之寫下的內容存入 git，不論暫存區裡有什麼。提交之前，其他工作樹都沒有這些內容。

- **提交訊息**。概念若不只一個，標題寫明數目，正文列出名字。因無法解讀而移除的記錄不算概念：提交訊息寫作 `Remove a record that does not read`（移除一份無法解讀的記錄），若僅此一事，寫在標題裡，否則寫在正文裡。
- **這一行連詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>所指名的內容一併帶上**。重寫的內容涉及專案的每個概念；詞彙頁到了哪裡，它所指名的詞條若沒有跟到，`check` 便在哪裡失敗。所以，上一次提交尚未包含的其他概念，這一行都加上詞條和論斷；概念若僅為提議，則加上提議。這不算認可：這些概念照舊等候負責人，只是如今在每個工作樹裡都等候著。提交訊息的正文會指名，如 `Add what the page names too: Refund`（一併加入詞彙頁所指名的內容：Refund）。除此之外別無其他：改動詞條的提議不在其內，提交之後又編輯過的詞條也不在其內。
- **git 忽略而又未追蹤的檔案，這一行一概略去**，否則 git 會拒絕。這些檔案，其他工作樹和複製（clone）下來的儲存庫裡都不會有，所以這一行上方有一句話把它們列出：`Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md: no other worktree and no clone will have it.`（git 忽略這些檔案：其他工作樹和複製下來的儲存庫裡都不會有）。寫下的內容若全在 git 忽略之列，便只有這句話，沒有那一行。
- **這一趟因錯誤而中止**，那一行也照樣給出。
- **合併、重定基底（rebase）或揀選（cherry-pick）尚未完成時**，這一行把上述內容全部加進去，但不提交：留待結束該操作的那次提交來儲存。git 若沒有這樣的提交要做，例如重定基底停在 `break`，則由負責人提交所加入的內容，這一行上方有一句話說明。

### 以跳脫形式顯示的內容

終端機會當作指令執行的字元、不顯示任何東西的字元，以及會重排一行次序的字元，一律顯示為 `\u{1b}` 這樣的形式；此處如此，`check` 和各種拒絕所印出的內容也如此：換行字元和定位字元（tab）以外的每個控制字元；不顯示任何東西的字元，即 Unicode 列為 `Default_Ignorable_Code_Point` 的，例如軟連字號、變體選擇字元和標籤字元；方向符號，U+202A 至 U+202E 以及 U+2066 至 U+2069；分隔字元 U+2028 和 U+2029；註釋符號，U+FFF9 至 U+FFFB。

所展示的一行就是文字的一行，只以 `\n` 結尾。緊靠其前的歸位字元是 Windows 的習慣，不改變什麼：提議若只在這一點上不同，則顯示 `(no line changes)`（沒有改動的行）。歸位字元若在別處，便留在行內，顯示為 `\u{d}`。Alloy 在那裡也會斷行，負責人以為餘下的仍是註解，它卻當真照辦：論斷若含有這種歸位字元，[會遭到拒絕](claims.md#檔案)。

## decline

`four-loops decline <concept>` 供負責人在終端機使用，立即移除概念的提議；git 若追蹤過這份提議，則印出把此事存入 git 的那一行。概念若僅為提議，[詞彙頁](page.md#尚在提議的概念那一行怎麼寫)便去掉它的那一行，與答 `no` 之後相同：由詞條生成的內容隨即重寫，與認可之後相同。若沒有提議在等候，則什麼也不改，只說明概念的狀況。

## 結束狀態

| 狀態 | 何時 |
|---|---|
| 0 | 無論負責人鍵入什麼；沒有什麼等候負責人，亦然。 |
| 1 | 標準輸入不是終端機：什麼也不展示，什麼也不改。或者，某個概念無法呈給負責人，或在負責人閱讀期間有了改動。 |
| 2 | 專案中沒有這個名字或這個資料夾的概念，或不只一個，或者根本沒有專案。 |

<!-- translates 6df8d952e102e6df1fd25451ae2a04bfa48c7229 -->
