# 紀事

紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>記錄 four-loops 的每個部分做了什麼，以及結果如何。負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>用 `four-loops journal` 讀它，並把事件標註為對或錯，以便[弄清 four-loops 是否有用](../how-to/find-out-whether-it-helps.md)。

| 想知道 | 閱讀 |
|---|---|
| 它是哪個檔案，由誰共用 | [它在哪裡](#它在哪裡) |
| 一行的各個鍵含有什麼 | [一行](#一行)，以及[回答和標註的鍵](#回答和標註的鍵) |
| 記錄哪些事件，何時記錄 | [記錄什麼](#記錄什麼) |
| `four-loops journal` 印出什麼，每個計數含有什麼 | [負責人讀到什麼](#負責人讀到什麼) |
| 如何標註一個事件 | [標註](#標註)，憑[其編號](#事件的編號) |
| 檔案如何寫入，其中什麼會略過 | [一行如何寫入](#一行如何寫入)、[無法解讀的行](#無法解讀的行) |

## 它在哪裡

紀事是檔案 `four-loops/journal.jsonl`，位於 git 儲存庫的公共資料夾裡，即 `git rev-parse --git-common-dir` 所印出的那一個：在普通的、複製（clone）下來的儲存庫裡是 `.git/four-loops/journal.jsonl`。因此它從不提交；這樣一份儲存庫的各工作樹共用它，其中一個移除之後，它依然留存。子模組有自己的紀事。什麼也不會傳送到任何地方。

在 git 之外沒有紀事，什麼也不記錄。

## 一行

每個事件佔一行，是一個 JSON 物件：

```json
{"at":"2026-12-22T14:03:11Z","what":"remark given","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here."}
{"at":"2026-12-22T14:09:40Z","what":"remark asked","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order"}
{"at":"2026-12-22T14:10:02Z","what":"remark kept","session":"5f0c","root":"/home/me/groceries","file":"src/basket/checkout.py","line":12,"name":"TransactionManager","word":"transaction","concept":"Order","said":"The bank calls it so."}
{"at":"2026-12-22T15:20:00Z","what":"claim broken","root":"/home/me/groceries","name":"PaidOnce","concept":"Order","said":"An order is paid at noon, and again at one."}
{"at":"2026-12-22T15:24:30Z","what":"question asked","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"claim PaidOnce"}
{"at":"2026-12-23T08:02:19Z","what":"question answered","choice":"1","recommended":true,"claim":"PaidOnce","root":"/home/me/groceries","name":"order-paid-once","concept":"Order","said":"I would have ordered again by then."}
{"at":"2026-12-23T08:31:07Z","what":"entry accepted","root":"/home/me/groceries","concept":"Order"}
{"at":"2026-12-23T08:31:44Z","what":"claim holds","root":"/home/me/groceries","name":"PaidOnce","concept":"Order"}
{"at":"2026-12-23T18:00:05Z","what":"mark","event":1,"mark":"wrong","said":"The word is the bank's."}
```

各鍵依此次序出現，沒有值的鍵略去：

| 鍵 | 內容 |
|---|---|
| `at` | 何時，以世界標準時間計，精確到秒 |
| `what` | 發生了什麼，為[下文](#記錄什麼)所列的值之一 |
| 只屬於某一個 `what` 值的鍵 | 它們跟在其後，見[下文](#回答和標註的鍵) |
| `session` | 程式代理人的工作階段，已知時才有：即告知[掛鉤](hook.md)的那個工作階段；若是命令，則為變數 `CLAUDE_CODE_SESSION_ID` 所指的工作階段，Claude Code 在其 shell 中設定該變數 |
| `agent` | 子代理人，由子代理人所為時才有 |
| `root` | 專案在其工作樹中的絕對路徑 |
| `file` | 檔案，從 `root` 算起，以 `/` 分隔 |
| `line` | 該檔案中的行號，從 1 起 |
| `name` | 所涉的名字：程式碼中的名字、論斷的名字或提問的名字 |
| `word` | 名字所含有的詞，或所詢問的詞 |
| `concept` | 概念，以其標題指稱；[跨概念](claims.md#跨概念的論斷)的論斷則略去 |
| `said` | 提醒、原因、反例，或負責人的話 |

## 記錄什麼

`what` 的第一個詞，是工具的一個部分，紀事按它計數。

| `what` | 何時 |
|---|---|
| `remark given` | 代理人就其所新增的名字得到[一則提醒](advice.md#關於名字的提醒)；`said` 是該提醒。同一則提醒若在了結之前再次給予同一個代理人，例如名字取走後又寫回，便另留一行，但仍是一則提醒：只[計](#負責人讀到什麼)一次。 |
| `remark asked` | 代理人的一輪結束時，要求它改正名字，或說明名字為何保留。 |
| `remark mended` | 代理人的一輪結束時，名字已不在其檔案裡。 |
| `remark kept` | 代理人[說明了](advice.md#說明名字為何保留)名字為何保留；`said` 是原因。 |
| `remark unanswered` | 已經問過代理人，而它再次結束一輪時，名字還在，也沒有原因。 |
| `word asked` | 有人[詢問](advice.md#詢問)一個詞的含義；`word` 是該詞或片語。[列出每一個名字](advice.md#不帶詞)並不詢問任何詞，不予記錄。 |
| `claim broken` | 一條此前未被推翻的[論斷](claims.md)被推翻；`name` 是該論斷，`said` 是反例。 |
| `claim holds` | 一條曾被推翻的論斷重新成立。 |
| `question asked` | 向負責人提出[一個提問](questions.md)，或以 `not yet` 收回一則回答；`name` 是其 id，`concept` 是其主題，`said` 是其來由。 |
| `question answered` | 負責人作了回答；`said` 是負責人的話。對同一個提問的另一則回答，另佔一行。 |
| `question withdrawn` | 提問已移除。 |
| `entry accepted` | 負責人認可了一個概念的文字；`said` 是負責人的話。 |
| `entry declined` | 負責人婉拒了它；`said` 是負責人的話。 |
| `wall crossed` | 一處匯入穿過了一堵此前未穿過的[牆](walls.md)；`name` 是所匯入的東西，`concept` 是該檔案所在資料夾的概念，若是共用資料夾裡的檔案，則是所匯入的概念。 |
| `wall mended` | 一處穿牆已不在。 |
| `mark` | 負責人標註了一個事件；`said` 是負責人的話。 |

`remark mended`、`remark kept` 和 `remark unanswered` 了結一則提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>。每則了結的提醒各有自己的一行，即使一個原因了結了好幾則。凡是接續一則提醒的行，都重複說明該提醒的鍵，即 `agent`、`root`、`file`、`line`、`name`、`word` 和 `concept`；其 `session` 是該提醒的工作階段，唯有 `remark kept` 不同，它給出的是說明原因的那一方的工作階段。

`four-loops check` 在論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>或匯入有變化時記錄，而不是每次執行都記錄：一條論斷連續三天處於被推翻的狀態，其間檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>執行了五十次，也只是一個事件。什麼有了變化，根據同一工作樹裡關於該論斷的最後一行來判斷，或關於該檔案中該匯入的最後一行。因此，一條論斷在兩個工作樹裡被推翻，是兩個事件，而[計數](#負責人讀到什麼)只當作一次推翻。

紀事無法寫入時，做了應記之事的一方照常繼續，一聲不響：掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>、`ask`、`check`、`question`、`accept` 和 `decline` 都是如此。

### 回答和標註的鍵

| `what` | 鍵 | 內容 |
|---|---|---|
| `question answered` | `choice` | `"1"`、`"2"` 或 `"neither"` |
| | `recommended` | 所選的是否為所推薦的結局；沒有推薦時略去 |
| | `replaced` | 展示推薦之後，若以此選擇取代了另一選擇，則為 `true`，否則略去 |
| | `relayed` | 若由代理人記錄負責人在對話中所說的，則為 `true`，否則略去 |
| | `claim` | 因被推翻而引出該提問的論斷，若有的話 |
| `mark` | `event` | 所標註事件的[編號](#事件的編號) |
| | `mark` | `"right"`（對）或 `"wrong"`（錯） |

## 一行如何寫入

一行以一次寫入整行附加，因此幾個工作階段可以同時寫入，而不遺失任何東西。資料夾和檔案若不存在，便予以建立。換行字元在行之前，而不在行之後：一行若被截斷，例如因為磁碟已滿，便獨自留在那裡，下一個事件不會與它連在一起。因此檔案以一個空行開頭，且不以換行字元結尾。檔案從不從頭重寫：沒有事件會更改或移除。

## 無法解讀的行

無法解讀的行會略過，並留在檔案裡：或是被截斷的行；或是另一版本的 four-loops 所寫的行，其 `what` 的值為本版本所不識，例如 `remark dropped`，早先的一個版本這樣記錄關於一次從未完成的編輯的提醒：該提醒於是顯示為未了結。`four-loops journal` 會說明有多少這樣的行。不認識的鍵也會略過，而它所在的行照樣計數。

## 事件的編號

事件的編號，是它那一行從檔案開頭數起的位次，從 1 起。空行沒有位次；其他每一行都有，標註和無法解讀的行也在內。行只在末尾新增，因此編號永不改變。

## 標註

標註與別的行一樣，也是一行，以編號指名它的事件。一個事件以最後一次標註為準。標註所指的編號若不屬於任何事件，例如屬於另一則標註，則不算數。

`four-loops journal mark <number> <right|wrong> [<words>]` 標註一個事件，並把它連同標註一起展示。它只歸負責人：它需要終端機，而且[掛鉤](hook.md#shell-命令遭到的拒絕)拒絕代理人使用它。下列情形以 1 結束，原因寫入標準錯誤：編號不屬於任何事件；在 git 之外；以及紀事無法讀取或寫入。

## 負責人讀到什麼

`four-loops journal` 先印出計數，再印出最近的二十個事件，取自目前資料夾所在的 git 儲存庫。該儲存庫不必是 four-loops 的專案。就上面那些行，它印出：

```text
since 2026-12-22: 8 events
remarks: 1 given, 0 mended, 1 kept, 0 unanswered, 0 open; you marked 1: 0 right, 1 wrong
words: 0 asked
claims: 1 broken, 1 holding again; since they broke, 1 had the question answered, 1 the entry accepted
questions: 1 asked, 1 answered, 0 withdrawn, 0 open; 1 of 1 took the recommendation, 0 after seeing it
entries: 1 accepted, 0 declined
walls: 0 crossed, 0 mended
1  2026-12-22T14:03:11Z  remark given  TransactionManager (transaction, Order)  src/basket/checkout.py  wrong: The word is the bank's.
3  2026-12-22T14:10:02Z  remark kept  TransactionManager (transaction, Order)  src/basket/checkout.py
4  2026-12-22T15:20:00Z  claim broken  PaidOnce  -
5  2026-12-22T15:24:30Z  question asked  order-paid-once  -
6  2026-12-23T08:02:19Z  question answered  order-paid-once  -
7  2026-12-23T08:31:07Z  entry accepted  Order  -
8  2026-12-23T08:31:44Z  claim holds  PaidOnce  -
```

- **第一行**給出第一個事件的日期和事件的數目，標註不計在內。若有些行無法解讀，便以其數目結尾：`since 2026-12-22: 8 events; not read: 2 lines`（自 2026-12-22 起：8 個事件；無法解讀：2 行）。沒有任何事件時，它是 `no event yet`（尚無事件），其後除無法解讀的行之外什麼也沒有，如 `no event yet; not read: 2 lines`。
- **每個部分一行**，從未有過動靜的也在內。負責人若標註過該部分的事件，該行便以標註了多少、如何標註來結尾。標註兩次的事件只計一次。
- **最近的二十個事件**，最早的在先：編號、`at`、`what`、名字，沒有名字則為詞，再沒有則為概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，然後是檔案，以及標註連同負責人的話。提醒所涉的名字之後，圓括號裡是它所含有的詞，以及避開或擁有該詞的概念。`-` 代表不存在的主題或檔案。`remark asked` 略去，因為其中沒有什麼可供評判，其編號也隨之跳過。所說的話不顯示：檔案中的那一行以 `said` 儲存著它。

| 部分 | 其計數說明什麼 |
|---|---|
| `remarks` | 給出的提醒，以及每一則如何了結。*Open*（未了結）是尚未了結的：這一輪還在繼續，或已經中斷，或工作樹已不在。一則提醒曾經詢問過，這件事在檔案裡，既不在計數裡，也不在清單裡。 |
| `words` | 所詢問的詞。 |
| `claims` | 論斷被推翻了多少次，重新成立了多少次。然後，在這些推翻之中，有多少次之後，該論斷所引出的提問得到了回答，又有多少次之後，同一概念的詞條得到了認可。沒有論斷被推翻時，這後一半略去。 |
| `questions` | 每個提問只計一次，按其 id 和最後發生在它身上的事：只是提出而再無下文的，為 *open*（待答）。然後，對於有推薦的提問，在其回答之中，有多少選了所推薦的，其中又有多少是在負責人看到推薦之後，取代了另一則回答。沒有這樣的回答時，這後一半略去。 |
| `entries` | 所認可的詞條，以及所婉拒的提議。 |
| `walls` | 新出現的穿牆，以及已消失的穿牆。 |

論斷的一次推翻，或一個檔案中一處匯入的穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>，不論檢查在多少個工作樹裡發現它，都只計一次：從說到它的第一個事件起，直到檢查在其中任何一個工作樹裡發現該論斷重新成立，或該穿牆已不在。因此，在一個工作樹裡修復了的，若有一個新的工作樹建立於改動到達其分支之前，又發現了它，便再計一次。檢查若在一個工作樹裡執行，而那裡從未發現過這次推翻，則什麼也不記錄，也不了結它。

有兩件事，計數分辨不出：

- **同一儲存庫的兩個專案**，各有自己的 `four-loops.toml`，合在一起計數。一條論斷、一處匯入或一個提問，若在兩者中名字都相同，便算作一個：概念 *Order*（訂單）的 `PaidOnce` 先在一個專案裡被推翻，後在另一個專案裡被推翻，算一次推翻。
- **留在一個已丟棄的工作樹裡的推翻**，在那裡永遠不會修復。同一條論斷過了幾個星期，因別的原因再次被推翻時，後一次會當作頭一次，計數不會增加。如此下去，直到該論斷在某個檢查曾發現它被推翻的工作樹裡得到修復為止。穿牆也是如此。

在 git 之外，它印出 `no journal: this folder is in no git repository`（沒有紀事：此資料夾不在任何 git 儲存庫裡），狀態為 0。

<!-- translates b4e98725305a1505bd9ebfae727c480fe429b300 -->
