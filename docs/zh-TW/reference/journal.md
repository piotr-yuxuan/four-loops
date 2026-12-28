# 紀事

紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>記錄 four-loops 的每個部分做了什麼，以及結果如何。負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>用 `four-loops journal` 來讀，並標註事件是對是錯，以便[弄清 four-loops 是否有用](../how-to/find-out-whether-it-helps.md)。

| 想知道 | 閱讀 |
|---|---|
| 存在哪個檔案裡，由誰共用 | [它在哪裡](#它在哪裡) |
| 每行各個鍵的內容 | [一行](#一行)，以及[回答和標註的鍵](#回答和標註的鍵) |
| 記錄哪些事件，何時記錄 | [記錄什麼](#記錄什麼) |
| `four-loops journal` 印出什麼，每項計數包括什麼 | [負責人讀到什麼](#負責人讀到什麼) |
| 如何標註事件 | [標註](#標註)，憑[其編號](#事件的編號) |
| 檔案如何寫入，哪些內容會略過 | [每行如何寫入](#每行如何寫入)、[無法解讀的行](#無法解讀的行) |

## 它在哪裡

紀事存為檔案 `four-loops/journal.jsonl`，位於 git 儲存庫的公共資料夾裡，即 `git rev-parse --git-common-dir` 所印出的那一個：在一般複製（clone）下來的儲存庫裡，便是 `.git/four-loops/journal.jsonl`。所以它從不提交；這樣一份儲存庫的各工作樹共用同一份紀事，移除其中一個，紀事依然留存。子模組有自己的紀事。任何內容都不向外傳送。

git 之外沒有紀事，什麼也不記錄。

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
| 某個 `what` 值獨有的鍵 | 跟在 `what` 之後，見[下文](#回答和標註的鍵) |
| `session` | 程式代理人的工作階段，已知才有：即[掛鉤](hook.md)獲知的那個工作階段；若是命令，則為變數 `CLAUDE_CODE_SESSION_ID` 所指的工作階段，該變數由 Claude Code 在其 shell 中設定 |
| `agent` | 若由子代理人所為，即該子代理人 |
| `root` | 專案在其工作樹中的絕對路徑 |
| `file` | 檔案，從 `root` 算起，以 `/` 分隔 |
| `line` | 該檔案中的行號，從 1 起 |
| `name` | 所涉的名字：程式碼中的名字、論斷的名字或提問的名字 |
| `word` | 名字所含的詞，或所詢問的詞 |
| `concept` | 概念，以其標題指稱；[跨概念](claims.md#跨概念的論斷)的論斷則略去 |
| `said` | 提醒、原因、反例，或負責人的話 |

## 記錄什麼

`what` 的第一個詞指工具的某個部分，紀事即依部分計數。

| `what` | 何時 |
|---|---|
| `remark given` | 代理人新增名字，因而得到[一則提醒](advice.md#關於名字的提醒)；`said` 是提醒的文字。提醒了結之前，若再次給予同一個代理人，例如名字刪去後又寫回，便另記一行，但仍是一則提醒：只[計](#負責人讀到什麼)一次。 |
| `remark asked` | 代理人一輪結束時，要求它改正名字，或說明名字為何保留。 |
| `remark mended` | 代理人一輪結束時，名字已不在檔案裡。 |
| `remark kept` | 代理人[說明了](advice.md#說明名字為何保留)名字為何保留；`said` 是原因。 |
| `remark unanswered` | 已經問過代理人，它再次結束一輪時，名字仍在，也沒有說明原因。 |
| `word asked` | 有人[詢問](advice.md#詢問)詞的含義；`word` 是該詞或片語。[列出每一個名字](advice.md#不帶詞)，並沒有詢問哪個詞，不予記錄。 |
| `claim broken` | 此前未被推翻的[論斷](claims.md)被推翻；`name` 是論斷，`said` 是反例。 |
| `claim holds` | 曾被推翻的論斷重新成立。 |
| `question asked` | 向負責人提出[一個提問](questions.md)，或以 `not yet` 收回回答；`name` 是其 id，`concept` 是其主題，`said` 是其來由。 |
| `question answered` | 負責人作了回答；`said` 是負責人的話。同一提問再次回答，另佔一行。 |
| `question withdrawn` | 提問已移除。 |
| `entry accepted` | 負責人認可了某個概念的文字；`said` 是負責人的話。 |
| `entry declined` | 負責人婉拒了某個概念的文字；`said` 是負責人的話。 |
| `wall crossed` | 有匯入穿過了此前未穿過的[牆](walls.md)；`name` 是所匯入的內容，`concept` 是檔案所在資料夾的概念，檔案若在共用資料夾裡，則是所匯入的概念。 |
| `wall mended` | 某處穿牆已不在。 |
| `mark` | 負責人標註了某個事件；`said` 是負責人的話。 |

`remark mended`、`remark kept` 和 `remark unanswered` 都表示提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>了結。每了結一則，各記一行，即使好幾則是同一個原因了結的。一則提醒的後續各行，都重複用來說明它的鍵，即 `agent`、`root`、`file`、`line`、`name`、`word` 和 `concept`；`session` 也沿用提醒的工作階段，唯有 `remark kept` 記的是說明原因者的工作階段。

論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>或匯入有了變化，`four-loops check` 才記錄，並非每次執行都記錄：論斷被推翻，三天未曾改正，其間檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>執行了五十次，也只是一個事件。有無變化，以同一工作樹裡該論斷的最後一行為準，或以該檔案中該匯入的最後一行為準。所以論斷在兩個工作樹裡被推翻，便是兩個事件，[計數](#負責人讀到什麼)卻只當作一次推翻。

紀事即使無法寫入，該做的事也照常做下去，不作提示：掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>、`ask`、`check`、`question`、`accept` 和 `decline` 都是如此。

### 回答和標註的鍵

| `what` | 鍵 | 內容 |
|---|---|---|
| `question answered` | `choice` | `"1"`、`"2"` 或 `"neither"` |
| | `recommended` | 所選的是否即所推薦的結局；沒有推薦則略去 |
| | `replaced` | 展示推薦之後才改選此項，則為 `true`，否則略去 |
| | `relayed` | 由代理人記下負責人在對話中所說的，則為 `true`，否則略去 |
| | `claim` | 提問若因論斷被推翻而起，即該論斷 |
| `mark` | `event` | 所標註事件的[編號](#事件的編號) |
| | `mark` | `"right"`（對）或 `"wrong"`（錯） |

## 每行如何寫入

每行都一次寫完，整行附加，所以幾個工作階段同時寫入，也不會遺失什麼。資料夾和檔案若不存在，便予建立。換行字元在行之前，不在行之後：磁碟已滿之類的緣故若使某行截斷，這一行便獨自留在那裡，下一個事件不會與它相連。所以檔案以空行開頭，末尾沒有換行字元。檔案從不從頭重寫：事件既不更改，也不移除。

## 無法解讀的行

無法解讀的行會略過，但仍留在檔案裡：或是截斷的行；或是另一版本的 four-loops 所寫，`what` 的值為本版本所不識，例如 `remark dropped`：編輯若終未做成，早先某個版本便這樣記下關於它的提醒，這則提醒如今便顯示為未了結。`four-loops journal` 會說明這樣的行有多少。不認識的鍵也會略過，所在的行照樣計數。

## 事件的編號

事件的編號，即其所在行從檔案開頭數起的位次，從 1 起。空行不計位次，其他各行都計，標註和無法解讀的行也在內。新行只加在末尾，所以編號永不改變。

## 標註

標註與別的行一樣，也是一行，以編號指明所標的事件。同一事件以最後一次標註為準。所寫的編號若不屬於任何事件，例如屬於另一則標註，標註便不算數。

`four-loops journal mark <number> <right|wrong> [<words>]` 標註事件，並把事件連同標註一起展示。這道命令只歸負責人：須在終端機上使用，代理人若要使用，[掛鉤](hook.md#拒絕哪些-shell-命令)便會拒絕。下列情形以 1 結束，原因寫入標準錯誤：編號不屬於任何事件；在 git 之外；紀事無法讀取或寫入。

## 負責人讀到什麼

`four-loops journal` 先印出計數，再印出最近的二十個事件，取自目前資料夾所在的 git 儲存庫。這個儲存庫不必是 four-loops 的專案。以上面那些行為例，印出如下：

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

- **第一行**寫明第一個事件的日期和事件的數目，標註不計在內。若有無法解讀的行，末尾註明行數：`since 2026-12-22: 8 events; not read: 2 lines`（自 2026-12-22 起：8 個事件；無法解讀：2 行）。若一個事件也沒有，則為 `no event yet`（尚無事件），其後至多註明無法解讀的行數，如 `no event yet; not read: 2 lines`。
- **每個部分一行**，從未有過動靜的也在內。負責人若標註過該部分的事件，行末便註明標註了多少，對錯各幾。標註兩次的事件只計一次。
- **最近的二十個事件**，最早的在先：依次為編號、`at`、`what`、名字（沒有名字則寫詞，再沒有則寫概念<sup>[📚](../lexicon.md#概念 "concept")</sup>）、檔案，以及標註連同負責人的話。提醒所涉的名字之後，圓括號裡是名字所含的詞，以及避開或擁有該詞的概念。主題或檔案若不存在，寫作 `-`。`remark asked` 沒有什麼可供評判，所以略去，編號也隨之跳過。說了什麼，這裡不顯示，見檔案中那一行的 `said`。

| 部分 | 計數說明什麼 |
|---|---|
| `remarks` | 給出的提醒，以及每一則如何了結。*Open*（未了結）指尚未了結的：這一輪或還在繼續，或已經中斷，或工作樹已不在。提醒可曾問過，檔案裡寫著，計數和清單裡都沒有。 |
| `words` | 所詢問的詞。 |
| `claims` | 論斷被推翻了多少次，重新成立了多少次。後一半說明：這些推翻當中，有多少次在事後回答了論斷所引出的提問，又有多少次在事後認可了同一概念的詞條。若沒有論斷被推翻，後一半略去。 |
| `questions` | 每個提問只計一次，以其 id 和最後一次變動為準：提出之後再無下文的，為 *open*（待答）。後一半說明：提問若有推薦，其回答當中有多少選了所推薦的，這些回答裡又有多少是負責人看到推薦之後才改選的。若沒有這樣的回答，後一半略去。 |
| `entries` | 所認可的詞條，以及所婉拒的提議。 |
| `walls` | 新出現的穿牆，以及已消失的穿牆。 |

論斷的一次推翻，或同一檔案中同一匯入的穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>，不論檢查在多少個工作樹裡發現，都只計一次：從首次記下它的事件起，到檢查在其中任一工作樹裡發現論斷重新成立或穿牆已不在為止。所以，某個工作樹裡雖已修復，若有新的工作樹在改動到達其分支之前便已建立，又發現了它，便再計一次。從未發現過這次推翻的工作樹，在那裡執行檢查，什麼也不記錄，也不算了結。

有兩種情形，計數分辨不出：

- **同一儲存庫的兩個專案**，雖各有自己的 `four-loops.toml`，仍合在一起計數。論斷、匯入或提問，在兩者中名字若都相同，便算作一個：概念 *Order*（訂單）的 `PaidOnce` 先在一個專案裡被推翻，後在另一個專案裡被推翻，只算一次推翻。
- **推翻若留在已丟棄的工作樹裡**，便永遠不會在那裡修復。過了幾個星期，同一個論斷因別的原因再次被推翻，後一次便當作頭一次，計數不會增加。如此下去，直到論斷在某個曾經發現它被推翻的工作樹裡修復為止。穿牆也是如此。

在 git 之外，這道命令印出 `no journal: this folder is in no git repository`（沒有紀事：此資料夾不在任何 git 儲存庫裡），狀態為 0。

<!-- translates b4e98725305a1505bd9ebfae727c480fe429b300 -->
