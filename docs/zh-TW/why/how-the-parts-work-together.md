# 各部分如何協作

**four-loops 是八個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>，一切都從您認可<sup>[📚](../lexicon.md#認可 "accept")</sup>過的文字開始**。代理人寫程式碼時所遇到的，由此而出；含義改變時所發生的，歸流於此。從頭到尾，您只開口兩次：一次挑選，一次認可。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/eight-parts-dark.svg">
  <img alt="概念存放您認可過的詞條。代理人動筆時所遇到的，都由此而出：詞彙頁、建議和牆。含義改變時，論斷找到一個案例，提問把它送到您面前，認可收下您的點頭，詞條隨之改變。紀事為發生過的事記上一行。" src="../diagrams/eight-parts-light.svg">
</picture>

第八個，**Journal**（紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>），為每一則提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>、每一次提問<sup>[📚](../lexicon.md#提問 "question")</sup>、每一條被推翻的論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>、每一次穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>和每一次認可記上一行，連同後來如何；這樣您判斷這工具是否有用，憑的是發生過的事。

## 八個概念，各有用途

| 概念 | 用途 | 您看得見的部分 |
|---|---|---|
| **Concept**（概念） | 用您的話，說出專案的每個想法是做什麼用的 | *詞條*，即 `CONCEPT.md`，例如 `src/groceries/basket/CONCEPT.md` |
| **Page**（詞彙頁） | 在每個代理人動筆之前，把專案的詞交給它 | 在 `AGENTS.md` 裡，每個概念一行；代理人用 Claude Code 內建工具開啟某個概念資料夾裡的檔案時，則是整份詞條 |
| **Wall**（牆） | 讓每個概念在程式碼裡只有一處 | 一則錯誤，點明哪一處匯入從一個概念的資料夾伸進另一個，以及這段程式碼該放在哪裡 |
| **Claim**（論斷） | 找出定義在哪裡自相矛盾 | 詞條裡的句子，用 Alloy 寫在 `CONCEPT.als` 裡，以及推翻某一句的案例 |
| **Question**（提問） | 把決定送到您面前，用您最能拿定主意的形式 | 一個有兩種結局的小案例；推薦意見，在您回答之後才來 |
| **Acceptance**（認可） | 讓含義始終是您的 | 凡與您認可過的文字有出入的，都顯示為等候您 |
| **Advice**（建議） | 代理人把一個詞用進名字時，告訴它這個詞在這裡是什麼意思 | 一則什麼也不禁止的提醒，以及它那一輪結束時的一句問話 |
| **Journal**（紀事） | 讓您知道這工具是否有用 | `four-loops journal`，由您標註對錯 |

## 把它們連起來的

- **每一個都可以撇開其餘的來解釋**。*Claim* 說：這個句子被推翻了，案例在此。*Question* 收下一個案例和兩種結局<sup>[📚](../lexicon.md#結局 "ending")</sup>，誰送來的都行。
- **誰也不呼叫誰**。倘若由 *Claim* 來寫提問，那麼撇開其中一個，另一個就誰也看不懂、改不動了。
- **把它們連起來的，寫在它們之間**：*論斷一被推翻，便發出提問，附上推翻它的案例*。four-loops 沿用 [Daniel Jackson](concept-design.md) 的說法，稱之為**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>。每個同步是 `src/syncs/` 裡的一個檔案，唯有這個資料夾可以匯入每個概念。

如今的同步有這些：

| 每當 | 便 | 您在何處遇見 |
|---|---|---|
| 一份詞條新增或改動 | *Page* 寫下它的那一行，以及它資料夾的那一份檔案；*Wall* 把它的資料夾計算在內 | `four-loops page`，以及您在 `four-loops accept` 裡的點頭 |
| | *Acceptance* 把它顯示為等候您 | `four-loops check` |
| 您正要認可 | *Claim* 說出論斷是否成立 | `four-loops accept` |
| 一條論斷被推翻 | *Question* 收下推翻它的案例 | `four-loops question ask`，由 `check` 告訴代理人去執行 |
| 您回答 | 代理人把您選的那句話寫進提議；那個結局若沒有給出句子，它便修改程式碼或論斷；您答的若是 `neither`，接下來如何，由您自己的話來說 | Claude 的對話方塊，經由技能 `open-questions`，或 `four-loops question answer` |
| 代理人編輯詞條 | 編輯遭到拒絕，代理人得知應當提議 | Claude Code，經由專案的設定和[掛鉤](../reference/hook.md) |
| 子代理人啟動時沒有專案的指令 | *Page* 把詞彙頁交給它 | 同一個掛鉤 |
| 代理人新添一個名字，裡頭有某個概念的詞 | *Advice* 告訴它這個詞在這裡是什麼意思 | 同一個掛鉤 |
| 代理人結束一輪，而這樣的名字還在 | *Advice* 請它改掉這個名字，或者說明為何留著，只問一次 | 同一個掛鉤，以及 `four-loops keep` |
| 有人問起一個詞，發出一則提醒，推翻一條論斷，穿過一堵牆，送出一次提問，認可或婉拒一份文字 | *Journal* 為它記上一行 | `four-loops journal` |

**同步發生在命令執行或掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>被呼叫之時**，因為沒有什麼東西一直醒著，替您盯著檔案。每次提交之前都有 `four-loops check`，緣故就在這裡：凡是脫節的，不論是誰弄的，它都找得出來。

## 跟著程式碼的一次編輯走一遍

您對代理人說：*讓我把上星期買過的再買一遍*。程式就是[一個想法，一個名字](one-idea-one-name.md)裡的那個。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-edit-dark.svg">
  <img alt="工作階段一開始，詞彙頁便告訴代理人，Basket 裝的是您正打算買的東西。代理人把 Order 匯入 basket；檢查點明了穿牆的那處匯入；代理人寫出一個同步，檢查通過。" src="../diagrams/one-edit-light.svg">
</picture>

1. **代理人先讀到您的詞**。詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>有 *Basket*（購物籃）的一行，所以代理人知道，正打算買的東西在這裡有名字，也有位置：

   ```markdown
   - **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
   ```

2. **它穿了牆**。上星期的商品在一張訂單裡，於是它把那個型別帶到自己正在寫的地方，`from groceries.order import Order`；檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>點明了這一行，以及三條出路：

   ```console
   error: wall: src/groceries/basket/again.py:3: `groceries.order.Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
   ```

   單憑這一處匯入，*Basket* 離了 *Order*，便再也無法閱讀、測試或改動。

3. **它把這一行搬到該去的地方**。*When an order is bought again, its items join the basket*（訂單再買一遍時，其中的商品併入購物籃），這句話不屬於兩個概念中的任何一個，所以它有自己的檔案：

   ```python
   # src/groceries/syncs/buying_again.py: when an order is bought again, its items join the basket.
   from groceries.basket import Basket
   from groceries.order import Order


   def buy_again(basket: Basket, last: Order) -> None:
       basket.put(last.items)
   ```

您什麼也沒有做，螢幕上顯示的是牛奶、雞蛋和麵包，您付的也正是它們的錢。

### 倘若代理人偏要寫一個 `CartManager`

- **什麼也不會報錯**。一個新型別，若不從 *Basket* 匯入任何東西，便沒有穿牆，詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>也沒有改動。
- **在 Claude Code 裡，代理人會在編輯結果的旁邊得到告知**：

  ```text
  `CartManager` (src/groceries/order/again.py): *Basket* avoids *cart* and says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else (src/groceries/basket/). Keep the name only if it means something else here.
  ```

- **判斷由它來做，因為程式看得見詞，看不見用意**。到它這一輪結束時，名字若還在，便請它改掉，或者說明為何留著，只問一次，例如 `four-loops keep CartManager 'The shop calls its service so.'`。
- **許多提醒並不適用**，那麼名字就留著。

## 跟著含義的一次改變走一遍

您說：*我已經付了錢的訂單，讓我再添些牛奶*。*Order*（訂單）的詞條裡，沒有這回事。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-change-of-meaning-dark.svg">
  <img alt="代理人提議：已付的訂單可以再添商品；檢查發現，「一張訂單只付一次錢」這句話被推翻了；代理人把一個有兩種結局的故事送到您面前；您回答；代理人把您那句話寫進提議，由您認可。" src="../diagrams/one-change-of-meaning-light.svg">
</picture>

1. **代理人提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，卻不得編輯**。它在詞條旁邊把全文重寫一遍，多出一個動作，*add (order, item)：已付的訂單也收下這件商品，並等候再次付款*，還用 Alloy 同樣寫出。其餘的代理人，一律照您認可過的文字繼續工作。

2. **一個句子被推翻了**。詞條早就說了 *An order is paid once*（一張訂單只付一次錢），求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>卻找到一張付過錢、如今卻沒有任何付款的訂單：

   ```console
   ...
   error: claim: src/groceries/order/CONCEPT.proposed.als:28: PaidOnce breaks: "An order is paid once."
     pre = State$2, post = State$3, o = Order$3
     State$2: placed Order$3; payment ..., Order$3 -> Voucher$0
     State$3: placed Order$3; payment ...
     ...
     four-loops question ask <id> --claim order.PaidOnce
   ```

   代理人大可把那句話刪掉，不費吹灰之力，錯誤便消失了。一張訂單*是*什麼，如今成了未決之事，而這件事歸您。

3. **您收到案例，講的是您自己也可能遇上的事**：

   ```text
   You order eggs on Monday evening, and pay 220p. On Tuesday morning you ask for milk to be added to that order,
   and pay for it. On Wednesday you look up what you paid.

   1. The list shows one order, eggs and milk, paid on Tuesday. Nothing says any more that you paid on Monday.
      The entry would then say: "An order that is paid may take more items, and is then paid again."

   2. The list shows two orders: eggs, paid on Monday, and milk, paid on Tuesday.
      The entry would then say: "An order that is paid takes no more items: what comes later is a new order."
   ```

4. **您回答 `2`，到這時才讀到代理人原本會推薦什麼**。有待答的提問時，`check` 會說它在等候您，但不會失敗。

5. **您認可文字**。`four-loops accept` 說論斷都成立，然後顯示改動的那一行：

   ```text
   ---- CONCEPT.md
     ## Operational principle
   + An order that is paid takes no more items: what comes later is a new order.
   ...
   > yes
   Accepted: Order.
   ```

6. **其餘的，都隨您的點頭而來**。提議取代詞條，詞彙頁重新寫過，命令最後給出一行 `git`，把這一切儲存下來，由您去執行。程式碼排在最後：就在您見過的那個同步裡，添幾行而已。

您總共只鍵入了兩行，一行挑選，一行認可。[為什麼只有您能認可含義](why-only-you-accept.md)說明為何兩行都沒有留給代理人，[論斷的價值](what-a-claim-is-worth.md)說明求解器的話可以信到幾分。

<!-- translates b46e248397419883c488144efdc489792b8a9ec6 -->
