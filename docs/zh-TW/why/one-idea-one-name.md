# 一個想法，一個名字

**您的程式早有的想法，代理人可能又為它寫出第二個型別，而程式碼裡沒有一處說明兩者本是一物**。four-loops 請您先把它寫下來，寥寥幾行尋常的 Markdown。本頁借一次小小的編輯，說明沒有這幾行會出什麼岔子，慣用的補救為何都來得太遲，有了它又有什麼不同。

## 一次編輯

一個小小的 Python 程式替您買菜。您正打算買的東西，在程式碼裡有它的位置，叫 `Basket`，即購物籃；螢幕上顯示籃裡有什麼：

```python
# src/groceries/basket/basket.py: what somebody is about to buy
@dataclass
class Basket:
    items: Counter[str]  # how many of each
```

幾個星期之後，您對代理人說：*讓我把上星期買過的再買一遍*。它開啟存放歷史訂單的 `src/groceries/order/`，在那裡沒有找到裝待買之物的型別，便寫了一個，連同執行它所需的東西：

```python
# src/groceries/order/again.py
@dataclass
class Cart:
    lines: list[tuple[str, int]]
    total: Decimal


class CartManager:
    def buy_again(self, last: Order) -> Cart: ...
```

程式碼整潔，測試通過，還有一個按鈕，做的正是您要的事。您合併了。

## 程式如今怎麼說

星期一，您把牛奶放進購物籃。星期二，您按下新按鈕，走到收銀台：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="星期一，您把牛奶放進購物籃；星期二，您把上星期買過的再買一遍。到了收銀台，問起您要付錢的是什麼，Basket 答：牛奶；新按鈕裝滿的 Cart 答：雞蛋和麵包。不出一個月，又添了幾位：Trolley、BasketV2、CartManager、CartItemDTO、ShoppingBagService。" src="../diagrams/two-answers-light.svg">
</picture>

螢幕上顯示的是 `Basket`，裡面是牛奶。按下按鈕，付的卻是 `Cart` 的錢，裡面是雞蛋和麵包。

- **兩個答案，偏偏在要緊處相左**。您付錢買下的，是沒有看見的東西；而單看程式碼，誰也說不出這兩者是本該不同，還是第二個的作者根本不知道有第一個。

- **沒有一處向您示警**：每個型別做的，都恰如它的測試所說。

## 它如何蔓延

