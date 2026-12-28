# 一個想法，一個名字

**您的程式裡早有的想法，代理人可能又給它寫出第二個型別，程式碼裡卻沒有一處說明兩者本是一物**。four-loops 請您先用寥寥幾行尋常的 Markdown，把想法寫下來。本頁借一次小小的編輯，說明沒有這幾行會出什麼岔子，慣用的補救為何都來得太遲，有了又有何不同。

## 一次編輯

有個小小的 Python 程式，替您買菜。您正打算買的東西，在程式碼裡自有位置，叫 `Basket`，即購物籃；籃裡有什麼，螢幕上都看得見：

```python
# src/groceries/basket/basket.py: what somebody is about to buy
@dataclass
class Basket:
    items: Counter[str]  # how many of each
```

幾個星期之後，您對代理人說：*我想把上星期買過的再買一遍*。它開啟存放歷史訂單的 `src/groceries/order/`，找不到裝待買之物的型別，便寫了一個，執行所需的也一併寫好：

```python
# src/groceries/order/again.py
@dataclass
class Cart:
    lines: list[tuple[str, int]]
    total: Decimal


class CartManager:
    def buy_again(self, last: Order) -> Cart: ...
```

程式碼整潔，測試通過，還有一個按鈕，辦的正是您要的事。您便合併了。

## 程式如今怎麼說

星期一，您把牛奶放進購物籃。星期二，您按下新按鈕，到收銀台結帳：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="星期一，您把牛奶放進購物籃；星期二，您把上星期買過的再買一遍。到了收銀台，問起您要付錢的是什麼，Basket 答：牛奶；新按鈕裝滿的 Cart 答：雞蛋和麵包。不出一個月，又添了幾位：Trolley、BasketV2、CartManager、CartItemDTO、ShoppingBagService。" src="../diagrams/two-answers-light.svg">
</picture>

螢幕上顯示的是 `Basket`，裡面是牛奶。按下按鈕，付的卻是 `Cart` 的錢，裡面是雞蛋和麵包。

- **兩個答案，偏偏在要緊處相左**。您付了錢，買下的卻是沒有看見的東西；單看程式碼，誰也說不出兩者是本該不同，還是寫第二個的人根本不知道有第一個。

- **沒有誰向您示警**：每個型別都照自己的測試行事，分毫不差。

## 它如何蔓延

