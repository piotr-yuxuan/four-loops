# 這些頁面的用詞

這些頁面說到 four-loops 及其所做的事，下列各詞都只有一個含義。這些詞出自 four-loops 八個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>的詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>，即其儲存庫中的 `src/<concept>/CONCEPT.md`。專案是誰的，誰就是*負責人*<sup>[📚](../lexicon.md#負責人 "owner")</sup>；專案的詞是什麼意思，唯有此人說了算。至於專案自己的詞，則寫在各份詞條的 [*Words to use*（要用的詞）和 *Words to avoid*（要避開的詞）](entry.md#詞)之下，也寫在專案的[詞彙頁](page.md)上。

## 要用的詞

| 詞語 | 在此處的含義 | 概念 |
|---|---|---|
| 認可（accept） | 以負責人的身分，在終端機上，對顯示出來的一段文字說：*是，這正是我們的意思* | [認可（Acceptance）](acceptance.md) |
| 建議（advice） | 代理人在名字裡用到一個詞時，就這個詞告知它的話 | [建議（Advice）](advice.md) |
| 回答（answer） | 負責人的選擇，即 `1`、`2`、`neither` 或 `not yet`，連同負責人自己的話 | [提問（Question）](questions.md) |
| 等候負責人（awaiting） | 負責人尚未認可或尚未回答的；檢查並不因此失敗 | [認可（Acceptance）](acceptance.md) |
| 案例（case） | 提問裡的小故事，講的是人看見什麼、鍵入什麼 | [提問（Question）](questions.md) |
| 論斷（claim） | 詞條中的一個句子，用 Alloy 陳述出來，好讓求解器設法推翻它 | [論斷（Claim）](claims.md) |
| 概念（concept） | 專案的一個想法，連同它的用途 | [概念（Concept）](entry.md) |
| 反例（counterexample） | 求解器找到的案例，其中某個論斷不成立 | [論斷（Claim）](claims.md) |
| 結局（ending） | 提問的案例有兩種收場，每一種都是一個結局 | [提問（Question）](questions.md) |
| 詞條（entry） | 概念的 `CONCEPT.md` 檔案：用負責人的話，說明它是什麼意思 | [概念（Concept）](entry.md) |
| 事件（event） | 發生過的一件事，即紀事中的一行 | [紀事（Journal）](journal.md) |
| 資料夾（folder） | 概念在程式碼中唯一的所在，其詞條就在那裡 | [牆（Wall）](walls.md) |
| 紀事（journal） | 這件工具做過什麼、結果如何，都記錄在此 | [紀事（Journal）](journal.md) |
| 標註（mark） | 負責人在紀事的某一行上註明的內容 | [紀事（Journal）](journal.md) |
| 詞彙頁（page） | `AGENTS.md` 中，或設定另行指定的檔案中，夾在兩個標記之間的那一部分，把專案的詞告知每一個代理人 | [詞彙頁（Page）](page.md) |
| 提議（proposal） | 詞條或其論斷的整篇新文字，放在旁邊的檔案裡，等負責人認可或婉拒 | [認可（Acceptance）](acceptance.md) |
| 提問（question） | 交由負責人決定的一件事，寫成一個案例、兩種結局 | [提問（Question）](questions.md) |
| 提醒（remark） | 已給出的一則建議；名字尚未改好，代理人也未說明名字為何保留，它便一直有效 | [建議（Advice）](advice.md) |
| 範圍（scope） | 在 Alloy 所搜尋的世界裡，每一類東西至多可以放幾個 | [論斷（Claim）](claims.md) |
| 共用（shared） | 本身沒有含義的東西，如名字或路徑，任何概念都可以從共用資料夾取用 | [牆（Wall）](walls.md) |
| 同步（synchronization） | 概念之間的反應，即*此處發生這件事，彼處便發生那件事*，放在唯一可以匯入各概念的資料夾裡 | [牆（Wall）](walls.md) |
| 牆（wall） | 立在兩個概念的資料夾之間：哪一方都不得匯入對方 | [牆（Wall）](walls.md) |

## 要避開的詞

| 不說 | 要說 | 緣由 |
|---|---|---|
| approve | 認可（accept） | |
| definition file | 詞條（entry） | |
| difference，指程式碼與詞條之間的 | 提問（question） | 要問負責人的，是二者哪個對 |
| freeze、lock、open，說的是含義時 | 無替代的詞 | 含義或者已經認可，或者還在等候負責人；提問倒可以是待答的（open） |
| home | 資料夾（folder） | |
| index、summary，說的是各概念時 | 詞彙頁（page） | |
| layer | 無替代的詞 | 程式碼依概念劃分 |
| lint、violation | 建議（advice）、提醒（remark） | 建議只幫忙，不評判誰 |
| log、metric | 紀事（journal） | 紀事記下發生過的事，不作度量 |
| model | 概念（concept） | |
| refusal，說的是名字時 | 建議（advice） | 建議從不拒絕；掛鉤拒絕的是編輯，`accept` 拒絕的是無法解讀的文字 |
| rule，說的是 Alloy 中的句子時 | 論斷（claim） | 論斷是供人推翻的，不是要人遵守的 |
| ruling | 認可（acceptance） | |
| spec、specification | 論斷（claim） | |
| ticket | 提問（question） | |

## 詞語仍作尋常解之處

- [掛鉤](hook.md)那一頁上，*事件*（event）指 Claude Code 的事件，*回答*（answer）指 Claude Code 所等的回答。
- *mark* 也可以指文字中的一個符號；提問也可以*標註*（mark）為已落實。
- *層*（layer）雖是要避開的詞，[分層的專案](../how-to/in-a-project-cut-into-layers.md)卻正是這樣稱呼自己的資料夾。

<!-- translates 8f4a1a911d81ec4d82407779e593fd65efb32ed1 -->
