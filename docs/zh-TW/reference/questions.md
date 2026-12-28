# 提問

該由負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>決定的事，以提問<sup>[📚](../lexicon.md#提問 "question")</sup>的形式送到其面前：一個小案例，兩種結局<sup>[📚](../lexicon.md#結局 "ending")</sup>。負責人選定一種，之後才看到提問者推薦哪一種。其回答會儲存下來。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-a-question-dark.svg">
  <img alt="question ask 發出一個提問。負責人作答，或由代理人記下負責人所說的，再由負責人確認，或另作回答。已認可的詞條一旦含有其句子，回答便已落實；經代理人轉答的，則要等負責人認可含有其句子的文字。已落實的提問，負責人可以重新回答。在這三種狀態中，not yet 都使它重新待答。" src="../diagrams/states-of-a-question-light.svg">
</picture>

提問不論處於以上哪種狀態，都可用 `question withdraw` 撤回；已有回答的，只有負責人可以撤回。

| 想知道 | 閱讀 |
|---|---|
| 怎樣提問 | [提問的內容](#提問的內容)，以及[就被推翻的論斷提問](#被推翻的論斷) |
| 提問的檔案有什麼內容 | [檔案](#檔案) |
| 負責人怎樣閱讀和回答 | [show](#show)、[answer](#answer)，以及[在 Claude 的對話方塊裡](#在-claude-的對話方塊裡) |
| 怎樣撤回提問 | [withdraw](#withdraw) |
| `check` 對它說什麼，還有什麼事未了 | [回答之後的事](#回答之後的事) |
| 命令以什麼狀態結束 | [結束狀態](#結束狀態) |

## 提問的內容

`four-loops question ask <id>` 從標準輸入讀取提問，格式為 TOML：

```toml
about = "Order"
from = "checkout.py:41 and receipt.py:17 disagree"
case = """
The network fails at noon while Ada pays, so that her order shows as not paid. At one the bank, which was still at
work, says that it took the money. You choose what the list of orders says from then on."""

[[ending]]
happens = """
Not paid: what the bank says at one is refused. Whoever read it at half past twelve can rely on it, but the money
has to go back, and an order that was paid has to be paid again."""
says = "A payment that failed is never taken up again: what is said after is refused."

[[ending]]
happens = """
Paid: the last word counts. Nothing has to be paid again, but whoever read 'not paid' at half past twelve, and
placed a new order, now gets everything twice."""
says = "A payment that failed may still be said to have gone through."

[recommendation]
ending = 1
because = "Whoever read 'not paid' at half past twelve may already have placed a new order."
```

| 鍵 | | 內容 |
|---|---|---|
| `about` | 必填 | 主題，例如某個概念的名字 |
| `from` | 必填 | 提問從何而來 |
| `case` | 必填 | 案例，用人看得見或鍵入的東西來講 |
| `[[ending]]` | 須有兩個 | `happens`，即隨後發生的事，其第一句就是負責人[在 Claude 的對話方塊裡](#在-claude-的對話方塊裡)點選的那一行；以及 `says`，即詞條將會寫入的句子，可以省略 |
| `[recommendation]` | 可以省略 | `ending`，即 1 或 2，以及 `because`；回答之前，沒有哪道命令會顯示它，但它在[檔案](#檔案)裡是明文 |

其他任何鍵都會遭到拒絕，`asked` 和 `answer` 也在內：這兩個鍵由 four-loops 來寫。空無內容的文字同樣會遭到拒絕：沒有句子的結局，就不寫 `says`。

**id** 是幾個詞，由提問者選定，例如 `order-paid-once`：開頭是一個字母或數字，其後是字母、數字、`.`、`_` 和 `-`，全部屬於 ASCII。已在使用的 id 會遭到拒絕。提問若提錯了，又還沒有人回答，便由提問者[撤回](#withdraw)，再用同一個 id 重新提出：[紀事](journal.md)便只計作一個提問。

命令會印出提問儲存在哪裡，以及負責人用來回答它的整道命令。

### 被推翻的論斷

`four-loops question ask <id> --claim order.PaidOnce` 就一個[被推翻的論斷](claims.md#被推翻的論斷)提問：先寫概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，[寫法與 `accept` 相同](acceptance.md#accept)，再寫論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>的名字。這時標準輸入可以為空，因為 four-loops 會填入以下內容：

| 鍵 | 內容 |
|---|---|
| `about` | 概念的標題 |
| `from` | `claim PaidOnce`，`check` 憑它得知這個論斷已有提問 |
| `case` | 說明論斷被推翻，附上它的句子，再附上反例，即 `check` 所印出的各行，每行自成一段 |
| `[[ending]]` | *This cannot happen: the sentence stands, and the claims lack what forbids it.*（這不可能發生：句子成立，是論斷缺了禁止此事的內容。）和 *This can happen: the sentence says too much.*（這可能發生：句子說得過頭了。） |

輸入中若給出 `case` 和兩個結局，給出的部分便取代上面相應的內容：講成故事的案例，比原子容易評判。這時若寫 `about` 和 `from`，會遭到拒絕。因一無所獲而被推翻的 `run` 沒有反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>，預期有反例卻沒有找到的 `check` 也沒有；上面那兩個結局，對二者都無話可說，所以輸入必須給出案例和兩個結局。

[跨概念的論斷](claims.md#跨概念的論斷)，以上兩種方式都不能用來提問：連接這些概念的程式碼若有錯，兩個結局便都不為真。請就含義存疑的那個概念提問。

成立的論斷，或無從檢驗的論斷，不能用來提問。一個檔案若含有[表示時間的詞](claims.md#兩個時刻之間的動作)或[單獨的歸位字元](claims.md#檔案)，或其中的事實彼此矛盾，它的論斷便一個也不檢驗：拒絕時會說明是其中哪一種情形。

## 檔案

提問儲存在 `.four-loops/questions/<id>.toml` 裡：所問的內容，提問的日期（在 `asked` 中），以及給出之後的回答：

```toml
[answer]
on = 2026-12-23
choice = "1"
words = "I would have ordered again by then."
relayed = true
followed = 2026-12-24
```

| 鍵 | 內容 |
|---|---|
| `on` | 回答的日期 |
| `choice` | `"1"`、`"2"` 或 `"neither"` |
| `words` | 負責人自己的話，若有的話 |
| `relayed` | 若是代理人記下了負責人在對話中所說的，為 `true`，否則沒有此鍵 |
| `followed` | 自哪一天起，這個回答再無後續的事（見[下文](#回答之後的事)） |

推薦從一開始就以明文寫在那裡，因此提交若含有這個檔案，其差異便會把推薦顯示出來。負責人先回答待答的提問，再讀這樣的提交。

## show

`four-loops question show <id>` 印出案例及其結局，各附上所說的句子，若有的話：`The entry would then say: "A payment that failed is never taken up again: what is said after is refused."`（詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>屆時會說：「失敗的付款絕不重新受理：此後所說的一律拒絕。」）提問得到回答之前，它不提推薦，連有沒有推薦也不提；回答之後，便把回答和推薦也印出來。提問仍在[等候負責人](#回答之後的事)時，末尾是負責人用來回答的整道命令。不帶 id 時，它這樣印出每一個等候負責人的提問：既有待答的，也有經代理人轉答、而別處不會顯示給負責人的。

## answer

`four-loops question answer <id>` 供負責人在終端機上使用。它顯示案例及其結局，並讀取一行：先寫選擇，願意的話再寫幾句話，例如 `1, I would have ordered again by then.`（1，到那時我早就重新下單了。）選擇到哪裡為止，規則與 [`accept`](acceptance.md#accept) 的 `yes` 相同：`1?` 不是回答。

| 這一行 | 結果 |
|---|---|
| `1`、`2` 或 `neither`，後面有沒有話都可以 | 儲存回答，然後顯示推薦，若有的話。 |
| `not yet` | 讓提問繼續待答，或使它重新待答。 |
| 其他任何內容，空行也在內 | 什麼也不改變。 |

顯示推薦之後，它再讀取一行。空行、輸入結束、不是回答的一行，或不附話的同一選擇，都保留回答和原來的話；另一個回答則取代它，連原來的話一併取代；`not yet` 使提問重新待答。

已有回答的提問，負責人可以再次回答，原來的回答顯示在結局之下；這時也一樣，不附話的同一選擇保留原來的話。代理人轉達的回答，負責人也是這樣確認的：`relayed` 隨即去掉。螢幕上是這樣說的：

```text
The answer kept until now: 2, on 2026-12-23, as an agent wrote it down: "Two copies."

Answer `1`, `2` or `neither`, with words after it if you like: the same one confirms that answer, another replaces it. `not yet` opens the question again, and anything else changes nothing.
```

**在對話中**。負責人若把回答告訴了代理人，代理人便用 `four-loops question answer <id> --choice <choice> --words "<their words>"` 記下，其中的選擇是 `1`、`2`、`neither` 或 `not yet`。它不需要終端機，並把回答標註為轉達的。它印出代理人該告訴負責人的話，措辭與[對話方塊之後的通知](#在-claude-的對話方塊裡)相同：先是回答，以其結局的標題表示，好讓負責人看到它被當成了哪一個；然後是推薦，若有的話。選擇若是 `not yet`，它只說提問待答。負責人親自給出的回答，不論是在終端機上還是在 Claude 的對話方塊裡，它絕不取代。

終端機上顯示的內容經過跳脫處理，提示出現之前鍵入的內容則丟棄，正如 [`accept`](acceptance.md#accept) 所說。

## 在 Claude 的對話方塊裡

Claude Code 中的代理人，用 Claude 自己的選項對話方塊，即工具 `AskUserQuestion`，向負責人提問。它的呼叫只含一個提問，提問的文字就是 id，例如 `order-paid-once`，選項則任意寫兩個。[掛鉤](hook.md#代理人提出的提問)隨後換上提問檔案中的文字，代理人所寫的一概不用：

| 部分 | 內容 |
|---|---|
| 標頭 | `Question` |
| 提問 | 案例，每段佔一行；提問若已有回答，再寫原來的回答，以其結局的標題表示；然後是 `What then? If neither, type: neither, then what is.`（隨後如何？若兩者都不是，請鍵入 neither，再寫明該是什麼。） |
| 第一個選項 | `Not now`（暫且不答），其下的文字是 `Nothing changes.`（什麼也不改變。） |
| 第二和第三個選項 | 各是一個結局中發生的事，按其次序：第一句是標題，其餘的若有，便是標題下的文字。兩者的第一句若相同，則各以全文為標題 |

那裡沒有任何內容說明有推薦，也不說明提問關於什麼、從何而來、詞條會寫入哪個句子：這些由 [`show`](#show) 印出，而負責人[認可](acceptance.md#accept)含有該句子的文字時，會讀到它。凡是終端機會當作指令執行或無法顯示的，都經過跳脫處理，正如 [`accept`](acceptance.md#accept) 所說。Claude Code 另加一行，供負責人隨意鍵入。對子代理人，或在無人可問的工作階段裡，它不提供這樣的對話方塊；兩個結局發生的事若相同，它也拒絕顯示。

| 答覆 | 結果 |
|---|---|
| 某個結局的標題 | 把這個結局儲存為回答。 |
| `neither`，後面有沒有話都可以 | 儲存 `neither`，連同這些話。 |
| `Not now`，或沒有答覆 | 什麼也不改變：原來的回答若有，照舊保留。什麼也不說。 |
| 其他任何內容，`1`、`2` 和 `not yet` 也在內 | 什麼也不改變。代理人會得知此事：負責人若已用自己的話定奪，便告訴代理人怎樣把它們記為[轉達](#answer)的回答，並給出 `1` 是哪個結局的標題、`2` 是哪個，二者原在第二行和第三行；負責人此前若已親自回答過，則告訴代理人重新提出。 |

回答的儲存，與在終端機上相同：它是負責人自己的，不是轉達的，因此能確認或取代代理人轉達的回答；不附話的同一選擇，保留原來的話；檔案若在其間改動過，便不會覆寫。對話方塊中的提問，若與檔案給出的不再逐字相同，便什麼也不儲存，什麼也不說。句子若在其間改動過，因為對話方塊並不顯示它，所以不妨礙回答：負責人認可<sup>[📚](../lexicon.md#認可 "accept")</sup>時會讀到它。呼叫只含一個提問，因此它唯一的答覆就是回答，不論 Claude Code 把它歸在什麼文字之下；對話方塊若顯示了別的任何內容，例如結局旁邊的預覽，便不是 four-loops 的對話方塊。

回答一經儲存，便有一則通知告訴負責人儲存的是哪一個，然後才說推薦的是什麼，若有推薦的話：

```text
four-loops: Your answer is kept: Not paid: what the bank says at one is refused.
The recommendation was: Not paid: what the bank says at one is refused.
Its reason: Whoever read 'not paid' at half past twelve may already have placed a new order.
To change your answer, say so.
```

代理人也得到同樣的內容，好在它最後一則訊息裡告訴負責人；此外還得到[回答之後的事](#回答之後的事)。要更改回答，便把提問再次放進對話方塊。

回答確實出自負責人，這一點靠的是 Claude Code：它交出的，是它的使用者所選的內容。程式若代替負責人答覆 Claude 的對話方塊，也會答覆這一個，正如腳本能在終端機上鍵入一樣。

## withdraw

`four-loops question withdraw <id>` 撤回一個不再要緊，或者要重新提出的提問。已有回答的，或檔案無法解讀的，只有負責人可以撤回，而且要在終端機上。

## 回答之後的事

回答本身不改動任何詞條。`answer` 在結束時說明隨後該做什麼：

- 所選的結局說出了一個句子：由代理人把它寫進詞條的[提議](acceptance.md)，連同陳述它的論斷，供負責人認可。
- 它沒有說出句子：要改動的是程式碼，詞條都不改。提問若因被推翻的論斷而起，則由代理人在提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>中改正論斷，或改正論斷所陳述的句子。
- `neither`：隨後該做什麼，由負責人的話來說明。

在此之前，凡是還有事未了的提問，[`four-loops check`](commands.md#check) 各給出一行，而檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>照樣通過：

| 這一行 | 何時 |
|---|---|
| `awaiting the owner: question: order-paid-once, about Order, is open` | 還沒有回答 |
| `awaiting the owner: question: order-paid-once was answered through an agent` | 回答是轉達的，別處又不會顯示給負責人：它沒有說出句子，或者其句子早已在認可過的詞條裡 |
| `note: question: order-paid-once was answered, and no entry holds yet "..."` | 所選的句子不在任何詞條裡；有提議在等候的，以提議的文字為準 |

負責人認可了含有該句子的文字之後，回答便標註為 `followed`，此後不再提起它，即使負責人後來又認可了不含該句子的文字。負責人親自給出的回答，若認可過的詞條早已含有其句子，則立即標註。

無法解讀的檔案是錯誤。檔名不成其為 id 的，也是錯誤，例如資料夾同步程式留下的副本；這時，那一行會給出負責人用來撤回它的命令。

## 結束狀態

| 狀態 | 何時 |
|---|---|
| 0 | 完成；在終端機上使用 `answer` 時，不論負責人鍵入什麼。 |
| 1 | 拒絕：所問的不成其為提問，id 已在使用，論斷成立或沒有判定，`answer` 既沒有終端機也沒有 `--choice`，代理人要取代負責人的回答，沒有終端機卻要撤回已有回答的提問，檔案無法解讀或在其間改動過。 |
| 2 | 專案裡沒有這個名字的提問、概念或論斷，或有好幾個概念同用這個名字，id 或選擇無法解讀，或者沒有專案。 |

<!-- translates e28f82e8263a9ce0e6335170dd1e397983acb1cb -->