- **下一個代理人照抄**。它去看這個程式怎樣存放要買的東西，看到了兩種。有一項實驗：三個檔案裡，若有一個的寫法與模型自己會寫的不同，新程式碼便有 21% 跟著不同；若有兩個，是 49%；三個都如此，則是 96%（[Zhu 等人](https://arxiv.org/abs/2610.38244)，預印本）。

- **名字越積越多**。以下這些，在當天看來個個有理：

  | 要的是 | 代理人寫的是 |
  |---|---|
  | 優惠頁面 | `Trolley`，在 `offers/` 裡 |
  | 禮品包裝 | `BasketV2`，放在 `Basket` 旁邊，免得弄壞它 |
  | 手機應用程式 | `CartItemDTO` 和 `CartResponse`，在 `api/` 裡 |
  | 結帳時用的抵用券 | `CheckoutCart`，外加一個 `CartTransactionManager` |
  | 兩人合用的購物籃 | `ShoppingBagService`，自備一個 `BagState` |

- **一次改動，可能只改到其中一處**。您要求：不論什麼東西，誰也不得訂購超過十件。代理人找到其中一個型別，改了，然後如實稟告：辦妥了。

- **一個詞有了好幾種含義**。*item*（商品）如今既是購物籃裡的一行，又是貨架上的一種貨品，還是收據上的一行。請代理人把商品排序，三種意思，它取哪一種都說不定。

- **自己的程式，您漸漸沒了把握**。這些改動，個個是您合併的，個個合情合理。可是如今要說清買東西的人即將為哪些東西付錢，非讀程式碼不可了。

例子是編的，毛病卻不是：有個歷時 27 天的真實專案，代理人前後寫出八個型別，都叫 `Outcome`，分居八個模組。

## 代理人為何如此

- **它並非粗心**。它讀了您的請求，裡頭說的是上星期買的東西；又讀了存放歷史訂單的資料夾，裡頭隻字未提購物籃。這兩樣怎樣提示，它便怎樣寫。

- **它缺的是一句話**：*這個程式裡，正打算買的東西只放在一處，就是這裡*。

- **它也不可能記得**。換作春天裡在這個程式上做過事的人，或許還記得。代理人每次開始工作階段，都不帶那段記憶。

## 慣用的補救為何來得太遲

| 補救 | 它看見什麼 | 它在這裡漏掉什麼 |
|---|---|---|
| 測試 | 程式碼做的，正合作者的意思 | `Cart` 也合 |
| 尋找重複程式碼的工具 | 重複出現的文字和結構 | 名字、欄位、程式碼行，`Basket` 與 `Cart` 沒有一樣相同 |
| 審查改動 | 一個整潔的新型別 | 它重複的那個型別，不在這次改動裡 |
| 改名 | 名字 | `BasketAgain` 依舊是第二個 |

四者看的都是程式碼，缺的那樣東西，偏偏不在程式碼裡。

## 先寫下什麼

每個想法各有一份*詞條*<sup>[📚](../lexicon.md#詞條 "entry")</sup>，即檔案 `CONCEPT.md`，放在這個想法的程式碼旁邊；程式碼若不歸您安排，便放進專收詞語的資料夾。下面節錄 *Basket* 的那一份（[完整格式](../reference/entry.md)），然後逐行說明它回應了上文的哪一點：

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

- **用途**（Purpose）是說給代理人聽的：它剛剛受人之託，要添一種新的買法。
- **運作原理**（Operational principle）是一則短短的故事，講這個想法怎樣辦事；牛奶的下落，便由它交代。
- **要避開的詞**（Words to avoid），正是代理人眼看就要用上的那幾個。
- **最後一行**說明這件事在哪裡決定。

four-loops 沿用 [Daniel Jackson](concept-design.md) 的說法，把這樣的想法稱為**概念**<sup>[📚](../lexicon.md#概念 "concept")</sup>：它有一個用途，程式替它記著一樣東西，再配上幾個動作，來成全這個用途。*Basket* 是概念，程式憑它替您辦了事。商品不是：它只是購物籃所記之物的一部分。

## 同一次編輯，有了詞條

```mermaid
sequenceDiagram
  actor You as 您
  participant Agent as 代理人
  participant Page as AGENTS.md 裡的詞彙頁
  participant Code as 程式碼
  Agent->>Page: 工作階段一開始便讀它
  Page-->>Agent: Basket 裝的是正打算買的東西。要避開：cart
  You->>Agent: 我想把上星期買過的再買一遍
  Agent->>Code: 把上星期的商品放進購物籃
  Code-->>You: 牛奶、雞蛋、麵包：螢幕上如此，帳單上也如此
```

一個型別也沒有添；您看見什麼，便付什麼的錢。

## 寫多少才夠

- **有一個詞便可以開頭**：就挑代理人眼下總是弄錯的那個。[您的第一個詞](../tutorials/your-first-word.md)只要十分鐘。
- **專案大多用不著超過九份詞條**，前後大約花您一個鐘頭。
- **初稿可以讓代理人來寫**，也理當如此。只有一件事非您不可：看出它寫的是不是您自己的想法（[為什麼只有您能認可含義](why-only-you-accept.md)）。

## 它不做什麼

- **點了名的，它才保護**。沒有詞條的想法，和從前一樣無遮無攔。
- **代理人讀過一個詞，也未必守得住**。牆<sup>[📚](../lexicon.md#牆 "wall")</sup>和針對名字的提醒<sup>[📚](../lexicon.md#提醒 "remark")</sup>，就是為此而設。至於 `BasketV2`，用的恰是那個對的詞，什麼詞表也抓不住：不妨隔些日子，便去[尋找漂移的想法](../how-to/look-for-ideas-that-drifted.md)。
- **專案初期，它最有用**；同類事物來了第二種的時候，也是如此。
- **程式碼的所作所為是否合乎詞條，它不去比對**。那是測試的事，也是把兩者都讀過的人或代理人的事。

以上種種，測量過的見[它帶來什麼](what-it-brings.md)。

<!-- translates eb3a83203fb0ca23d456ad3453854ae38a48d461 -->
