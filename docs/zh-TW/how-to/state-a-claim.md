# 提出論斷

走完這份指南，[詞條](../reference/entry.md)裡的一個句子便已用 Alloy 陳述出來，有一個程式曾設法推翻它，而您也親眼見過它推翻得了。詞條<sup>[📚](../lexicon.md#詞條 "entry")</sup>裡若有句子可能不成立，便用得著這份指南。它寫給撰寫論斷<sup>[📚](../lexicon.md#論斷 "claim")</sup>的一方，代理人也好，您也好。您需要 [Java 和 Alloy](install-four-loops.md)。若從未讀過 Alloy，請從[不要求您懂 Alloy 的那一課](../tutorials/an-existing-project-in-rust.md)開始。若已有論斷被推翻，請直接看[弄清是誰錯了](#弄清是誰錯了)。

例子是一個不大的程式 `groceries` 的概念<sup>[📚](../lexicon.md#概念 "concept")</sup> *Basket*（購物籃）。它的詞條給出三個動作：把一件商品放進購物籃，從中取出，或選作它的禮物，由店家包裝。

## 選一個句子

找一個可能不成立的句子：它說的或是無論發生什麼都始終為真的事，或是兩個動作合起來的結果。用途不可能不成立，要用的詞也不可能。*Basket* 的詞條說：

> The gift in a basket is one of its own items.（購物籃裡的禮物，是它自己的商品之一。）

每個動作之後都是如此嗎？這值得一問。

## 寫下概念知道什麼，每個動作做什麼

在詞條旁邊寫一份 `CONCEPT.proposed.als`。先寫它所說到的東西，再寫在一個時刻所知道的：

```alloy
-- Basket: the sentences of its entry, each stated so that it can break.
sig Item {}
sig Basket {}

-- What is known at one moment: the items that each basket holds, and the one to be wrapped.
sig State { holds: Basket -> Item, gift: Basket -> lone Item }
```

`lone` 的意思是至多一個：購物籃可以沒有禮物。

然後寫每個動作，把它寫成兩個時刻之間的關係，之前的時刻是 `pre`，之後的時刻是 `post`。先說它何時可能發生，再說每個欄位變成什麼，保持不變的也要寫。詞條說了的就寫，沒有說的一概不寫：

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

在緊靠 `assert` 段落上方的註解裡，用雙引號逐字引用這個句子。論斷說的是：句子若在一個時刻為真，便沒有哪個動作會使它在下一個時刻不成立：

```alloy
-- What is true at every moment.
pred sound[s: State] { s.gift in s.holds }

-- "The gift in a basket is one of its own items."
assert GiftIsItsOwn {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check GiftIsItsOwn for 3
```

別忘了最後一行。真正發問的是它，在這裡，問遍了至多有三件商品、三個購物籃和三個時刻的所有世界。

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

比較這兩個時刻，略去沒有變的。在第一個時刻，`Basket$2` 裡有三件商品，`Item$2` 是它的禮物。在第二個時刻，`Item$2` 已不在其中，卻還是禮物。有人把禮物取出了購物籃，仍要付錢請店家包裝它。

您的論斷若一次就成立，請直接看[試一試成立的論斷](#試一試成立的論斷)。

## 弄清是誰錯了

用詞條裡的詞，把這個案例講成一個故事，再來評判這個故事：

```mermaid
flowchart TD
  B["論斷被推翻：把它的案例講成故事"] --> Q{"詞條對這個故事怎麼說？"}
  Q -->|"它禁止"| M["您的論斷錯了：改正論斷"]
  Q -->|"它允許，或沒有說，或自相矛盾"| A["詢問負責人"]
  A -->|"負責人回答"| W["把負責人的句子寫進提議，並改正動作"]
  M --> C["再檢查一次"]
  W --> C
```

在這裡，詞條說商品可以取出，對禮物卻隻字未提。不要給 `take_out` 再添一個條件，好讓錯誤消失：那是替負責人<sup>[📚](../lexicon.md#負責人 "owner")</sup>作決定。請用錯誤末尾給出的那道命令去問負責人：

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

負責人回答之後，才會看到推薦，儘管提問的檔案（在 `.four-loops/questions/` 裡）以明文寫著它。提問待答期間，論斷隨之等候，不再使檢查失敗：

```console
$ four-loops check
...
awaiting the owner: claim: src/groceries/basket/CONCEPT.proposed.als:31: GiftIsItsOwn breaks: "The gift in a basket is one of its own items.", asked in gift-taken-out
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 2 await the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`, then `four-loops accept`
```

## 寫下回答

負責人[回答](answer-a-question.md)之後，請把其句子寫進 `CONCEPT.proposed.md`：從這時起，論斷又成為錯誤，直到您照著回答去做。在這裡，負責人說，購物籃便沒有禮物了。所以要改正這個句子所說到的動作，讓它現在把禮物也一併去掉：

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

現在兩個都成立，剩下的，便是等候負責人點頭：

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
claims: 29 of 29 checks passed in ...
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

總數不止兩個，因為其中還有其他概念的論斷，以及 [four-loops 自行推導的檢驗](../reference/claims.md#各項檢驗)。

## 試一試成立的論斷

故意改壞一個動作，看論斷被推翻：成立的論斷，只有推翻得了，才算說了些什麼。請在 git 之外的副本裡做，副本需要設定和概念的資料夾。專案的[紀事](find-out-whether-it-helps.md)會把每個被推翻的論斷記作它的一個發現，您這一試，也會算作一個：

```console
$ copy="$(mktemp -d)"
$ tar -cf - four-loops.toml src/groceries/basket | tar -xf - -C "$copy"
$ cd "$copy"
```

在副本裡，從 `choose` 中去掉 `b -> i in pre.holds`，使任何商品都可以選作禮物，然後執行檢查。副本裡沒有詞彙頁<sup>[📚](../lexicon.md#詞彙頁 "page")</sup>，所以只讀關於論斷的內容：

```console
$ four-loops check
...
error: claim: src/groceries/basket/CONCEPT.proposed.als:30: GiftIsItsOwn breaks: "The gift in a basket is one of its own items."
  pre = State$1, post = State$2
  State$1: holds Basket$0 -> Item$0; gift Basket$0 -> Item$0
  State$2: holds Basket$0 -> Item$0; gift Basket$0 -> Item$1
...
```

它被推翻了，本該如此：論斷守著那個條件。請回到專案，那裡什麼也沒有改變。

- **假如論斷依然成立**，它便沒有告訴您關於 `choose` 的任何事，您就該去找需要這個條件的句子，或者捨棄這個條件。
- **請選能使句子本身不成立的錯誤**。論斷因一個錯誤而被推翻，並不表示換一個錯誤也會如此：[論斷的價值](../why/what-a-claim-is-worth.md)說明還有什麼看不見。

## 為幾個概念共同守住的句子提出論斷

`groceries` 還有一個概念 *Later*（稍後再買），收的是有人擱在一邊、改天再買的商品。它的詞條說：

> What is brought back is as it was.（取回來的，與當初一樣。）

對原本在購物籃裡的商品，也是如此嗎？*Later* 說不上來。它知道有哪些商品在它那裡等候，對購物籃卻一無所知。*Basket* 也說不上來，它對擱在一邊的東西一無所知。答案在連接二者的程式碼裡，即 `src/groceries/syncs/`，句子也就在那裡寫成論斷，檔案名為 `TIES.als`。它由代理人來寫，如同寫測試一樣：它不是提議<sup>[📚](../lexicon.md#提議 "proposal")</sup>，不等候任何人點頭。

*Later* 有自己的論斷，其中的 `State` 記著什麼在 `waiting`（等候），還有動作 `set_aside`（擱在一邊）和 `bring_back`（取回）。新檔案[開啟它們](../reference/claims.md#跨概念的論斷)，也開啟 *Basket* 的論斷，各用其資料夾的名字，首字母大寫。

請從程式碼開始，而不是從詞條開始。凡是把東西從一個概念傳給另一個概念的函式，都讀一遍，各寫一個述詞，說明它做什麼，並在上方寫出它的名字。它不去碰的，也要寫明：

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

`Same` 說的是，*Basket* 的商品和 *Later* 的商品是同一樣東西。`B/sound[a]` 從 *Basket* 所允許的一個時刻開始：它就是前面那些論斷裡的述詞。讓 Alloy 來試：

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

講成故事：Ada 誤把巧克力擱在一邊，一分鐘後又取了回來。巧克力不再等候，她的購物籃裡卻也沒有了。

可能出錯的有三樣，在這裡，檢視的次序與前面不同：

1. **檔案**。`when_set_aside` 做的，是 `leaves` 所說的嗎？在這裡失手，最為可能，改起來也最省事。
2. **程式碼**。在這裡，`when_set_aside` 確實把商品取了出來，而 `when_brought_back` 哪裡也沒有放回。兩個概念各守其言，程式卻沒有。請寫一個測試來顯示它，再改正程式碼。
3. **句子**。詞條本該少許諾一些嗎？這要由負責人來說，寫成一個關於 *Later* 的提問。

假定程式碼已經改正，擱在一邊的商品仍留在購物籃裡，只是在它等候期間，購物籃略過它。這時，述詞要說的便是程式碼現在所做的：

```alloy
-- `when_set_aside`, in item_set_aside.py, leaves the baskets as they are: they pass over what waits.
pred leaves[pre, post: B/State, i: L/Item] {
  post.holds = pre.holds
  post.gift = pre.gift
}
```

論斷成立了。和前面一樣，只有推翻得了它，這才說明了些什麼；而在這裡，直接在檔案裡就很容易問：把同一個故事去掉 `leaves` 再講一遍，讓 Alloy 去發現諾言落空。

```alloy
-- Without `leaves`, it breaks.
run WithoutLeaves {
  some a, b, c: B/State, x, y, z: L/State, i: L/Item |
    B/sound[a] and L/set_aside[x, y, i] and L/bring_back[y, z, i] and returns[b, c] and c.holds != a.holds
} for 3
```

`WithoutLeaves` 不限定購物籃從 `a` 到 `b` 會變成什麼樣，而它果然發現諾言落空：論斷確實看著 `when_set_aside` 所做的事。請為 `returns` 也寫一個。假如它一無所獲，檢查便會失敗，並告訴您沒有哪個諾言需要這個述詞。至於論斷是否會察覺 `when_set_aside` 的某一個錯誤，問法[如前](#試一試成立的論斷)：在副本裡改壞 `leaves`，這裡的副本還要有 `src/groceries/later` 和 `src/groceries/syncs`。

沒有什麼會拿這個檔案與程式碼相比。誰改動 `when_set_aside`，誰就在同一次提交裡改動 `leaves`，Alloy 便會再試一次這個論斷。一個概念獨自守住的句子，不要為它寫這樣的檔案。也不要對執行它抱最大的指望：它能發現的，大半在您為了寫下程式碼所做的事而讀程式碼時，就已經發現了。

## 另見

- [論斷](../reference/claims.md)：每一種寫法，以及每種錯誤說的是什麼。
- [論斷的價值](../why/what-a-claim-is-worth.md)：它不能證明什麼。

<!-- translates d8aee8d0b595c780dc7a6f5d11a9b1e3142420ce -->
