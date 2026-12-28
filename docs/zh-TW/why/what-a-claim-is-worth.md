# 論斷的價值

**論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>的價值，在於那個足以推翻它的案例**。論斷是詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>裡的一個句子，用 [Alloy](https://alloytools.org) 再陳述一遍，好讓程式去找一個這句子不成立的世界。只要論斷成立，就沒有哪個小世界與這個句子相違，前提是各個動作確如所寫。至於您的程式碼，它一個字也沒有說。怎樣寫論斷，請看[參考](../reference/claims.md)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-sentence-that-breaks-dark.svg">
  <img alt="句子是：一張訂單只付一次錢。案例：在一個時刻，Order$2 已刷卡付款；它又付了一次，到了下一個時刻，同一張訂單成了用抵用券付款。沒有什麼禁止這件事。" src="../diagrams/a-sentence-that-breaks-light.svg">
</picture>

## 一個可能不成立的句子

*Order*（訂單）確定一個人買了什麼，又為此付了什麼。它的詞條說 *An order is paid once*（一張訂單只付一次錢），並給出兩個動作：下訂單，以及為訂單付款，刷卡或用抵用券。如果沒有什麼阻止一張訂單付第二次，這個句子便只是一個心願。細心的讀者或許會留意到。Alloy 則動手去找那個案例。

要發問，先寫下這個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>記著什麼，再寫每個動作對它做了什麼：

```alloy
sig Item {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}
sig Order { items: some Item }

-- What is known at one moment.
sig State { placed: set Order, payment: Order -> lone Payment }

pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed and post.payment = pre.payment ++ o -> p
}
```

- **`sig` 的意思是「有這樣一類東西」**。`State` 是一個時刻：已下的各張訂單，以及每張訂單至多一筆的付款（`lone`）。
- **一個動作比較兩個時刻**。`pay` 的第一行說它何時可能發生：訂單已下，且還沒有付款。第二行說此後有什麼不同。

句子本身只是再添一行，寫在它所陳述的原話之下。`step` 代表兩個動作中的任何一個：

```alloy
-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4
```

譯成平常的話：不論哪個動作把我們從一個時刻帶到下一個時刻，已經付過款的訂單，付款仍是原來那一筆。

## 三種回答

### 「這裡有一個」

把 `and no pre.payment[o]` 這幾個詞從 `pay` 中去掉，就像有人忘了寫那樣，Alloy 便以一個案例作答：

```console
error: claim: src/groceries/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$2
  State$0: placed Order$2; payment Order$2 -> Card$0
  State$1: placed Order$2; payment Order$2 -> Voucher$0
  ...
```

- **這個回答是確定的**。跟著 `Order$2` 看：在第一個時刻，它刷卡付款；到了下一個時刻，同一張訂單成了用抵用券付款。您可以親手核對。
- **它說明您寫的兩處文字不能並存**：不是句子說得過頭，就是動作說得不夠。究竟是哪一處，關乎含義，於是成為向您的提問。

### 「四個以內，沒有」

- **這個回答也是確定的，但只就那樣大小的世界而言**，這個大小稱為**範圍**<sup>[📚](../lexicon.md#範圍 "scope")</sup>。對更大的世界，它不是證明。
- **範圍太小，便什麼也沒有檢驗**。讓錯誤留著，去問 `check PaidOnce for 1`：論斷成立，因為只有一個時刻，便談不上先後。
- **這一類缺陷，大多在很小的世界裡就會現形**。這是證據充分的信念，不是定律：就 Java 的資料結構而言，大小不超過三的案例，在一種結構裡捉住了 91% 的植入缺陷，在另一種裡捉住了 61%（[Marinov 等人](https://www.cs.columbia.edu/~andoni/papers/TR921.pdf)）。

所以，給論斷留出講完它的故事的餘地，再多給一兩個。範圍再大，[不久便要耗去大量時間](why-alloy-is-slow-or-fast.md)。

### 「我還沒有做完」

題目太難，給的時間不夠。`check` 說 `undecided`（未決），並以一個專用的狀態結束：既不算通過，也不算缺陷。

## 供人推翻，不是要人遵守

也可以把一個句子寫成 `fact`（事實），即每個世界都必須遵守的規則。它看上去更為有力，卻把缺陷藏了起來：錯誤仍在 `pay` 裡，而凡是會使錯誤現形的世界，Alloy 都奉命略過。

- **規則告訴求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>該相信什麼，論斷則問它由此得出什麼**。four-loops 說論斷而不說規則，道理就在這裡。
- **沒有什麼推翻得了的論斷，等於什麼也沒有說**。論斷若只是重複動作自身的條件，那麼不論詞條是什麼意思，它都成立。
- **每一個都試一試**：故意改壞一個動作，[在副本裡](../how-to/state-a-claim.md#試一試成立的論斷)做，看論斷被推翻。

論斷被推翻是好消息：趁著還沒有程式碼建在上面，它就找到了您的兩個句子不能同時為真的地方。

## four-loops 不待吩咐便會問什麼

陳述哪些句子，由您選擇。另有四問，對任何一組定義都問得，four-loops 會自己去問。

| 所問 | 不通過意味著什麼 | 例子 |
|---|---|---|
| 是否**一致**？ | 沒有哪個世界滿足每一個事實，於是每個論斷都因為沒有案例而成立 | 一個事實說有某張訂單永遠不付款，另一個說每張訂單都付款 |
| 每樣東西是否**可能**，每個動作是否可能？ | 永遠不會發生的事，使關於它的每個論斷都白白成立 | `pay` 要求訂單既有付款，又沒有付款 |
| 兩樣東西是否**相異**？ | 一個想法定義了兩遍 | *已付款*的訂單和*已結清*的訂單 |
| 每一樣是否**獨立**？ | 存了兩份的東西，有朝一日可能彼此不符 | `State` 儲存著 `closed`，而一個事實把它繫在 `payment` 上 |

- **在關於兩個時刻的論斷裡，後兩問看到的較少**。*相異*不比較任何帶有時刻的東西，例如 `fun paid[s: State]: set Order`。*獨立*看得見事實所限定的，看不見動作所保持的。您若疑心同一個想法用了兩個名字，就陳述二者相同，並盼著它被推翻：

  ```alloy
  assert PaidIsSettled { all s: State | paid[s] = settled[s] }
  check PaidIsSettled for 4
  ```

- **兩者比較的都是檔案所說的，不是其中的詞所指的**。

- **不通過的，先經確認，才說出來**：每一類東西由三個增為五個，因為小世界裡可能缺了它所需要的。

## 它看不見什麼

- **Alloy 所說的，是不是句子所說的**。`check` 核實引文逐字見於詞條，並不核實引文之下的公式是同一個意思：論斷可能成立，而所問甚少。所以應當有人把它讀一遍，並試著親手推翻它。
- **句子是不是您的本意**。一個清楚、一致而錯誤的定義，處處都通過。
- **同一個想法，在兩份詞條裡用了兩個名字**。沒有什麼會拿 *Basket* 與另一份詞條相比，譬如 *Cart*，即使後者換了說法，描述的是同一樣東西。
- **程式碼**。程式碼可以向一張訂單收五次錢，而每個論斷都成立。反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>往往值得寫成一個測試。`TIES.als` 裡[跨概念的論斷](../reference/claims.md#跨概念的論斷)離程式碼更近：它們說出連接各概念的程式碼做什麼，並問某個句子經過這段程式碼之後是否依然成立。但程式碼做什麼，是有人寫下來的。若是此人讀錯了，或者程式碼後來變了，論斷照舊成立，程式卻不然。
- **漫長的歷史**。論斷只知道兩個時刻，或故事所寫出的寥寥幾個。它說不了*遲早*，而 four-loops 拒絕表示時間的運算子。

## 什麼句子配得上一個論斷

一個概念可以一個論斷也沒有。句子要配得上論斷，須滿足三條：

1. 它可能不成立；
2. 它若不成立，便會出事；
3. 有朝一日，有人可能改動了它而不自知。

**價值的一半，在求解器執行之前便已到手**。要寫 `pay`，就得有人決定，從未下過的訂單能不能付款，它的第一筆付款又會怎樣。尋常的文字，容人從這樣的問題上一步跨過去。

**它為閱讀添力，並不取代閱讀**。有人請讀者讀一批尋常的文章，每篇都植入了一處矛盾，讀者察覺了其中的 36%（[ContraDoc](https://arxiv.org/abs/2311.09182)）。

## 為什麼用 Alloy

別的選擇，回答的是別的問題：

- **知識本體的推理機**，例如用於 OWL 2 的那些，沒有大小的限制，卻也沒有自然的方式來陳述動作。
- **證明助手**，例如 Lean，給出的證明在任何大小下都成立，但須有人把它找出來；而找不到證明，並不說明句子不成立。

Alloy 自己去搜尋，並以案例作答。一件工具，用途若是把您作得了的決定送到您面前，案例便比證明要緊。大小的限制，就是代價。

<!-- translates effd04fa394448ef4f1072bcf3ded499edfed23d -->
