# 各部分如何協作

**four-loops 由八個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>組成，凡事都從您認可<sup>[📚](../lexicon.md#認可 "accept")</sup>過的文字起頭**。代理人寫程式碼時遇見的種種，由此而出；含義一變，生出的種種又歸流於此。從頭到尾，您只開口兩次：一次挑選，一次認可。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/eight-parts-dark.svg">
  <img alt="概念存放您認可過的詞條。代理人動筆時所遇到的，都由此而出：詞彙頁、建議和牆。含義改變時，論斷找到一個案例，提問把它送到您面前，認可收下您的點頭，詞條隨之改變。紀事為發生過的事記上一行。" src="../diagrams/eight-parts-light.svg">
</picture>

第八個是 **Journal**（紀事<sup>[📚](../lexicon.md#紀事 "journal")</sup>）：每有一則提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>、一次提問<sup>[📚](../lexicon.md#提問 "question")</sup>、一條論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>被推翻、一次穿牆<sup>[📚](../lexicon.md#牆 "wall")</sup>、一次認可，它都記上一行，連同後來如何；這工具有沒有用，您便可憑發生過的事來判斷。

## 八個概念，各有用途

| 概念 | 用途 | 您看得見的部分 |
|---|---|---|
| **Concept**（概念） | 用您的話說明，專案裡每個想法是做什麼用的 | *詞條*，即 `CONCEPT.md`，例如 `src/groceries/basket/CONCEPT.md` |
| **Page**（詞彙頁） | 每個代理人動筆之前，先把專案的詞語交給它 | `AGENTS.md` 裡每個概念一行；代理人用 Claude Code 內建的工具開啟某個概念資料夾裡的檔案，見到的便是整份詞條 |
| **Wall**（牆） | 讓每個概念在程式碼裡只佔一處 | 一則錯誤，點明哪一處匯入從一個概念的資料夾伸進了另一個，這段程式碼又該放在哪裡 |
| **Claim**（論斷） | 找出定義自相矛盾之處 | 詞條裡的句子，用 Alloy 寫在 `CONCEPT.als` 裡；還有推翻某一句的案例 |
| **Question**（提問） | 以您判斷得最準的形式，把決定送到您面前 | 一個小案例，兩種結局；您回答之後，才見到推薦意見 |
| **Acceptance**（認可） | 讓含義始終由您說了算 | 凡與您認可過的文字有出入之處，都顯示為等候您 |
| **Advice**（建議） | 代理人拿一個詞來取名，便告訴它這個詞在這裡是什麼意思 | 一則提醒，什麼也不禁止；它那一輪結束時，再問一句 |
| **Journal**（紀事） | 讓您知道這工具是否有用 | `four-loops journal`，由您標註對錯 |

## 彼此怎樣相連

- **每一個都可以單獨講明白，不必牽扯其餘**。*Claim* 說：這個句子被推翻了，案例在此。*Question* 收下一個案例和兩種結局<sup>[📚](../lexicon.md#結局 "ending")</sup>，誰送來的都行。
- **誰也不呼叫誰**。倘若提問由 *Claim* 來寫，撇開其中一個，另一個便沒有人看得懂、改得動了。
- **怎樣相連，寫在兩者之間**：*論斷一被推翻，便發出提問，附上推翻它的案例*。four-loops 沿用 [Daniel Jackson](concept-design.md) 的說法，稱之為**同步**<sup>[📚](../lexicon.md#同步 "synchronization")</sup>。同步各佔 `src/syncs/` 裡的一個檔案，唯有這個資料夾可以匯入所有概念。

現有的同步如下：

| 每當 | 便 | 您在哪裡見到 |
|---|---|---|
| 詞條新增或有改動 | *Page* 寫下它那一行，連同它資料夾裡的那份檔案；*Wall* 把它的資料夾也算進來 | `four-loops page`，以及您在 `four-loops accept` 裡點頭之時 |
| | *Acceptance* 把它顯示為等候您 | `four-loops check` |
| 您正要認可 | *Claim* 說出論斷是否成立 | `four-loops accept` |
| 論斷被推翻 | *Question* 收下推翻它的案例 | `four-loops question ask`，`check` 會要代理人去執行 |
| 您回答 | 代理人把您選中的那句話寫進提議；選中的結局若沒有附上句子，便修改程式碼或論斷；您若答 `neither`，接下來怎麼辦，便看您自己怎麼說 | Claude 的對話方塊，用技能 `open-questions`；或 `four-loops question answer` |
| 代理人編輯詞條 | 編輯遭到拒絕，並告訴它應當提議 | Claude Code，靠專案的設定和[掛鉤](../reference/hook.md) |
| 子代理人啟動，卻沒有得到專案的指令 | *Page* 把詞彙頁交給它 | 同一個掛鉤 |
| 代理人新添一個名字，裡頭有某個概念的詞 | *Advice* 告訴它這個詞在這裡是什麼意思 | 同一個掛鉤 |
| 代理人結束一輪，而這樣的名字還在 | *Advice* 請它改掉這個名字，或者說明為何留著，只問一次 | 同一個掛鉤，以及 `four-loops keep` |
| 有人問起一個詞，提醒發出，論斷被推翻，牆遭穿過，提問送出，文字經認可或婉拒 | *Journal* 各記一行 | `four-loops journal` |

**命令執行，或者掛鉤<sup>[📚](../lexicon.md#掛鉤 "hook")</sup>受到呼叫，同步才會發生**：並沒有什麼東西整天醒著，替您盯著檔案。每次提交之前要有 `four-loops check`，正是為此：凡有脫節，不論出自誰手，它都找得出來。

## 程式碼的一次編輯，從頭說起

您對代理人說：*我想把上星期買過的再買一遍*。程式就是[一個想法，一個名字](one-idea-one-name.md)裡的那個。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-edit-dark.svg">
  <img alt="工作階段一開始，詞彙頁便告訴代理人，Basket 裝的是您正打算買的東西。代理人把 Order 匯入 basket；檢查點明了穿牆的那處匯入；代理人寫出一個同步，檢查通過。" src="../diagrams/one-edit-light.svg">
</picture>

1. **代理人先讀到您的詞**。詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>裡有一行寫著 *Basket*（購物籃），代理人由此知道，正打算買的東西在這裡有名字，也有位置：

   ```markdown
   - **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
   ```

2. **它穿了牆**。上星期的商品在一張訂單裡，它便把那個型別搬到手邊來用，`from groceries.order import Order`；檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>點明這一行，也指出三條出路：

   ```console
   error: wall: src/groceries/basket/again.py:3: `groceries.order.Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
   ```

   多了這一處匯入，*Basket* 離了 *Order*，便讀不懂，測不了，也改不動了。

3. **它把這一行搬到該去的地方**。*When an order is bought again, its items join the basket*（訂單再買一遍，其中的商品便併入購物籃），這句話兩個概念都不歸，所以自成一個檔案：

   ```python
   # src/groceries/syncs/buying_again.py: when an order is bought again, its items join the basket.
   from groceries.basket import Basket
   from groceries.order import Order


   def buy_again(basket: Basket, last: Order) -> None:
       basket.put(last.items)
   ```

您什麼也沒有做。螢幕上是牛奶、雞蛋和麵包，您付的也正是這三樣的錢。

### 倘若代理人偏要寫一個 `CartManager`

- **不會出現任何錯誤訊息**。新型別不從 *Basket* 匯入任何東西，便沒有穿牆；詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>也沒有改動。
- **在 Claude Code 裡，編輯結果的旁邊會附上一句話，說給代理人聽**：

  ```text
  `CartManager` (src/groceries/order/again.py): *Basket* avoids *cart* and says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else (src/groceries/basket/). Keep the name only if it means something else here.
  ```

- **程式看得見詞，看不見用意，所以由代理人自己判斷**。它這一輪結束時，名字若還在，便請它改掉，或者說明為何留著，只問一次，例如 `four-loops keep CartManager 'The shop calls its service so.'`。
- **許多提醒並不適用**，名字留著便是。

## 含義的一次改變，從頭說起

您說：*我想往付過錢的訂單裡再添些牛奶*。*Order*（訂單）的詞條裡，卻沒有這回事。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-change-of-meaning-dark.svg">
  <img alt="代理人提議：已付的訂單可以再添商品；檢查發現，「一張訂單只付一次錢」這句話被推翻了；代理人把一個有兩種結局的案例送到您面前；您回答；代理人把您那句話寫進提議，由您認可。" src="../diagrams/one-change-of-meaning-light.svg">
</picture>

1. **代理人提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，卻不得編輯**。它在詞條旁邊把全文另寫一遍，添上一個動作，*add (order, item)：已付的訂單也收下這件商品，等候再次付款*，又用 Alloy 寫了出來。其餘的代理人，一律照您認可過的文字繼續工作。

2. **有個句子被推翻了**。詞條早已寫著 *An order is paid once*（一張訂單只付一次錢），求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>卻找出一張訂單，付過錢，如今名下一筆付款也沒有：

   ```console
   ...
   error: claim: src/groceries/order/CONCEPT.proposed.als:28: PaidOnce breaks: "An order is paid once."
     pre = State$2, post = State$3, o = Order$3
     State$2: placed Order$3; payment ..., Order$3 -> Voucher$0
     State$3: placed Order$3; payment ...
     ...
     four-loops question ask <id> --claim order.PaidOnce
   ```

   代理人大可刪掉那句話，錯誤便不費吹灰之力消失了。訂單究竟*是*什麼，如今懸而未決，而這件事歸您決定。

3. **案例送到您面前，講的是您自己也可能遇上的事**：

   ```text
   You order eggs on Monday evening, and pay 220p. On Tuesday morning you ask for milk to be added to that order,
   and pay for it. On Wednesday you look up what you paid.

   1. The list shows one order, eggs and milk, paid on Tuesday. Nothing says any more that you paid on Monday.
      The entry would then say: "An order that is paid may take more items, and is then paid again."

   2. The list shows two orders: eggs, paid on Monday, and milk, paid on Tuesday.
      The entry would then say: "An order that is paid takes no more items: what comes later is a new order."
   ```

4. **您回答 `2`，這才讀到代理人原本想推薦什麼**。有待答的提問，`check` 便說它在等候您，卻不會失敗。

5. **您認可文字**。`four-loops accept` 先說論斷都成立，再顯示改動的那一行：

   ```text
   ---- CONCEPT.md
     ## Operational principle
   + An order that is paid takes no more items: what comes later is a new order.
   ...
   > yes
   Accepted: Order.
   ```

6. **您一點頭，其餘的隨之而來**。提議取代詞條，詞彙頁重新寫過，命令末尾給出一行 `git`，由您去執行，這一切便儲存下來。程式碼排在最後：不過在您見過的那個同步裡添上幾行。

您總共鍵入了兩行，一行挑選，一行認可。[為什麼只有您能認可含義](why-only-you-accept.md)說明為何兩行都沒有留給代理人，[論斷的價值](what-a-claim-is-worth.md)說明求解器的話可以信到幾分。

<!-- translates b46e248397419883c488144efdc489792b8a9ec6 -->
