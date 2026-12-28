# 論斷的價值

**論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>的價值，在於那個足以推翻它的案例**。論斷是詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>裡的一個句子，用 [Alloy](https://alloytools.org) 再陳述一遍，好讓程式去找一個世界，在那裡這句話不成立。論斷只要成立，照各個動作所寫的來看，便沒有哪個小世界與這句話相違。至於您的程式碼，論斷一個字也沒有說。怎樣寫論斷，請看[參考](../reference/claims.md)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-sentence-that-breaks-dark.svg">
  <img alt="句子是：一張訂單只付一次錢。案例：在一個時刻，Order$2 已刷卡付款；它又付了一次，到了下一個時刻，同一張訂單成了用抵用券付款。沒有哪句話禁止它。" src="../diagrams/a-sentence-that-breaks-light.svg">
</picture>

## 一個可能不成立的句子

*Order*（訂單）定下一個人買的是什麼，付的又是什麼。它的詞條說 *An order is paid once*（一張訂單只付一次錢），並給出兩個動作：一是下訂單，一是為訂單付款，刷卡或用抵用券皆可。倘若一張訂單付第二次也無人阻攔，這句話便只是心願。細心的讀者或許看得出來。Alloy 則動手去找那個案例。

要問它，先寫下這個概念<sup>[📚](../lexicon.md#概念 "concept")</sup>記著什麼，再寫每個動作怎樣改動這些：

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

- **`sig` 的意思是「有這樣一類東西」**。`State` 是一個時刻：下過哪些訂單，每張訂單又付了哪一筆款，至多一筆（`lone`）。
- **動作比較的是兩個時刻**。`pay` 的第一行說它何時可以發生：訂單已下，還沒有付款。第二行說發生之後有何不同。

句子本身，不過再添一行，寫在它所陳述的原話之下。`step` 代表兩個動作，哪一個都行：

```alloy
-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4
```

用平常的話來說：從一個時刻到下一個時刻，不論其間發生的是哪個動作，付過款的訂單，付款仍是原來那一筆。

## 三種回答

### 「找到一個」

從 `pay` 裡去掉 `and no pre.payment[o]` 這幾個詞，只當是有人忘了寫，Alloy 便拿出一個案例來作答：

```console
error: claim: src/groceries/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$2
  State$0: placed Order$2; payment Order$2 -> Card$0
  State$1: placed Order$2; payment Order$2 -> Voucher$0
  ...
```

- **這個回答確鑿無疑**。盯住 `Order$2` 看：第一個時刻，它刷卡付款；到了下一個時刻，同一張訂單卻成了用抵用券付款。您可以自己核對一遍。
- **它說明您寫的兩處文字不能並存**：不是句子說得過頭，就是動作說得不夠。究竟是哪一處，關乎含義，於是成了一個提問，送到您面前。

### 「四個以內，沒有」

- **這個回答同樣確鑿，但只管這般大小的世界**，這個大小稱為**範圍**<sup>[📚](../lexicon.md#範圍 "scope")</sup>。世界再大些，它便算不得證明。
- **範圍太小，便什麼也檢驗不到**。錯誤留著不改，去問 `check PaidOnce for 1`：只有一個時刻，談不上先後，論斷便成立了。
- **這一類缺陷，大多在很小的世界裡就會現形**。這個看法頗有憑據，卻不是定律：拿 Java 的資料結構來說，故意植入的缺陷，大小不超過三的案例在一種結構裡捉住了 91%，在另一種裡捉住了 61%（[Marinov 等人](https://www.cs.columbia.edu/~andoni/papers/TR921.pdf)）。

所以，範圍要容得下論斷的故事，再多給一兩樣東西的餘地。更大的範圍，[很快便要耗去大量時間](why-alloy-is-slow-or-fast.md)。

### 「還沒有算完」

題目太難，給的時間不夠用。`check` 便說 `undecided`（未決），結束狀態也自成一種：既不算通過，也不算缺陷。

## 供人推翻，不是要人遵守

句子也可以寫成 `fact`（事實），即每個世界都必須遵守的規則。這樣看似更有力，卻把缺陷藏了起來：錯誤還在 `pay` 裡，而凡是會讓它現形的世界，Alloy 都奉命略過。

- **規則是叫求解器<sup>[📚](../lexicon.md#求解器 "solver")</sup>相信什麼，論斷是問它由此得出什麼**。four-loops 說論斷而不說規則，道理就在這裡。
- **怎麼也推翻不了的論斷，等於什麼也沒有說**。論斷若只把動作自身的條件重說一遍，不論詞條是什麼意思，它都成立。
- **每一條都要試一試**：[在副本裡](../how-to/state-a-claim.md#試一試成立的論斷)故意改壞一個動作，看著論斷被推翻。

論斷被推翻，是好消息：您有兩個句子不能同時為真，趁著還沒有程式碼建在上面，它便找了出來。

## four-loops 不待吩咐便會問什麼

陳述哪些句子，由您選擇。另有四問，對任何一組定義都問得，four-loops 會自己去問。

| 所問 | 不通過意味著什麼 | 例子 |
|---|---|---|
| 是否**一致**？ | 沒有哪個世界滿足所有事實，找不到案例，論斷便條條成立 | 一個事實說有張訂單永不付款，另一個說每張訂單都付款 |
| 每樣東西是否**可能**，每個動作是否可能？ | 事情既然永遠不會發生，關於它的論斷便條條白白成立 | `pay` 要求訂單既有付款，又沒有付款 |
| 兩樣東西是否**相異**？ | 一個想法定義了兩遍 | *已付款*的訂單和*已結清*的訂單 |
| 每一樣是否**獨立**？ | 存了兩份的東西，有朝一日可能彼此不符 | `State` 裡存著 `closed`，卻有一個事實把它與 `payment` 綁在一起 |

- **論斷若談兩個時刻，後兩問便看得少些**。凡帶有時刻的，*相異*一概不比，例如 `fun paid[s: State]: set Order`。*獨立*看得見事實限定了什麼，看不見動作保持了什麼。您若疑心一個想法用了兩個名字，就陳述二者相同，再盼著這條論斷被推翻：

  ```alloy
  assert PaidIsSettled { all s: State | paid[s] = settled[s] }
  check PaidIsSettled for 4
  ```

- **這兩問比較的，都是檔案寫了什麼，不是詞語指什麼**。

- **沒有通過的，先確認一遍才說出來**：小世界裡可能缺了所需的東西，所以每一類由三個增為五個。

## 它看不見什麼

- **Alloy 寫的，與句子說的，是不是一回事**。`check` 只核實引文逐字見於詞條，並不核實底下的公式是不是同一個意思：論斷儘可成立，問的卻不多。所以應當有人讀它一遍，試著不借程式之力把它推翻。
- **句子是不是您的本意**。定義可以清楚、一致而錯誤，照樣處處通過。
- **同一個想法，在兩份詞條裡用了兩個名字**。另有一份詞條，譬如 *Cart*，說的若是同一樣東西，只是換了說法，也沒有誰會拿它與 *Basket* 相比。
- **程式碼**。程式碼就算向一張訂單收五次錢，論斷照樣條條成立。反例<sup>[📚](../lexicon.md#反例 "counterexample")</sup>往往值得寫成測試。`TIES.als` 裡[跨概念的論斷](../reference/claims.md#跨概念的論斷)離程式碼近些：連接各概念的程式碼做些什麼，由它們說出來，再問某個句子經過這段程式碼是否依然成立。但程式碼做些什麼，終究是有人寫下來的。那人若讀錯了，或者程式碼後來變了，論斷照舊成立，程式卻不然。
- **漫長的歷史**。論斷只認得兩個時刻，或者故事裡點到的那幾個。*遲早*二字，它說不出來；表示時間的運算子，four-loops 一概拒絕。

## 什麼句子值得寫成論斷

概念可以一條論斷也沒有。句子值得寫成論斷，須合乎三條：

1. 可能不成立；
2. 一旦不成立，便會出事；
3. 有朝一日，可能有人改動了它，自己卻沒有察覺。

**價值有一半，在求解器執行之前便已到手**。要寫 `pay`，就得有人決定：沒有下過的訂單能不能付款，第一筆付款後來又怎樣。尋常文字裡，這樣的問題，一步便跨過去了。

**它為閱讀添一分力，卻不取代閱讀**。有人拿一批尋常的文章請人來讀，每篇都暗藏一處矛盾，讀者察覺了其中的 36%（[ContraDoc](https://arxiv.org/abs/2311.09182)）。

## 為什麼用 Alloy

別的選擇，回答的是別的問題：

- **知識本體推理機**，例如 OWL 2 所用的那些，不受大小限制，卻沒有順手的辦法來陳述動作。
- **證明助手**，例如 Lean，給出的證明不論多大都成立，只是須有人去找；找來找去找不到，也不說明句子不成立。

Alloy 自己去搜尋，拿案例作答。工具的用途，既是把您作得了主的決定送到您面前，案例便比證明要緊。代價，就是大小的限制。

<!-- translates effd04fa394448ef4f1072bcf3ded499edfed23d -->
