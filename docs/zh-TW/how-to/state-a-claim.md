# 提出論斷

照這份指南做完，[詞條](../reference/entry.md)裡便有一個句子用 Alloy 陳述了出來，由程式設法推翻過，您也親眼見到它確實推翻得了。詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>裡若有句子可能不成立，便用得著這份指南。誰寫論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>，指南便給誰看，代理人也好，您也好。請先裝好 [Java 和 Alloy](install-four-loops.md)。若從未讀過 Alloy，請從[不要求懂 Alloy 的那一課](../tutorials/an-existing-project-in-rust.md)開始。若已有論斷被推翻，請直接看[弄清是誰錯了](#弄清是誰錯了)。

例子取自一個不大的程式 `groceries`，是其中的概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Basket*（購物籃）。詞條列出三個動作：把一件商品放進購物籃，從籃中取出，或選作這一籃的禮物，由店家包裝。

## 選一個句子

找一個可能不成立的句子：說的或者是無論發生什麼都始終為真的事，或者是兩個動作合起來的結果。用途無所謂成立不成立，要用的詞也是如此。*Basket* 的詞條說：

> The gift in a basket is one of its own items.（購物籃的禮物，就是籃中的一件商品。）

無論哪個動作之後，都還是如此嗎？值得一問。

## 寫下概念知道什麼，每個動作做什麼

在詞條旁邊寫一份 `CONCEPT.proposed.als`。先寫其中說到的東西，再寫某一時刻所知的情形：

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

-- What is known at one moment: the items that each basket holds, and the one to be wrapped.
sig State { holds: Basket -> Item, gift: Basket -> lone Item }
```

`lone` 的意思是至多一個：購物籃可以沒有禮物。

然後逐個寫動作，寫成前後兩個時刻的關係：動作之前是 `pre`，之後是 `post`。先寫動作何時可能發生，再寫每個欄位變成什麼，不變的也要寫。詞條說了的就寫，沒說的一概不寫：

```alloy
pred put[pre, post: State, i: Item, b: Basket] {
  post.holds = pre.holds + b -> i
  post.gift = pre.gift
}
pred take_out[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds - b -> i
  post.gift = pre.gift
}
pred choose[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds
  post.gift = pre.gift ++ b -> i
}
-- Any action of the concept.
pred step[pre, post: State] {
  some i: Item, b: Basket | put[pre, post, i, b] or take_out[pre, post, i, b] or choose[pre, post, i, b]
}
```

## 陳述這個句子

把這個句子一字不改，加上雙引號，寫進緊靠 `assert` 段落上方的註解裡。論斷說的是：句子若在某一時刻為真，無論發生哪個動作，下一時刻都依然成立：

```alloy
-- What is true at every moment.
pred sound[s: State] { s.gift in s.holds }

-- "The gift in a basket is one of its own items."
assert GiftIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check GiftIsItsOwn for 3
```

別忘了最後一行：真正發問的是它。這裡問遍了所有的世界，其中商品、購物籃和時刻各不超過三個。

## 讓 Alloy 設法推翻它

執行檢查<sup>[📚](../lexicon.md#檢查 "check")</sup>：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als
error: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$0, Basket$2 -> Item$1, Basket$2 -> Item$2; gift Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$2
  State$2: holds Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$0, Basket$2 -> Item$1; gift Basket$0 -> Item$2, Basket$1 -> Item$1, Basket$2 -> Item$2
  ...
  four-loops question ask <id> --claim basket.GiftIsItsOwn
```

比較這兩個時刻，沒有變的略去不看。前一個時刻，`Basket$2` 裡有三件商品，`Item$2` 是禮物；後一個時刻，`Item$2` 已不在籃中，卻還是禮物。有人把禮物取出了購物籃，仍要付錢請店家包裝。

您的論斷若一次就成立，請直接看[試一試成立的論斷](#試一試成立的論斷)。

## 弄清是誰錯了

用詞條裡的詞，把這個案例講成故事，再對故事作出評判：

```mermaid
flowchart TD
  B["論斷被推翻：把案例講成故事"] --> Q{"詞條對這個故事怎麼說？"}
  Q -->|"禁止"| M["您的論斷錯了：改正論斷"]
  Q -->|"允許，或沒有說，或自相矛盾"| A["詢問負責人"]
  A -->|"負責人回答"| W["把負責人的句子寫進提議，並改正動作"]
  M --> C["再檢查一次"]
  W --> C
```

這裡，詞條說商品可以取出，對禮物卻隻字未提。不要為了讓錯誤消失，便給 `take_out` 再添一個條件：那是替負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>作決定。請用錯誤末尾的那道命令去問負責人：

```sh
four-loops question ask gift-taken-out --claim basket.GiftIsItsOwn <<'EOF'
case = """
Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the
chocolates out of the basket. She goes to the checkout."""

[[ending]]
happens = "Nothing is wrapped, until she chooses another gift."
says = "A basket whose gift is taken out has no gift, until another is chosen."

[[ending]]
happens = "The chocolates are still the gift, and she pays to have them wrapped."
says = "The gift in a basket stays when its item is taken out."

[recommendation]
ending = 1
because = "Somebody who takes an item out of the basket expects not to pay for it in any way."
EOF
```

推薦雖以明文寫在提問的檔案裡（位於 `.four-loops/questions/`），卻要等負責人回答之後才會顯示。提問待答期間，論斷隨之等候，檢查不再因此失敗：

```console
$ four-loops check
...
awaiting the owner: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items.", asked in gift-taken-out
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`, then `four-loops accept`
```

## 寫下回答

負責人[回答](answer-a-question.md)之後，請把負責人的句子寫進 `CONCEPT.proposed.md`：從這時起，論斷又成為錯誤，直到您照著回答改好為止。這裡，負責人說，購物籃便沒有禮物了。所以要改正句子說到的那個動作，讓它把禮物也一併去掉：

```alloy
pred take_out[pre, post: State, i: Item, b: Basket] {
  b -> i in pre.holds
  post.holds = pre.holds - b -> i
  post.gift = pre.gift - b -> i
}
```

新的句子也是一個論斷：

```alloy
-- "A basket whose gift is taken out has no gift, until another is chosen."
assert NoGiftLeft {
  all pre, post: State, i: Item, b: Basket |
    take_out[pre, post, i, b] and pre.gift[b] = i implies no post.gift[b]
}
check NoGiftLeft for 3
```

現在兩個論斷都成立，只等負責人點頭：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
claims: 29 of 29 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

總數不止兩個：其他概念的論斷，以及 [four-loops 自行推導的檢驗](../reference/claims.md#各項檢驗)，也都算在內。

## 試一試成立的論斷

故意改壞一個動作，看論斷如何被推翻：論斷成立，還要推翻得了，才算言之有物。請在 git 之外的副本裡試，副本裡要有設定和概念的資料夾。若在專案裡試，[紀事](find-out-whether-it-helps.md)會把每個被推翻的論斷都記作一次發現，您這一試也算在內：

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/groceries/basket | tar -xf - -C "$copy"
$ cd "$copy"
```

在副本裡，從 `choose` 中去掉 `b -> i in pre.holds`，這樣任何商品都可以選作禮物，然後執行檢查。副本裡沒有詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>，所以只看說到論斷的那幾行：

```console
$ four-loops check
...
error: claim: src/groceries/basket/CONCEPT.proposed.als:30: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$0; gift Basket$0 -> Item$0
  State$2: holds Basket$0 -> Item$0; gift Basket$0 -> Item$1
...
```

論斷被推翻了，本該如此：它守著的正是那個條件。請回到專案，那裡什麼也沒有變。

- **假如論斷依然成立**，關於 `choose`，它便什麼也沒有說明；您就該去找需要這個條件的句子，或者捨棄這個條件。
- **請選能使句子本身不成立的錯誤**。論斷因這個錯誤而被推翻，換一個錯誤卻未必：還有什麼看不見，見[論斷的價值](../why/what-a-claim-is-worth.md)。

## 幾個概念共守的句子

`groceries` 還有一個概念 *Later*（稍後再買），收的是有人擱在一邊、改天再買的商品。詞條說：

> What is brought back is as it was.（取回來的，與當初一樣。）

商品原本若在購物籃裡，也是如此嗎？*Later* 說不上來：哪些商品在它那裡等候，它知道；購物籃的事，它一無所知。*Basket* 也說不上來：擱在一邊的東西，它一無所知。答案在連接二者的程式碼裡，即 `src/groceries/syncs/`；句子也就在那裡寫成論斷，檔名為 `TIES.als`。這個檔案由代理人來寫，如同寫測試：它不是提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，不必等誰點頭。

*Later* 有自己的論斷：`State` 記著哪些在 `waiting`（等候），動作有 `set_aside`（擱在一邊）和 `bring_back`（取回）。新檔案[開啟這些論斷](../reference/claims.md#跨概念的論斷)，也開啟 *Basket* 的，各用所在資料夾的名字，首字母大寫。

請從程式碼入手，不要從詞條入手。凡是把東西從一個概念傳給另一個概念的函式，都讀一遍，各寫一個述詞，說明函式做什麼，並在上方寫出函式名。函式不去碰的，也要寫明：

```alloy
-- What Basket and Later keep together, through the code of this folder.
open Basket as B
open Later as L

-- One item, as each of the two knows it.
one sig Same { item: L/Item one -> one B/Item }

-- `when_set_aside`, in item_set_aside.py, takes the item out of every basket.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds - B/Basket -> Same.item[i]
  post.gift = pre.gift - B/Basket -> Same.item[i]
}
-- `when_brought_back`, in item_brought_back.py, tells no basket.
pred returns[pre, post: B/State] {
  post.holds = pre.holds
  post.gift = pre.gift
}

-- "What is brought back is as it was."
-- Taken for granted of Basket, whose own claims try it: the gift in a basket is one of its own items.
assert AsItWas {
  all a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and leaves[a, b, i] and L/bring_back[y, z, i] and returns[b, c]
      implies c.holds = a.holds and c.gift = a.gift
}
check AsItWas for 3
```

`Same` 的意思是，*Basket* 的商品和 *Later* 的商品是同一樣東西。`B/sound[a]` 從 *Basket* 所允許的某一時刻開始：它就是前面那些論斷裡的述詞。讓 Alloy 來試：

```console
$ four-loops check
...
error: claim: src/groceries/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
  a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
  B/State$2: holds B/Basket$0 -> B/Item$0, ...
  B/State$1: holds B/Basket$0 -> B/Item$1, ...
  ...
  Same$0: item L/Item$0 -> B/Item$2, L/Item$1 -> B/Item$1, L/Item$2 -> B/Item$0
  ...
  look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
...
```

講成故事：Ada 誤把巧克力擱在一邊，一分鐘後又取了回來。巧克力不再等候，購物籃裡卻也沒有了。

可能出錯的有三處，這裡檢視的次序與前面不同：

1. **檔案**。`when_set_aside` 所做的，果真如 `leaves` 所說嗎？這裡最容易失手，改起來也最省事。
2. **程式碼**。這裡，`when_set_aside` 確實把商品取了出來，`when_brought_back` 卻沒有放回任何地方。兩個概念各守其言，程式卻沒有。請寫一個測試，把錯處顯出來，再改正程式碼。
3. **句子**。詞條是否許諾得太多？這要由負責人來說，請就 *Later* 寫一個提問。

假定程式碼已經改正：商品擱在一邊，仍留在購物籃裡，只是等候期間，購物籃把它略過。述詞便照程式碼現在所做的來寫：

```alloy
-- `when_set_aside`, in item_set_aside.py, leaves the baskets as they are: they pass over what waits.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds
  post.gift = pre.gift
}
```

論斷成立了。和前面一樣，還要推翻得了，才算言之有物；這一回，在檔案裡問便很容易：去掉 `leaves`，把同一個故事再講一遍，讓 Alloy 去發現諾言落空。

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and L/bring_back[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

從 `a` 到 `b`，購物籃會變成什麼樣，`WithoutLeaves` 不作限定，結果發現諾言落空：論斷確實顧及了 `when_set_aside` 所做的事。請為 `returns` 也寫一個。假如它一無所獲，檢查便會失敗，並告訴您沒有哪個諾言需要這個述詞。至於 `when_set_aside` 若有某個特定的錯誤，論斷會不會察覺，問法[如前](#試一試成立的論斷)：在副本裡改壞 `leaves`，這回副本裡還要有 `src/groceries/later` 和 `src/groceries/syncs`。

沒有哪個工具會拿這個檔案與程式碼比對。誰改動 `when_set_aside`，誰就在同一次提交裡改動 `leaves`，Alloy 便會把論斷再試一次。句子若由一個概念獨自守住，不要寫這樣的檔案。也不要對執行寄望太高：它能發現的毛病，大半在您為寫這個檔案而讀程式碼時，就已經發現了。

## 另見

- [論斷](../reference/claims.md)：各種寫法，以及各種錯誤的意思。
- [論斷的價值](../why/what-a-claim-is-worth.md)：論斷不能證明什麼。

<!-- translates d8aee8d0b595c780dc7a6f5d11a9b1e3142420ce -->