- **下一個代理人照抄**。它尋找這個程式如何存放要買的東西，找到兩種。在一項實驗裡，三個檔案中若有一個的寫法與模型自己會寫的不同，新程式碼便有 21% 隨之不同；三個中有兩個，49%；三個都是，96%（[Zhu 等人](https://arxiv.org/abs/2610.38244)，預印本）。

- **名字越積越多**。以下每一個，在當天都有道理：

  | 有人要的是 | 代理人寫的是 |
  |---|---|
  | 一個優惠頁面 | `Trolley`，在 `offers/` 裡 |
  | 禮品包裝 | `BasketV2`，放在 `Basket` 旁邊，以免弄壞它 |
  | 一個手機應用程式 | `CartItemDTO` 和 `CartResponse`，在 `api/` 裡 |
  | 結帳時用的抵用券 | `CheckoutCart`，外加一個 `CartTransactionManager` |
  | 兩人合用的購物籃 | `ShoppingBagService`，自備一個 `BagState` |

- **一處改動，可能只到得了其中一處**。您要求任何一樣東西，誰也不得訂購超過十件。代理人找到這些型別中的一個，改了，然後如實稟告：辦妥了。

- **一個詞有了好幾種含義**。*item*（商品）如今既是購物籃裡的一行，又是貨架上的一種貨品，還是收據上的一行。請代理人把商品排序，三種意思裡它取哪一種，都有可能。

- **您漸漸握不住自己的程式**。這些改動，每一個都是您合併的，每一個都合情合理。可是如今要說清某人究竟要為什麼付錢，非讀程式碼不可了。

例子是編的，毛病卻不是：有一個真實的專案，27 天裡，代理人寫出了八個都叫 `Outcome` 的型別，分居八個模組。

## 代理人為何如此

- **它並非粗心**。它讀了您的請求，裡頭說的是上星期買的東西；又讀了存放歷史訂單的資料夾，裡頭隻字未提購物籃。它寫下的，正是這兩者所暗示的。

- **它缺的是一句話**：*在這個程式裡，某人正打算買的東西只在一處，就在這裡*。

- **它也不可能記得**。換作春天裡參與過這個程式的人，或許還記得。代理人每開始一次工作階段，都沒有那段記憶。

## 慣用的補救為何來得太遲

| 補救 | 它看見什麼 | 它在這裡漏掉什麼 |
|---|---|---|
| 測試 | 程式碼做的，正是作者的意思 | `Cart` 也做到了 |
| 尋找重複程式碼的工具 | 重複出現的文字和結構 | `Basket` 與 `Cart` 沒有一個相同的名字、欄位或程式碼行 |
| 審查改動 | 一個整潔的新型別 | 它所重複的那個型別，不在這次改動裡 |
| 改名 | 名字 | `BasketAgain` 依舊是第二個 |

四者看的都是程式碼，而缺的那樣東西，恰恰不在程式碼裡。

## 先寫下什麼

每個想法有一份*詞條*<sup>[📚](../lexicon.md#詞條 "entry")</sup>：一個檔案，`CONCEPT.md`，放在這個想法的程式碼旁邊；程式碼若輪不到您來佈置，就放進一個專放詞語的資料夾。下面是 *Basket* 那一份的節錄（[完整格式](../reference/entry.md)），其後說明每一行回應了上文的哪一點：

```markdown
# Basket

## Purpose
Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle
After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for. When last week's shopping is bought again, its items join those that are there.

## Words to avoid
- cart: say basket
- trolley: say basket
- bag: say basket

## Done here and nowhere else
Deciding what somebody is about to pay for.
```

- **用途**（Purpose）是說給代理人聽的，恰好有人剛剛請它添一種新的購買方式。
- **運作原理**（Operational principle），一個短短的故事，想法在其中履行職責：牛奶的下落，由它交代。
- **要避開的詞**（Words to avoid），正是那些代理人眼看就要用上的詞。
- **最後一行**說明這件事在哪裡決定。

four-loops 沿用 [Daniel Jackson](concept-design.md) 的說法，把這樣的想法稱為**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>：一個用途，由程式記著的某樣東西和幾個動作來成全。*Basket* 是一個概念，因為程式憑它替您辦了事。商品不是：它只是購物籃所記之物的一部分。

## 同一次編輯，有了詞條

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 代理人
  participant Page as AGENTS.md 裡的詞彙頁
  participant Code as 程式碼
  Agent->>Page: 工作階段一開始便讀它
  Page-->>Agent: Basket 裝的是正打算買的東西。要避開：cart
  You->>Agent: 讓我把上星期買過的再買一遍
  Agent->>Code: 把上星期的商品放進購物籃
  Code-->>You: 牛奶、雞蛋、麵包：螢幕上如此，帳單上也如此
```

沒有新增任何型別；您看見什麼，便付什麼的錢。

## 寫多少才夠

- **一個詞便是開端**：就挑代理人眼下總是弄錯的那個。[您的第一個詞](../tutorials/your-first-word.md)只要十分鐘。
- **很少有專案需要超過九份詞條**，那大約要花您一個鐘頭。
- **初稿可以由代理人來寫**，而且應當如此。唯有您做得到的，是從中認出自己的想法，或者認不出來（[為什麼只有您能認可含義](why-only-you-accept.md)）。

## 它不做什麼

- **它只保護它點了名的**。沒有詞條的想法，和從前一樣無遮無攔。
- **代理人可能讀過一個詞，卻沒有守住它**。牆<sup>[📚](../lexicon.md#牆 "wall")</sup>和針對名字的提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>，就是為此而設。而且任何詞表都抓不住 `BasketV2`，它用的恰是那個對的詞：不妨隔些日子便[尋找漂移的想法](../how-to/look-for-ideas-that-drifted.md)。
- **它在專案早期最有用**，或是在同類事物來了第二種的時候。
- **它不拿詞條與程式碼的所作所為相比較**。那是測試的事，也是把兩者都讀一遍的人或代理人的事。

這一切之中測量過的部分，見[它帶來什麼](what-it-brings.md)。

<!-- translates eb3a83203fb0ca23d456ad3453854ae38a48d461 -->
